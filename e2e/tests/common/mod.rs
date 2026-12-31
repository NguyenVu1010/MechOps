//! Khung E2E (plan v2-e2e, ADR-0030): biến môi trường, tiến trình con, client Coord API mTLS, người
//! quan sát lease trên MQTT. Mọi thành phần là binary thật của repo đội; harness chỉ điều phối và kiểm.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rumqttc::v5::mqttbytes::QoS;
use rumqttc::v5::mqttbytes::v5::Packet;
use rumqttc::v5::{AsyncClient, Event, MqttOptions};
use rumqttc::{TlsConfiguration, Transport};
use serde_json::Value;

/// Đường dẫn và địa chỉ do `./mo e2e` (e2e/run.sh) đặt. Thiếu → test đỏ, nói rõ thiếu gì.
pub struct Env {
    /// Thư mục binary robotics-backend: `rbe-service`, `e2e-certs`, `sim-robot`.
    pub rbe_bin: PathBuf,
    /// Thư mục binary mechops-packages: `sample-task-handler`.
    pub pk_bin: PathBuf,
    /// Bản clone robotics-backend (đọc `api/testvectors`).
    pub rb_dir: PathBuf,
    /// Cert bộ `it` (EMQX đọc cùng CA): `ca.pem`, `coord.*`, `observer.*`, `dev/robot-*`.
    pub mqtt_ca: PathBuf,
    pub mqtt_host: String,
    pub db: String,
    /// Thư mục làm việc của lượt chạy.
    pub work: PathBuf,
}

fn need(k: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| panic!("thiếu biến môi trường {k} — chạy qua ./mo e2e"))
}

impl Env {
    pub fn load() -> Self {
        let e = Self {
            rbe_bin: need("E2E_RBE_BIN").into(),
            pk_bin: need("E2E_PK_BIN").into(),
            rb_dir: need("E2E_RB_DIR").into(),
            mqtt_ca: need("E2E_MQTT_CA").into(),
            mqtt_host: need("E2E_MQTT_HOST"),
            db: need("DATABASE_URL"),
            work: need("E2E_WORK").into(),
        };
        for b in [
            e.rbe_bin.join("rbe-service"),
            e.rbe_bin.join("e2e-certs"),
            e.rbe_bin.join("sim-robot"),
            e.pk_bin.join("sample-task-handler"),
            e.mqtt_ca.join("ca.pem"),
        ] {
            assert!(
                b.exists(),
                "thiếu {} — ./mo e2e build trước khi chạy",
                b.display()
            );
        }
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
        e
    }
}

/// Tiến trình con; stdout/stderr gom vào bộ đệm (in ra khi test đỏ). Bị kill khi drop.
pub struct Proc {
    pub name: String,
    child: Child,
    lines: Arc<Mutex<Vec<String>>>,
}

type OnLine = Box<dyn Fn(&str) + Send + 'static>;

impl Proc {
    pub fn spawn(name: &str, cmd: &mut Command, on_stdout: Option<OnLine>) -> Self {
        let mut child = cmd
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("không chạy được {name}: {e}"));
        let lines = Arc::new(Mutex::new(Vec::new()));
        let out = child.stdout.take().unwrap();
        let err = child.stderr.take().unwrap();
        {
            let lines = lines.clone();
            std::thread::spawn(move || {
                for l in BufReader::new(out).lines().map_while(Result::ok) {
                    if let Some(f) = &on_stdout {
                        f(&l);
                    }
                    lines.lock().unwrap().push(l);
                }
            });
        }
        {
            let lines = lines.clone();
            std::thread::spawn(move || {
                for l in BufReader::new(err).lines().map_while(Result::ok) {
                    lines.lock().unwrap().push(l);
                }
            });
        }
        Self {
            name: name.to_string(),
            child,
            lines,
        }
    }

    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    /// Còn chạy (chưa thoát).
    pub fn alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    /// Có dòng log (stdout/stderr) chứa đủ mọi mẫu trong `pats`.
    pub fn has(&self, pats: &[&str]) -> bool {
        self.lines
            .lock()
            .unwrap()
            .iter()
            .any(|l| pats.iter().all(|p| l.contains(p)))
    }

    /// Số dòng log chứa `pat`.
    pub fn count(&self, pat: &str) -> usize {
        self.lines
            .lock()
            .unwrap()
            .iter()
            .filter(|l| l.contains(pat))
            .count()
    }

    /// `n` dòng cuối.
    pub fn tail(&self, n: usize) -> String {
        let l = self.lines.lock().unwrap();
        let from = l.len().saturating_sub(n);
        format!(
            "----- {} ({} dòng cuối) -----\n{}",
            self.name,
            l.len() - from,
            l[from..].join("\n")
        )
    }
}

impl Drop for Proc {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Cổng TCP còn trống trên 127.0.0.1.
pub fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

/// Client Coord API với cert client `name` trong `dir` (`<name>.pem/.key`, CA `api-ca.pem`).
#[derive(Clone)]
pub struct Api {
    http: reqwest::Client,
    pub base: String,
}

impl Api {
    pub fn new(base: &str, dir: &Path, name: &str) -> Self {
        let read =
            |f: String| std::fs::read(dir.join(&f)).unwrap_or_else(|e| panic!("đọc {f}: {e}"));
        let mut id = read(format!("{name}.pem"));
        id.extend(read(format!("{name}.key")));
        let http = reqwest::Client::builder()
            .use_rustls_tls()
            .add_root_certificate(
                reqwest::Certificate::from_pem(&read("api-ca.pem".into())).unwrap(),
            )
            .identity(reqwest::Identity::from_pem(&id).unwrap())
            .timeout(Duration::from_secs(5))
            .build()
            .unwrap();
        Self {
            http,
            base: base.trim_end_matches('/').to_string(),
        }
    }

    pub async fn get(&self, path: &str) -> (u16, Value) {
        self.send(self.http.get(format!("{}{path}", self.base)))
            .await
    }

    pub async fn post(&self, path: &str, key: &str, body: &Value) -> (u16, Value) {
        self.send(
            self.http
                .post(format!("{}{path}", self.base))
                .header("idempotency-key", key)
                .json(body),
        )
        .await
    }

    async fn send(&self, r: reqwest::RequestBuilder) -> (u16, Value) {
        match r.send().await {
            Ok(res) => {
                let s = res.status().as_u16();
                let b = res.bytes().await.unwrap_or_default();
                (s, serde_json::from_slice(&b).unwrap_or(Value::Null))
            }
            Err(e) => (0, Value::String(e.to_string())),
        }
    }
}

/// Chờ tới khi `f` đúng (≤ `within`, hỏi lại mỗi 200 ms).
pub async fn eventually<F, Fut>(within: Duration, mut f: F) -> bool
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = bool>,
{
    let end = Instant::now() + within;
    loop {
        if f().await {
            return true;
        }
        if Instant::now() >= end {
            return false;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

/// Những gì người quan sát thấy: lease (MQTT) và vị trí thật (stdout `sim-robot`).
#[derive(Default)]
pub struct World {
    /// Đoạn robot đang đứng.
    pub at: BTreeMap<String, String>,
    /// Số lần robot sang đoạn.
    pub moves: BTreeMap<String, usize>,
    /// Lease còn hạn theo người quan sát: thiết bị → (đoạn, hạn).
    leases: BTreeMap<String, (Vec<String>, Instant)>,
    last_epoch: i64,
    /// Epoch các grant theo thứ tự nhận, gộp liền nhau.
    pub epochs: Vec<(i64, usize)>,
    /// Vi phạm bất biến "không hai robot một đoạn".
    pub violations: Vec<String>,
}

impl World {
    /// Tin `coord/lease`: cùng luật người quan sát EXT-13..16 của robotics-backend.
    fn lease(&mut self, device: &str, m: &Value, at: Instant) {
        let kind = m["kind"].as_str().unwrap_or_default();
        let epoch = m["epoch"].as_i64().unwrap_or(0);
        if epoch < self.last_epoch {
            self.violations.push(format!(
                "epoch giảm: {device} {kind} epoch {epoch} sau {}",
                self.last_epoch
            ));
        }
        self.last_epoch = self.last_epoch.max(epoch);
        let segments: Vec<String> = m["segments"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|s| s["id"].as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default();
        match kind {
            "grant" => {
                match self.epochs.last_mut() {
                    Some((e, n)) if *e == epoch => *n += 1,
                    _ => self.epochs.push((epoch, 1)),
                }
                for (other, (segs, until)) in &self.leases {
                    if other == device || *until <= at {
                        continue;
                    }
                    for s in segments.iter().filter(|s| segs.contains(s)) {
                        self.violations.push(format!(
                            "{device} được cấp {s} (epoch {epoch}) khi {other} còn lease trên đó"
                        ));
                    }
                }
                for (other, s) in &self.at {
                    if other != device && segments.contains(s) {
                        self.violations.push(format!(
                            "{device} được cấp {s} (epoch {epoch}) khi {other} đang đứng trên đó"
                        ));
                    }
                }
                let ttl = Duration::from_millis(m["ttlMs"].as_u64().unwrap_or(0));
                self.leases.insert(device.to_string(), (segments, at + ttl));
            }
            "release" => {
                self.leases.remove(device);
            }
            _ => {}
        }
    }

    /// Robot báo đã sang `seg` (stdout `sim-robot`).
    pub fn moved(&mut self, device: &str, seg: &str) {
        for (other, s) in &self.at {
            if other != device && s == seg {
                self.violations
                    .push(format!("{device} vào {seg} khi {other} đang đứng trên đó"));
            }
        }
        self.at.insert(device.to_string(), seg.to_string());
        *self.moves.entry(device.to_string()).or_default() += 1;
    }
}

pub type Shared = Arc<Mutex<World>>;

/// Người quan sát: nghe `coord/lease` của mọi robot trong `tenant` bằng cert `observer`.
pub async fn watch(env: &Env, tenant: &str, world: Shared) {
    let read = |f: &str| std::fs::read(env.mqtt_ca.join(f)).unwrap();
    let mut o = MqttOptions::new("rbe-observer", env.mqtt_host.clone(), 8883);
    o.set_keep_alive(Duration::from_secs(5));
    o.set_clean_start(true);
    o.set_transport(Transport::tls_with_config(TlsConfiguration::Simple {
        ca: read("ca.pem"),
        alpn: None,
        client_auth: Some((read("observer.pem"), read("observer.key"))),
    }));
    let (client, mut el) = AsyncClient::new(o, 1024);
    let topic = format!("mechops/v1/{tenant}/devices/+/coord/lease");
    let (ready_tx, ready_rx) = tokio::sync::oneshot::channel::<()>();
    let mut ready_tx = Some(ready_tx);
    tokio::spawn(async move {
        loop {
            match el.poll().await {
                Ok(Event::Incoming(Packet::SubAck(_))) => {
                    if let Some(t) = ready_tx.take() {
                        let _ = t.send(());
                    }
                }
                Ok(Event::Incoming(Packet::Publish(p))) => {
                    let t = String::from_utf8_lossy(&p.topic).to_string();
                    let device = t.split('/').nth(4).unwrap_or_default().to_string();
                    if let Ok(v) = serde_json::from_slice::<Value>(&p.payload) {
                        world.lock().unwrap().lease(&device, &v, Instant::now());
                    }
                }
                Ok(_) => {}
                Err(_) => tokio::time::sleep(Duration::from_millis(100)).await,
            }
        }
    });
    client.subscribe(topic, QoS::AtLeastOnce).await.unwrap();
    tokio::time::timeout(Duration::from_secs(20), ready_rx)
        .await
        .unwrap_or_else(|_| panic!("người quan sát không subscribe được EMQX"))
        .unwrap();
}
