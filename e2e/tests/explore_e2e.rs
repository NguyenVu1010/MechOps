//! EXP-01, EXP-02, AMP-05 (plan explore-e2e): 3 TurtleBot3 mô phỏng quét bản đồ mới từ dashboard, xem
//! trước trong lúc quét, chọn lại bản đầu trong Settings. Thành phần thật của bốn repo đội (compose profile
//! `explore`); chạy bằng `./mo e2e` với `E2E_SUITES=explore`.
//!
//! Cả lượt chạy một lần (`RUN`): AMP-05 cần bản đồ của EXP-01 và EXP-02 đo trong chính lượt quét đó. Mỗi
//! hàm test chỉ kiểm phần của ID mình, để một ID đỏ không che hai ID kia (plan mục 4).
#![cfg(feature = "explore")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout)]

mod xcommon;

use std::collections::BTreeMap;
use std::sync::OnceLock;
use std::time::Duration;

use reqwest::Method;
use serde_json::{Value, json};
use xcommon::{Env, Events, Platform, ROBOTS, Rbe, now, truth, truth_at};

/// Khám phá tối đa (clarify 9).
const EXPLORE_MAX_S: f64 = 360.0;
/// Bản xem trước không đổi chừng này thì coi như hết biên.
const QUIET_S: f64 = 30.0;

#[derive(Debug, Default)]
struct Scan {
    map_id: String,
    scan_id: String,
    frame: String,
    t_open: f64,
    t_stop: f64,
    /// `GET /maps/{mapId}/versions/1` ngay trước khi kết thúc: phải 404 (xem trước không thành phiên bản).
    version_before_stop: u16,
    done: bool,
    measure: Value,
    meta: Value,
    /// Dòng `/v1/maps` bản sao của platform (`Null` khi không có).
    platform_row: Value,
    /// Frame mà các tin SSE `scan` kind `state` của phiên mang (ảnh xem trước theo frame phiên).
    state_frames: Vec<String>,
}

#[derive(Debug)]
struct Run {
    events: Vec<(f64, String, Value)>,
    scan1: Result<Scan, String>,
    amp05: Result<Amp05, String>,
}

#[derive(Debug, Default)]
struct Amp05 {
    scan2_done: bool,
    /// EXP-16: đo bản kho-2 (như EXP-01).
    scan2_measure: Value,
    /// EXP-16: deviceId → pose theo frame phiên kho-2 so với vị trí thật, từ 20 s sau khi mở tới khi
    /// kết thúc.
    scan2_poses: BTreeMap<String, Compared>,
    t_put: f64,
    /// Kết quả bấm "Dùng bản đồ này" trong Settings (None: chưa tới bước đó).
    ui: Option<xcommon::ui::Activated>,
    robots_done: BTreeMap<String, String>,
    frame: String,
    /// deviceId → (lệch m so với vị trí thật, frame của pose).
    pose_err: BTreeMap<String, Compared>,
    rbe_active: Value,
    /// SSE `active-map` đầu tiên sau khi bấm mang `coordMapId = kho-1` (dashboard đổi bản).
    sse_active: Option<Value>,
    /// deviceId → góc đã quay thật (rad, Gazebo) trong bước quay tại chỗ.
    turned: BTreeMap<String, f64>,
    /// deviceId → quãng dịch xa nhất (m) khỏi chỗ đứng lúc bắt đầu quay.
    drift: BTreeMap<String, f64>,
    /// `mapId` của dòng kho-1 trong danh sách bản đồ của platform: `/map` mở bản theo `active.mapId`.
    kho1_platform_id: Value,
    platform_active_before_restart: Value,
    platform_active_after_restart: Value,
}

static RUN: OnceLock<Run> = OnceLock::new();

fn run() -> &'static Run {
    RUN.get_or_init(|| {
        let joined =
            std::thread::spawn(|| tokio::runtime::Runtime::new().unwrap().block_on(scenario()))
                .join();
        // Kịch bản panic thì ghi lỗi cho mọi test: không chạy lại trên tenant đã bị lượt đầu đổi.
        joined.unwrap_or_else(|p| {
            let msg = panic_text(p.as_ref());
            log(format!("kịch bản dừng giữa chừng: {msg}"));
            Run {
                events: Vec::new(),
                scan1: Err(format!("kịch bản panic: {msg}")),
                amp05: Err(format!("kịch bản panic: {msg}")),
            }
        })
    })
}

fn panic_text(p: &(dyn std::any::Any + Send)) -> String {
    p.downcast_ref::<String>()
        .cloned()
        .or_else(|| p.downcast_ref::<&str>().map(|s| (*s).to_string()))
        .unwrap_or_else(|| "panic không có thông điệp".into())
}

#[test]
fn scenario_panic_text_is_kept() {
    let p = std::panic::catch_unwind(|| panic!("đăng nhập quá 120 s")).unwrap_err();
    assert_eq!(panic_text(p.as_ref()), "đăng nhập quá 120 s");
    let n = 3;
    let p = std::panic::catch_unwind(|| panic!("lượt {n}")).unwrap_err();
    assert_eq!(panic_text(p.as_ref()), "lượt 3");
}

/// Ghi ra stderr và `scenario.txt`: cargo chỉ in stderr của test đỏ, mà kịch bản chạy trong test nào
/// tới trước (S0093).
fn log(msg: impl AsRef<str>) {
    use std::io::Write;
    let line = format!("[explore {:.0}] {}", now(), msg.as_ref());
    eprintln!("{line}");
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(Env::load().out.join("scenario.txt"))
    {
        let _ = writeln!(f, "{line}");
    }
}

async fn until<T>(
    what: &str,
    within: f64,
    mut f: impl AsyncFnMut() -> Option<T>,
) -> Result<T, String> {
    let t0 = now();
    loop {
        if let Some(v) = f().await {
            return Ok(v);
        }
        if now() - t0 > within {
            return Err(format!("hết {within:.0} s chờ {what}"));
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

fn since(ev: &Events, t: f64, name: &str) -> Vec<(f64, Value)> {
    ev.lock()
        .unwrap()
        .iter()
        .filter(|e| e.0 >= t && e.1 == name)
        .map(|e| (e.0, e.2.clone()))
        .collect()
}

async fn scenario() -> Run {
    let env = Env::load();
    std::fs::create_dir_all(&env.out).unwrap();
    let p = Platform::login(&env).await;
    let ev: Events = Default::default();
    p.record(ev.clone());
    let rbe = Rbe::new(&env);
    let mut out = Run {
        events: Vec::new(),
        scan1: Err("chưa chạy".into()),
        amp05: Err("chưa chạy".into()),
    };

    let ready = async {
        // Robot lên đủ (truth.py ghi cả 3) và explore_lite của robot cuối đã chạy (≈ 50 s sau spawn đầu).
        let first = until("vị trí thật của 3 robot", 600.0, async || {
            let t: Vec<_> = ROBOTS.iter().map(|r| truth(&env, r.1)).collect();
            t.iter()
                .all(|v| !v.is_empty())
                .then(|| t.iter().map(|v| v[0].0).fold(f64::MAX, f64::min))
        })
        .await?;
        let wait = first + 75.0 - now();
        if wait > 0.0 {
            tokio::time::sleep(Duration::from_secs_f64(wait)).await;
        }
        until("platform thấy 3 robot", 180.0, async || {
            let (s, v) = p.get("/v1/devices").await;
            let txt = v.to_string();
            (s == 200 && ROBOTS.iter().all(|r| txt.contains(r.0))).then_some(())
        })
        .await
    };
    if let Err(e) = ready.await {
        out.scan1 = Err(format!("chưa sẵn sàng: {e}"));
        out.amp05 = Err("không chạy vì EXP-01 chưa sẵn sàng".into());
        out.events = ev.lock().unwrap().clone();
        return out;
    }

    // Phiên đầu: robot đứng ở chỗ spawn, chưa có bản đồ nào nên khai vị trí spawn.
    out.scan1 = scan(&env, &p, &rbe, &ev, "kho-1", &BTreeMap::new()).await;
    out.amp05 = match &out.scan1 {
        Ok(s) if s.done => amp05(&env, &p, &rbe, &ev).await,
        _ => Err("không chạy vì quét kho-1 chưa xong".into()),
    };
    out.events = ev.lock().unwrap().clone();
    out
}

async fn scan(
    env: &Env,
    p: &Platform,
    rbe: &Rbe,
    ev: &Events,
    map_id: &str,
    starts: &BTreeMap<String, [f64; 3]>,
) -> Result<Scan, String> {
    let robots: Vec<Value> = ROBOTS
        .iter()
        .map(|r| {
            let [x, y, yaw] = starts.get(r.0).copied().unwrap_or([r.2, r.3, r.4]);
            json!({"deviceId": r.0, "start": {"x": x, "y": y, "yaw": yaw}})
        })
        .collect();
    let mut s = Scan {
        map_id: map_id.into(),
        t_open: now(),
        ..Default::default()
    };
    let (st, v) = p
        .call(
            Method::POST,
            "/v1/scans",
            Some(json!({"mapId": map_id, "robots": robots})),
        )
        .await;
    if !(200..300).contains(&st) {
        return Err(format!("POST /v1/scans {map_id}: {st} {v}"));
    }
    s.scan_id = v["scanId"].as_str().unwrap_or_default().to_string();
    s.frame = v["frame"]
        .as_str()
        .ok_or_else(|| format!("POST /v1/scans {map_id} không trả frame: {v}"))?
        .to_string();
    log(format!(
        "mở phiên {} ({}, frame {})",
        s.scan_id, s.map_id, s.frame
    ));

    // Khám phá tới khi bản xem trước đứng yên QUIET_S hoặc hết EXPLORE_MAX_S.
    let mut last_change = now();
    let mut last_digest = String::new();
    loop {
        tokio::time::sleep(Duration::from_secs(5)).await;
        for (t, v) in since(ev, s.t_open, "scan") {
            if v["kind"] == "preview" && v["scanId"] == s.scan_id.as_str() {
                let d = v["digest"].as_str().unwrap_or_default();
                if d != last_digest {
                    last_digest = d.to_string();
                    last_change = t;
                }
            }
            if v["kind"] == "state" && v["scan"]["scanId"] == s.scan_id.as_str() {
                let f = v["scan"]["frame"].as_str().unwrap_or("<thiếu>").to_string();
                if !s.state_frames.contains(&f) {
                    s.state_frames.push(f);
                }
                let state = v["scan"]["state"].as_str().unwrap_or_default();
                if matches!(state, "failed" | "cancelled") {
                    return Err(format!("phiên {map_id} thành {state}: {v}"));
                }
            }
        }
        let el = now() - s.t_open;
        if (el > 90.0 && now() - last_change > QUIET_S) || el > EXPLORE_MAX_S {
            log(format!("{map_id}: dừng khám phá sau {el:.0} s"));
            break;
        }
    }
    s.version_before_stop = rbe.get(&format!("/maps/{map_id}/versions/1")).await.0;
    s.t_stop = now();
    let (st, v) = p
        .call(Method::POST, &format!("/v1/scans/{}/stop", s.scan_id), None)
        .await;
    if !(200..300).contains(&st) {
        return Err(format!("stop {map_id}: {st} {v}"));
    }
    let id = s.scan_id.clone();
    s.done = until(&format!("{map_id} done"), 180.0, async || {
        since(ev, s.t_stop, "scan")
            .iter()
            .any(|(_, v)| {
                v["kind"] == "state"
                    && v["scan"]["scanId"] == id.as_str()
                    && v["scan"]["state"] == "done"
            })
            .then_some(())
    })
    .await
    .is_ok();
    if !s.done {
        return Ok(s);
    }
    let (st, meta) = rbe.get(&format!("/maps/{map_id}/versions/1")).await;
    s.meta = if st == 200 {
        meta
    } else {
        json!({"status": st})
    };
    let (st, zip) = rbe.bytes(&format!("/maps/{map_id}/versions/1/file")).await;
    if st == 200 {
        let f = env.out.join(format!("{map_id}.zip"));
        std::fs::write(&f, &zip).unwrap();
        let starts: Vec<[f64; 2]> = ROBOTS.iter().map(|r| [r.2, r.3]).collect();
        let o = std::process::Command::new("python3")
            .arg(env.map.parent().unwrap().join("measure.py"))
            .arg(&f)
            .arg(env.map.with_extension("yaml"))
            .arg(serde_json::to_string(&starts).unwrap())
            .output()
            .unwrap();
        s.measure = serde_json::from_slice(&o.stdout)
            .unwrap_or_else(|_| json!({"error": String::from_utf8_lossy(&o.stderr)}));
        log(format!("{map_id}: {}", s.measure));
    }
    s.platform_row = until(
        &format!("platform có bản sao {map_id}"),
        60.0,
        async || platform_map(p, map_id).await,
    )
    .await
    .unwrap_or(Value::Null);
    Ok(s)
}

/// Dòng `/v1/maps` của platform là bản sao của `map_id` trên robotics-backend. Platform đặt `mapId`
/// riêng của nó; id bên robotics-backend nằm ở `coordMapId`.
async fn platform_map(p: &Platform, map_id: &str) -> Option<Value> {
    let (_, v) = p.get("/v1/maps").await;
    let rows = v.as_array().cloned()?;
    rows.into_iter().find(|r| r["coordMapId"] == map_id)
}

/// Cả 3 robot báo đã nạp `map_id` sau `t` (`applied`, events.yaml của robotics-backend).
async fn robots_loaded(
    ev: &Events,
    t: f64,
    map_id: &str,
    within: f64,
) -> Result<BTreeMap<String, String>, String> {
    until(&format!("3 robot nạp {map_id}"), within, async || {
        let mut got = BTreeMap::new();
        for (_, v) in since(ev, t, "active-map-robot") {
            if v["coordMapId"] == map_id {
                got.insert(
                    v["deviceId"].as_str().unwrap_or_default().to_string(),
                    v["result"].as_str().unwrap_or_default().to_string(),
                );
            }
        }
        (ROBOTS
            .iter()
            .all(|r| got.get(r.0).is_some_and(|x| x == "applied")))
        .then_some(got)
    })
    .await
}

async fn amp05(env: &Env, p: &Platform, rbe: &Rbe, ev: &Events) -> Result<Amp05, String> {
    let mut a = Amp05::default();
    // Phiên done tự thành bản đang dùng (AMP-01): chờ robot định vị trên kho-1 trước khi quét bản hai.
    let t1 = run_start(ev);
    robots_loaded(ev, t1, "kho-1", 240.0).await?;
    // Vị trí xuất phát theo hệ toạ độ chung của tenant (ADR-0037): như dashboard điền sẵn
    // (`defaultStarts`), lấy pose cuối mỗi robot báo trên kho-1, không phải chỗ spawn.
    let starts = last_poses(ev, t1);
    if starts.len() != ROBOTS.len() {
        return Err(format!("thiếu pose trước khi quét kho-2: {starts:?}"));
    }
    for r in ROBOTS {
        let [x, y, yaw] = starts[r.0];
        let off = truth(env, r.1)
            .last()
            .map(|t| (x - t.1).hypot(y - t.2))
            .unwrap_or(f64::NAN);
        log(format!(
            "kho-2 xuất phát {}: ({x:.2}, {y:.2}, {yaw:.2}), lệch vị trí thật {off:.3} m",
            r.0
        ));
    }
    let s2 = scan(env, p, rbe, ev, "kho-2", &starts).await?;
    a.scan2_done = s2.done;
    if !s2.done {
        return Err("phiên kho-2 không done".into());
    }
    // EXP-16: bản kho-2 và vị trí trong lúc quét kho-2 (EXP-02 chỉ đo phiên đầu).
    a.scan2_measure = s2.measure.clone();
    for r in ROBOTS {
        let track = truth(env, r.1);
        let poses: Vec<Value> = since(ev, s2.t_open + 20.0, "pose")
            .into_iter()
            .filter(|(t, v)| *t <= s2.t_stop && v["deviceId"] == r.0)
            .map(|(_, v)| v)
            .collect();
        let c = compare_poses(&poses, &track, &s2.frame, 0.0);
        log(format!("trong phiên kho-2 {}: {c:?}", r.0));
        a.scan2_poses.insert(r.0.into(), c);
    }
    robots_loaded(ev, s2.t_stop, "kho-2", 240.0).await?;
    tokio::time::sleep(Duration::from_secs(10)).await;
    let on2 = last_poses(ev, s2.t_stop);
    for r in ROBOTS {
        if let (Some([x, y, _]), Some(t)) = (on2.get(r.0), truth(env, r.1).last()) {
            log(format!(
                "trên kho-2 {}: lệch vị trí thật {:.3} m",
                r.0,
                (x - t.1).hypot(y - t.2)
            ));
        }
    }

    // "Dùng bản đồ này" với bản đầu: admin bấm trong Settings của dashboard thật (S0110).
    let row = platform_map(p, "kho-1")
        .await
        .ok_or("platform không có kho-1")?;
    a.frame = row["frame"].as_str().unwrap_or("kho-1").to_string();
    a.kho1_platform_id = row["mapId"].clone();
    let ui = xcommon::ui::activate_in_settings(
        &env.webdriver,
        &env.dash,
        xcommon::ADMIN.0,
        xcommon::ADMIN.1,
        "kho-1",
        "kho-2",
    )
    .await?;
    log(format!("AMP-05 giao diện: {ui:?}"));
    a.t_put = ui.t_click;
    a.ui = Some(ui);
    let t_put = a.t_put;
    // Hạn tính từ lúc bấm, không từ lúc luồng giao diện xong.
    a.sse_active = until("SSE active-map kho-1", 60.0, async || {
        since(ev, t_put, "active-map")
            .into_iter()
            .filter(|(t, _)| *t <= t_put + 60.0)
            .map(|(_, v)| v)
            .find(|v| v["coordMapId"] == "kho-1")
    })
    .await
    .ok();
    let left = (t_put + 240.0 - now()).max(1.0);
    a.robots_done = robots_loaded(ev, a.t_put, "kho-1", left).await?;
    // Robot thật chạy sau khi nạp bản đồ; AMCL chỉ khớp laser khi robot đi hay quay. Mỗi robot quay tại
    // chỗ một vòng (tools/e2e.sh gửi cmd_vel khi thấy tín hiệu), rồi đo.
    let t_spin = now();
    std::fs::write(env.out.join("spin-robots"), b"").unwrap();
    until("3 robot quay xong một vòng", 150.0, async || {
        env.out.join("spin-robots.done").exists().then_some(())
    })
    .await?;
    let t_spun = now();
    for r in ROBOTS {
        let track = truth(env, r.1);
        a.turned
            .insert(r.0.into(), yaw_turned(&track, t_spin, t_spun));
        let during: Vec<_> = track
            .iter()
            .filter(|p| p.0 >= t_spin && p.0 <= t_spun)
            .collect();
        let drift = during.first().map_or(f64::INFINITY, |p0| {
            during
                .iter()
                .map(|p| (p.1 - p0.1).hypot(p.2 - p0.2))
                .fold(0.0, f64::max)
        });
        a.drift.insert(r.0.into(), drift);
    }
    // Cho AMCL hội tụ rồi đo trong 10 s.
    tokio::time::sleep(Duration::from_secs(5)).await;
    let t_meas = now();
    tokio::time::sleep(Duration::from_secs(10)).await;
    for r in ROBOTS {
        let track = truth(env, r.1);
        let poses: Vec<Value> = since(ev, t_meas, "pose")
            .into_iter()
            .filter(|(_, v)| v["deviceId"] == r.0)
            .map(|(_, v)| v)
            .collect();
        a.pose_err
            .insert(r.0.into(), compare_poses(&poses, &track, &a.frame, 0.0));
    }
    log(format!("AMP-05 lệch vị trí: {:?}", a.pose_err));
    a.rbe_active = rbe.get("/active-map").await.1;
    a.platform_active_before_restart = p.get("/v1/active-map").await.1;

    // Khởi động lại platform: tools/e2e.sh thấy tín hiệu thì `docker compose restart x-platform`.
    let sig = env.out.join("restart-platform");
    std::fs::write(&sig, b"").unwrap();
    until("platform khởi động lại", 180.0, async || {
        env.out.join("restart-platform.done").exists().then_some(())
    })
    .await?;
    let p2 = Platform::login(env).await;
    a.platform_active_after_restart = p2.get("/v1/active-map").await.1;
    Ok(a)
}

/// Góc quay ròng (rad, trị tuyệt đối của tổng có dấu) của vị trí thật trong `[t0, t1]`. Mỗi bước gói
/// về (-π, π] nên đi qua chỗ ±π vẫn đúng; lắc qua lại tự triệt nhau, không cộng thành một vòng.
fn yaw_turned(track: &[(f64, f64, f64, f64)], t0: f64, t1: f64) -> f64 {
    let yaws: Vec<f64> = track
        .iter()
        .filter(|p| p.0 >= t0 && p.0 <= t1)
        .map(|p| p.3)
        .collect();
    yaws.windows(2)
        .map(|w| {
            let d = (w[1] - w[0]).rem_euclid(std::f64::consts::TAU);
            if d > std::f64::consts::PI {
                d - std::f64::consts::TAU
            } else {
                d
            }
        })
        .sum::<f64>()
        .abs()
}

#[test]
fn yaw_turned_counts_a_full_turn_across_the_wrap() {
    let wrap = |y: f64| {
        (y + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI
    };
    // Một vòng theo bước 0,5 rad, đi qua chỗ ±π; mẫu ngoài khoảng không tính.
    let track: Vec<_> = (0..=13)
        .map(|k| (f64::from(k), 0.0, 0.0, wrap(f64::from(k) * 0.5)))
        .collect();
    let full = yaw_turned(&track, 0.0, 13.0);
    assert!((full - 6.5).abs() < 1e-9, "{full}");
    assert!((yaw_turned(&track, 0.0, 2.0) - 1.0).abs() < 1e-9);
    assert_eq!(yaw_turned(&track, 20.0, 30.0), 0.0);
    // Quay theo chiều kim đồng hồ cũng tính đủ.
    let cw: Vec<_> = (0..=13)
        .map(|k| (f64::from(k), 0.0, 0.0, wrap(-f64::from(k) * 0.5)))
        .collect();
    assert!((yaw_turned(&cw, 0.0, 13.0) - 6.5).abs() < 1e-9);
    // Lắc ±0,5 rad qua lại 14 lần: tổng trị tuyệt đối là 7 rad nhưng robot không quay vòng nào.
    let wobble: Vec<_> = (0..=14)
        .map(|k| (f64::from(k), 0.0, 0.0, if k % 2 == 0 { 0.0 } else { 0.5 }))
        .collect();
    assert!(yaw_turned(&wobble, 0.0, 14.0) < 1e-9);
}

/// Pose cuối (x, y, yaw) mỗi robot báo sau `t`.
fn last_poses(ev: &Events, t: f64) -> BTreeMap<String, [f64; 3]> {
    let mut out = BTreeMap::new();
    for (_, v) in since(ev, t, "pose") {
        if let (Some(d), Some(x), Some(y), Some(yaw)) = (
            v["deviceId"].as_str(),
            v["x"].as_f64(),
            v["y"].as_f64(),
            v["yaw"].as_f64(),
        ) {
            out.insert(d.to_string(), [x, y, yaw]);
        }
    }
    out
}

fn run_start(ev: &Events) -> f64 {
    ev.lock().unwrap().first().map_or(0.0, |e| e.0)
}

fn scan1() -> &'static Scan {
    match &run().scan1 {
        Ok(s) => s,
        Err(e) => panic!("{e}"),
    }
}

#[test]
fn exp01_three_robots_scan_new_map() {
    let s = scan1();
    assert!(s.done, "phiên {} không thành done", s.scan_id);
    assert_eq!(s.meta["format"], "ros-occupancy", "{}", s.meta);
    let row = &s.platform_row;
    assert_eq!(
        row["coordMapId"], "kho-1",
        "platform không có bản sao kho-1: {row}"
    );
    assert_eq!(
        row["source"], "coord",
        "bản sao kho-1 không phải từ robotics-backend: {row}"
    );
    assert_eq!(
        row["coordVersion"], 1,
        "bản sao kho-1 không phải version 1: {row}"
    );
    let m = &s.measure;
    let cov = m["coverage"].as_f64().unwrap_or(0.0);
    let med = m["wall_median"].as_f64().unwrap_or(f64::INFINITY);
    let p90 = m["wall_p90"].as_f64().unwrap_or(f64::INFINITY);
    assert!(cov >= 0.85, "phủ {cov:.3} < 0,85: {m}");
    // Clarify 8: trung vị ≤ 0,15 m; p90 chỉ ghi lại (lượt đo ADR-0037 cho p90 0,16 m với bản gộp đúng).
    eprintln!("EXP-01 lệch tường: trung vị {med:.3} m, p90 {p90:.3} m, phủ {cov:.3}");
    assert!(med <= 0.15, "lệch tường trung vị {med:.3} m > 0,15: {m}");
}

#[test]
fn exp16_second_scan_from_last_positions() {
    let a = match &run().amp05 {
        Ok(a) => a,
        Err(e) => panic!("{e}"),
    };
    assert!(a.scan2_done, "phiên kho-2 không thành done");
    let m = &a.scan2_measure;
    let cov = m["coverage"].as_f64().unwrap_or(0.0);
    let med = m["wall_median"].as_f64().unwrap_or(f64::INFINITY);
    assert!(cov >= 0.85, "kho-2 phủ {cov:.3} < 0,85: {m}");
    assert!(
        med <= 0.15,
        "kho-2 lệch tường trung vị {med:.3} m > 0,15: {m}"
    );
    for r in ROBOTS {
        let c = a
            .scan2_poses
            .get(r.0)
            .unwrap_or_else(|| panic!("{}: không đo được pose trong phiên kho-2", r.0));
        assert_eq!(
            c.bad_frame, None,
            "{}: pose không theo frame phiên kho-2",
            r.0
        );
        assert!(c.compared >= 10, "{}: chỉ {} pose so được", r.0, c.compared);
        assert!(
            c.worst <= 0.3,
            "{}: trong phiên kho-2 lệch vị trí thật {:.3} m (> 0,3)",
            r.0,
            c.worst
        );
    }
}

/// Kết quả so pose robot báo với vị trí thật (Gazebo).
#[derive(Debug, Clone, PartialEq)]
struct Compared {
    /// Lệch lớn nhất (m) trong các pose so được; vô cực nếu không so được pose nào.
    worst: f64,
    /// Số pose có mẫu vị trí thật để so.
    compared: usize,
    /// Frame sai đầu tiên gặp (kể cả ở pose không so được), không bao giờ bị pose sau xoá.
    bad_frame: Option<String>,
}

fn compare_poses(
    poses: &[Value],
    track: &[(f64, f64, f64, f64)],
    frame: &str,
    lag: f64,
) -> Compared {
    let mut c = Compared {
        worst: f64::NEG_INFINITY,
        compared: 0,
        bad_frame: None,
    };
    for v in poses {
        let f = v["frame"].as_str().unwrap_or_default();
        if f != frame && c.bad_frame.is_none() {
            c.bad_frame = Some(f.to_string());
        }
        let ts = v["ts"].as_f64().unwrap_or(f64::NAN) / 1000.0 - lag;
        if let Some((tx, ty)) = truth_at(track, ts) {
            let d = (v["x"].as_f64().unwrap_or(f64::NAN) - tx)
                .hypot(v["y"].as_f64().unwrap_or(f64::NAN) - ty);
            // NaN (pose thiếu x/y) phải làm hỏng phép đo chứ không bị max() bỏ qua.
            c.worst = if d.is_nan() {
                f64::INFINITY
            } else {
                c.worst.max(d)
            };
            c.compared += 1;
        }
    }
    if c.compared == 0 {
        c.worst = f64::INFINITY;
    }
    c
}

#[test]
fn compare_poses_keeps_the_first_wrong_frame_and_counts_matches() {
    let track: Vec<_> = (0..=20)
        .map(|k| (f64::from(k) * 0.5, 0.0, 0.0, 0.0))
        .collect();
    let pose =
        |ts: f64, x: f64, frame: &str| json!({"ts": ts * 1000.0, "x": x, "y": 0.0, "frame": frame});
    // Pose sai frame lệch ít, rồi pose đúng frame lệch nhiều: frame sai vẫn được giữ.
    let c = compare_poses(
        &[pose(1.0, 0.05, "kho-2"), pose(2.0, 0.10, "kho-1")],
        &track,
        "kho-1",
        0.0,
    );
    assert_eq!(c.bad_frame.as_deref(), Some("kho-2"));
    assert_eq!(c.compared, 2);
    assert!((c.worst - 0.10).abs() < 1e-9, "{c:?}");
    // Không mẫu vị trí thật nào ở thời điểm pose: không so được, lệch là vô cực.
    let c = compare_poses(&[pose(100.0, 0.0, "kho-1")], &track, "kho-1", 0.0);
    assert_eq!((c.compared, c.worst, c.bad_frame), (0, f64::INFINITY, None));
    // Pose thiếu x không được coi là lệch 0.
    let c = compare_poses(
        &[json!({"ts": 1000.0, "y": 0.0, "frame": "kho-1"})],
        &track,
        "kho-1",
        0.0,
    );
    assert_eq!(c.worst, f64::INFINITY);
}

/// Độ trễ lớn nhất (s) từ lúc một robot đi xa `moved` m khỏi chỗ nó đứng lúc có ảnh xem trước gần
/// nhất, tới ảnh kế tiếp (hoặc `t_stop` nếu không còn ảnh). 0 khi không robot nào đi xa giữa hai ảnh.
fn preview_late(
    previews: &[f64],
    tracks: &[Vec<(f64, f64, f64, f64)>],
    t_stop: f64,
    moved: f64,
) -> (f64, usize) {
    // Số cặp (ảnh, robot) có vị trí thật lúc ra ảnh: không có thì không đo được gì.
    let mut checked = 0;
    let mut late = 0.0f64;
    for (i, &base) in previews.iter().enumerate() {
        let next = previews.get(i + 1).copied().unwrap_or(t_stop);
        for track in tracks {
            let Some((bx, by)) = truth_at(track, base) else {
                continue;
            };
            checked += 1;
            let away = track
                .iter()
                .find(|p| p.0 > base && p.0 < next && (p.1 - bx).hypot(p.2 - by) >= moved);
            if let Some(p) = away {
                late = late.max(next - p.0);
            }
        }
    }
    (late, checked)
}

#[test]
fn exp02_preview_late_counts_from_when_a_robot_moved() {
    // Ảnh ở 0 và 20 s; robot đứng tới 12 s rồi đi: trễ 8 s. Robot kia không đi: không tính.
    // Mẫu bắt đầu trước ảnh đầu (truth_at cần một mẫu trước thời điểm hỏi).
    let track: Vec<_> = (-2..=40)
        .map(|k| {
            let t = f64::from(k) * 0.5;
            (t, if t < 12.0 { 0.0 } else { 1.0 }, 0.0, 0.0)
        })
        .collect();
    let still: Vec<_> = (-2..=40)
        .map(|k| (f64::from(k) * 0.5, 0.0, 0.0, 0.0))
        .collect();
    let (late, checked) = preview_late(&[0.0, 20.0], &[track.clone(), still.clone()], 30.0, 0.3);
    assert!((late - 8.0).abs() < 1e-9, "{late}");
    assert_eq!(checked, 4);
    // Không còn ảnh sau 0: tính tới lúc dừng phiên.
    let (late, _) = preview_late(&[0.0], std::slice::from_ref(&track), 25.0, 0.3);
    assert!((late - 13.0).abs() < 1e-9, "{late}");
    assert_eq!(preview_late(&[0.0, 20.0], &[still], 30.0, 0.3), (0.0, 2));
    // Không có vị trí thật lúc ra ảnh: không cặp nào được đo.
    assert_eq!(preview_late(&[100.0], &[track], 130.0, 0.3), (0.0, 0));
}

#[test]
fn exp02_preview_and_poses_while_scanning() {
    let s = scan1();
    let r = run();
    let during: Vec<_> = r
        .events
        .iter()
        .filter(|e| e.0 >= s.t_open && e.0 <= s.t_stop)
        .collect();
    let previews: Vec<f64> = during
        .iter()
        .filter(|e| {
            e.1 == "scan" && e.2["kind"] == "preview" && e.2["scanId"] == s.scan_id.as_str()
        })
        .map(|e| e.0)
        .collect();
    assert!(previews.len() >= 2, "chỉ {} ảnh xem trước", previews.len());
    let gap = previews.windows(2).map(|w| w[1] - w[0]).fold(0.0, f64::max);
    eprintln!(
        "EXP-02: {} ảnh xem trước, khoảng lớn nhất {gap:.1} s",
        previews.len()
    );
    // Bản đồ đổi → ảnh mới ≤ 10 s (founder chọn đo độ trễ, 2026-12-22). Bên ngoài không thấy lúc bản đồ
    // đổi; lấy dấu hiệu: một robot đi xa ≥ 0,3 m khỏi chỗ nó đứng lúc có ảnh trước. Robot cùng đứng thì
    // bản đồ không đổi, không có ảnh là đúng (EXP-07, EXP-08).
    let env = Env::load();
    let tracks: Vec<_> = ROBOTS.iter().map(|r| truth(&env, r.1)).collect();
    let (late, checked) = preview_late(&previews, &tracks, s.t_stop, 0.3);
    eprintln!(
        "EXP-02: ảnh trễ nhất {late:.1} s sau khi robot đi xa 0,3 m ({checked} cặp ảnh-robot)"
    );
    assert!(
        checked * 2 >= previews.len() * tracks.len(),
        "chỉ {checked}/{} cặp ảnh-robot có vị trí thật để đo",
        previews.len() * tracks.len()
    );
    assert!(
        late <= 10.0,
        "robot đã đi xa 0,3 m mà {late:.1} s sau mới có ảnh xem trước (> 10)"
    );
    assert_eq!(
        s.version_before_stop, 404,
        "xem trước đã tạo phiên bản kho-1"
    );

    // Ảnh xem trước theo frame phiên: mọi tin `scan` state của phiên mang đúng frame `POST /v1/scans` trả.
    assert_eq!(
        s.state_frames,
        vec![s.frame.clone()],
        "frame của phiên trên SSE scan khác frame của POST /v1/scans"
    );
    // Vị trí: từ pose đầu tiên theo frame phiên, tới ≤ 20 s sau khi mở phiên (robot nhận lệnh, probe
    // đổi sang frame phiên). Từ đó mọi pose phải cùng frame, cách nhau ≤ 2 s và lệch ≤ 0,3 m.
    for robot in ROBOTS {
        let from = during
            .iter()
            .find(|e| {
                e.1 == "pose" && e.2["deviceId"] == robot.0 && e.2["frame"] == s.frame.as_str()
            })
            .map(|e| e.0)
            .unwrap_or_else(|| panic!("{}: không có pose nào theo frame phiên", robot.0));
        assert!(
            from - s.t_open <= 20.0,
            "{}: pose theo frame phiên tới sau {:.1} s (> 20)",
            robot.0,
            from - s.t_open
        );
        let poses: Vec<&(f64, String, Value)> = during
            .iter()
            .filter(|e| e.0 >= from && e.1 == "pose" && e.2["deviceId"] == robot.0)
            .copied()
            .collect();
        assert!(poses.len() >= 10, "{}: chỉ {} pose", robot.0, poses.len());
        // Gồm cả quãng từ pose cuối tới lúc dừng phiên: robot im giữa chừng cũng là không cập nhật.
        let gap = poses
            .windows(2)
            .map(|w| w[1].0 - w[0].0)
            .chain(poses.last().map(|e| s.t_stop - e.0))
            .fold(0.0, f64::max);
        let track = truth(&env, robot.1);
        let values: Vec<Value> = poses.iter().map(|e| e.2.clone()).collect();
        let c = compare_poses(&values, &track, &s.frame, 0.0);
        assert_eq!(
            c.bad_frame, None,
            "{}: pose không theo frame phiên",
            robot.0
        );
        let worst = c.worst;
        // Chẩn đoán: lệch lớn nhất nếu vị trí báo trễ một khoảng cố định so với vị trí thật.
        let (mut best_lag, mut best) = (0.0f64, f64::INFINITY);
        for k in 0..=20 {
            let lag = f64::from(k) * 0.1;
            let w = compare_poses(&values, &track, &s.frame, lag).worst;
            if w < best {
                (best_lag, best) = (lag, w);
            }
        }
        log(format!(
            "EXP-02 {}: {} pose, khoảng lớn nhất {gap:.2} s, lệch lớn nhất {worst:.3} m; \
             nếu trễ {best_lag:.1} s thì lệch lớn nhất {best:.3} m",
            robot.0,
            poses.len()
        ));
        assert!(gap <= 2.0, "{}: hai pose cách {gap:.2} s > 2", robot.0);
        // Không mẫu vị trí thật nào khớp (truth.py ngừng ghi, lệch đồng hồ) thì không có gì để đo.
        assert!(
            c.compared >= 10,
            "{}: chỉ {} pose so được với vị trí thật",
            robot.0,
            c.compared
        );
        assert!(worst <= 0.3, "{}: lệch {worst:.3} m > 0,3", robot.0);
    }
}

#[test]
fn amp05_reactivate_first_map() {
    let a = match &run().amp05 {
        Ok(a) => a,
        Err(e) => panic!("{e}"),
    };
    assert!(a.scan2_done);
    // Settings: trước khi bấm kho-2 "Đang dùng", kho-1 chưa; bấm "Dùng bản đồ này" ở kho-1 → kho-1 mang
    // dấu, kho-2 mất. Tab `/map` mở từ trước hiện kho-2 rồi tự đổi sang kho-1 (dashboard đổi sang bản
    // đầu). `/map` mặc định chọn kho-1 khi chưa biết bản đang dùng, nên phải thấy kho-2 trước.
    let ui =
        a.ui.as_ref()
            .unwrap_or_else(|| panic!("chưa bấm được trong Settings"));
    assert_eq!(
        ui.badges_before,
        (true, false),
        "dấu 'Đang dùng' trước khi bấm"
    );
    assert!(
        ui.map_before.starts_with("kho-2 v1 ("),
        "/map trước khi bấm hiện {:?}, không phải bản đang dùng kho-2 v1",
        ui.map_before
    );
    assert!(ui.badge, "kho-1 không mang dấu 'Đang dùng'");
    assert!(!ui.old_badge_after, "kho-2 vẫn 'Đang dùng' sau khi bấm");
    assert_eq!(
        ui.map_after,
        format!("kho-1 v1 ({})", a.frame),
        "/map không tự đổi sang kho-1 v1"
    );
    for r in ROBOTS {
        assert_eq!(
            a.robots_done.get(r.0).map(String::as_str),
            Some("applied"),
            "{}",
            r.0
        );
        let turned = a.turned.get(r.0).copied().unwrap_or(0.0);
        assert!(
            turned >= std::f64::consts::TAU,
            "{}: chỉ quay {turned:.2} rad, chưa đủ một vòng",
            r.0
        );
        let drift = a.drift.get(r.0).copied().unwrap_or(f64::INFINITY);
        assert!(
            drift <= 0.1,
            "{}: dịch {drift:.3} m khi quay (> 0,1), không phải quay tại chỗ",
            r.0
        );
        let c = &a.pose_err[r.0];
        assert_eq!(
            c.bad_frame, None,
            "{}: pose không theo frame của kho-1",
            r.0
        );
        assert!(
            c.compared >= 5,
            "{}: chỉ {} pose so được với vị trí thật",
            r.0,
            c.compared
        );
        assert!(
            c.worst <= 0.3,
            "{}: lệch {:.3} m > 0,3 sau khi chọn lại kho-1",
            r.0,
            c.worst
        );
    }
    let sse = a
        .sse_active
        .as_ref()
        .unwrap_or_else(|| panic!("dashboard không nhận SSE active-map kho-1"));
    assert_eq!(sse["coordVersion"], 1, "SSE active-map: {sse}");
    assert_eq!(a.rbe_active["active"]["mapId"], "kho-1", "{}", a.rbe_active);
    for (when, v) in [
        ("trước", &a.platform_active_before_restart),
        ("sau", &a.platform_active_after_restart),
    ] {
        assert_eq!(
            (&v["active"]["coordMapId"], &v["active"]["coordVersion"]),
            (&json!("kho-1"), &json!(1)),
            "platform {when} khi khởi động lại: {v}"
        );
        // Bản sao kho-1 đã nối: `/map` mở theo `mapId`, null thì trang rơi về bản mặc định.
        assert!(
            a.kho1_platform_id.is_string(),
            "không có mapId kho-1 của platform"
        );
        assert_eq!(
            v["active"]["mapId"], a.kho1_platform_id,
            "platform {when} khi khởi động lại: mapId không phải bản sao kho-1: {v}"
        );
    }
}
