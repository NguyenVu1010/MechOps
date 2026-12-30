//! Dụng cụ của explore-e2e (plan explore-e2e): client platform đăng nhập thật, client Coord API bằng
//! cert của platform, bộ ghi SSE có mốc giờ, vị trí thật của sim.
#![allow(dead_code)]

pub mod ui;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

pub const TENANT: &str = "default";
pub const ROBOTS: [(&str, &str, f64, f64, f64); 3] = [
    // deviceId, tên model trong Gazebo, vị trí spawn (frame thế giới) — khớp explore_sim_launch.py.
    ("tb3-1", "tb3_1", -2.0, -0.5, 0.0),
    ("tb3-2", "tb3_2", -2.0, 0.5, 0.0),
    ("tb3-3", "tb3_3", 0.55, 0.55, 0.0),
];

pub fn now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}

/// Admin do `explore/init.sh` tạo (mật khẩu trong compose `MECHOPS_USER_PASSWORD`).
pub const ADMIN: (&str, &str) = ("admin@e2e.local", "e2e-admin-mat-khau");

pub struct Env {
    pub platform: String,
    pub rbe: String,
    pub state: PathBuf,
    pub truth: PathBuf,
    pub out: PathBuf,
    pub map: PathBuf,
    /// chromedriver (AMP-05 qua giao diện, S0110).
    pub webdriver: String,
    /// Dashboard, nhìn từ trình duyệt.
    pub dash: String,
}

impl Env {
    pub fn load() -> Env {
        let v =
            |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("thiếu {k} (chạy bằng ./mo e2e)"));
        Env {
            platform: v("E2E_X_PLATFORM"),
            rbe: v("E2E_X_RBE"),
            state: v("E2E_X_STATE").into(),
            truth: v("E2E_X_TRUTH").into(),
            out: v("E2E_X_OUT").into(),
            map: v("E2E_X_MAP").into(),
            webdriver: v("E2E_X_WEBDRIVER"),
            dash: v("E2E_X_DASH"),
        }
    }

    fn read(&self, rel: &str) -> Vec<u8> {
        std::fs::read(self.state.join(rel)).unwrap_or_else(|e| panic!("đọc {rel}: {e}"))
    }

    fn client(&self, identity: Option<(&str, &str)>) -> reqwest::Client {
        let mut b = reqwest::Client::builder()
            .use_rustls_tls()
            .add_root_certificate(reqwest::Certificate::from_pem(&self.read("ca/ca.pem")).unwrap())
            .timeout(Duration::from_secs(30));
        if let Some((cert, key)) = identity {
            let mut id = self.read(cert);
            id.extend(self.read(key));
            b = b.identity(reqwest::Identity::from_pem(&id).unwrap());
        }
        b.build().unwrap()
    }
}

/// Platform qua đường của dashboard: đăng nhập admin thật, Bearer.
#[derive(Clone)]
pub struct Platform {
    http: reqwest::Client,
    base: String,
    token: String,
}

impl Platform {
    pub async fn login(env: &Env) -> Platform {
        let http = env.client(None);
        let base = env.platform.clone();
        let t0 = now();
        loop {
            let r = http
                .post(format!("{base}/v1/auth/login"))
                .json(&json!({"email": ADMIN.0, "password": ADMIN.1}))
                .send()
                .await;
            if let Ok(r) = r
                && r.status().is_success()
            {
                let v: Value = r.json().await.unwrap();
                let token = v["token"].as_str().unwrap().to_string();
                return Platform { http, base, token };
            }
            assert!(
                now() - t0 < 120.0,
                "platform không cho đăng nhập trong 120 s"
            );
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    }

    pub async fn call(
        &self,
        method: reqwest::Method,
        path: &str,
        body: Option<Value>,
    ) -> (u16, Value) {
        let mut r = self
            .http
            .request(method, format!("{}{path}", self.base))
            .bearer_auth(&self.token);
        if let Some(b) = body {
            r = r.json(&b);
        }
        match r.send().await {
            Ok(res) => {
                let s = res.status().as_u16();
                let b = res.bytes().await.unwrap_or_default();
                (s, serde_json::from_slice(&b).unwrap_or(Value::Null))
            }
            Err(e) => (0, Value::String(e.to_string())),
        }
    }

    pub async fn get(&self, path: &str) -> (u16, Value) {
        self.call(reqwest::Method::GET, path, None).await
    }

    /// Đọc `GET /v1/stream` như dashboard, ghi mọi sự kiện kèm giờ nhận vào `log`.
    pub fn record(&self, log: Events) {
        let me = self.clone();
        tokio::spawn(async move {
            loop {
                let r = me
                    .http
                    .get(format!("{}/v1/stream", me.base))
                    .bearer_auth(&me.token)
                    .timeout(Duration::from_secs(24 * 3600))
                    .send()
                    .await;
                if let Ok(mut res) = r {
                    let mut buf = String::new();
                    while let Ok(Some(chunk)) = res.chunk().await {
                        buf.push_str(&String::from_utf8_lossy(&chunk));
                        while let Some(i) = buf.find("\n\n") {
                            let block: String = buf.drain(..i + 2).collect();
                            let (mut ev, mut data) = (String::new(), String::new());
                            for line in block.lines() {
                                if let Some(v) = line.strip_prefix("event: ") {
                                    ev = v.to_string();
                                } else if let Some(v) = line.strip_prefix("data: ") {
                                    data.push_str(v);
                                }
                            }
                            if !ev.is_empty() {
                                let v = serde_json::from_str(&data).unwrap_or(Value::Null);
                                log.lock().unwrap().push((now(), ev, v));
                            }
                        }
                    }
                }
                // Platform khởi động lại (AMP-05): nối lại.
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        });
    }
}

pub type Events = Arc<Mutex<Vec<(f64, String, Value)>>>;

/// Coord API của robotics-backend bằng cert client của platform (CN `mechops-server`).
pub struct Rbe {
    http: reqwest::Client,
    base: String,
}

impl Rbe {
    pub fn new(env: &Env) -> Rbe {
        Rbe {
            http: env.client(Some(("ca/server.pem", "ca/server.key"))),
            base: env.rbe.clone(),
        }
    }

    pub async fn get(&self, path: &str) -> (u16, Value) {
        match self
            .http
            .get(format!("{}/v1/tenants/{TENANT}{path}", self.base))
            .send()
            .await
        {
            Ok(res) => {
                let s = res.status().as_u16();
                let b = res.bytes().await.unwrap_or_default();
                (s, serde_json::from_slice(&b).unwrap_or(Value::Null))
            }
            Err(e) => (0, Value::String(e.to_string())),
        }
    }

    pub async fn bytes(&self, path: &str) -> (u16, Vec<u8>) {
        let res = self
            .http
            .get(format!("{}/v1/tenants/{TENANT}{path}", self.base))
            .header("accept", "application/octet-stream")
            .send()
            .await
            .unwrap();
        let s = res.status().as_u16();
        (s, res.bytes().await.unwrap_or_default().to_vec())
    }
}

/// Vị trí thật (truth.py): `(t, x, y, yaw)` theo model.
pub fn truth(env: &Env, model: &str) -> Vec<(f64, f64, f64, f64)> {
    let s = std::fs::read_to_string(env.truth.join("poses.jsonl")).unwrap_or_default();
    s.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| v["name"] == model)
        .map(|v| {
            let f = |k: &str| v[k].as_f64().unwrap_or(f64::NAN);
            (f("t"), f("x"), f("y"), f("yaw"))
        })
        .collect()
}

/// Vị trí thật nội suy tại `t` (giây unix); None nếu `t` ngoài khoảng đã ghi.
pub fn truth_at(track: &[(f64, f64, f64, f64)], t: f64) -> Option<(f64, f64)> {
    let i = track.iter().position(|p| p.0 >= t)?;
    if i == 0 {
        return None;
    }
    let (a, b) = (track[i - 1], track[i]);
    if b.0 - a.0 > 1.0 {
        return None;
    }
    let k = (t - a.0) / (b.0 - a.0).max(1e-9);
    Some((a.1 + k * (b.1 - a.1), a.2 + k * (b.2 - a.2)))
}
