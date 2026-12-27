//! EXT-46 (ADR-0030 bước 1, plan v2-e2e): bật gói mẫu bằng file gói → loại task và form hiện → platform
//! tạo task → hai robot giả chạy xong; đổi chủ `traffic@1` khi robot đang chạy → không hai robot một
//! đoạn, robot chạy tiếp; gỡ gói → loại task mất. Kernel chạy một lần suốt bài.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout)]

mod common;

use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use common::{Api, Env, Proc, Shared, eventually, free_port, watch};
use serde_json::{Value, json};

const TASK_TYPE: &str = "sample-task-handler.go-to";
const LEN: usize = 30;
/// `(robot, đoạn đứng, node đích, đoạn cuối)`: hai tuyến chồng nhau trên s4..s19.
const ROBOTS: [(&str, &str, &str, &str); 2] = [
    ("robot-000", "s0", "n20", "s19"),
    ("robot-001", "s4", "n26", "s25"),
];
/// Khoảng giữa hai bước (ms) theo thứ tự `ROBOTS`: robot-000 nhanh hơn, đuổi kịp robot-001 đi trước
/// nên giao thông phải bắt nó chờ (tranh chấp thật, không thì "không hai robot một đoạn" đúng sẵn).
const STEP_MS: [&str; 2] = ["300", "700"];

fn graph() -> String {
    let nodes: Vec<Value> = (0..=LEN)
        .map(|k| json!({"id": format!("n{k}"), "x": k as f64, "y": 0.0}))
        .collect();
    let segs: Vec<Value> = (0..LEN)
        .map(|k| json!({"id": format!("s{k}"), "from": format!("n{k}"), "to": format!("n{}", k + 1), "lengthM": 1.0}))
        .collect();
    json!({"v": 1, "frame": "map", "nodes": nodes, "segments": segs}).to_string()
}

/// File gói đang bật: ba gói mặc định, gói `traffic` id `traffic`, thêm `sample-task-handler` nếu `sample`.
fn write_packages(path: &Path, tenant: &str, traffic: &str, sample: bool) {
    let mut list = vec![
        json!({"id": "coord-alloc", "provides": ["allocation@1"]}),
        json!({"id": "coord-routing", "provides": ["routing@1"]}),
        json!({"id": "coord-transport", "provides": ["task-handler@1"]}),
        json!({"id": traffic, "provides": ["traffic@1"]}),
    ];
    if sample {
        list.push(json!({"id": "sample-task-handler", "provides": ["task-handler@1"]}));
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, json!({"tenants": {tenant: list}}).to_string()).unwrap();
    std::fs::rename(tmp, path).unwrap();
}

/// Loại task của gói trong `/task-types`: `Ok(None)` chỉ khi API trả 200 mà không có loại đó.
/// Lỗi API (non-200, timeout, thân sai) là `Err`, không bao giờ bị hiểu là "không có".
async fn has_type(c: &Api, tenant: &str) -> Result<Option<Value>, String> {
    let (s, v) = c.get(&format!("/v1/tenants/{tenant}/task-types")).await;
    if s != 200 {
        return Err(format!("GET task-types: {s} {v}"));
    }
    let items = v["items"]
        .as_array()
        .ok_or_else(|| format!("GET task-types: thiếu items: {v}"))?;
    Ok(items.iter().find(|t| t["type"] == TASK_TYPE).cloned())
}

async fn traffic_owner(c: &Api, tenant: &str) -> Option<(String, i64)> {
    let (s, v) = c.get(&format!("/v1/tenants/{tenant}/packages")).await;
    if s != 200 {
        return None;
    }
    v["items"].as_array()?.iter().find_map(|p| {
        let slot = p["slots"]
            .as_array()?
            .iter()
            .find(|s| s["interface"] == "traffic@1")?;
        Some((p["id"].as_str()?.to_string(), slot["epoch"].as_i64()?))
    })
}

async fn task_state(c: &Api, tenant: &str, id: &str) -> String {
    let (_, v) = c.get(&format!("/v1/tenants/{tenant}/tasks/{id}")).await;
    v["state"].as_str().unwrap_or("").to_string()
}

/// Dừng bài: in log mọi tiến trình rồi panic.
fn fail(procs: &[&Proc], world: &Shared, msg: &str) -> ! {
    for p in procs {
        println!("{}", p.tail(60));
    }
    let w = world.lock().unwrap();
    println!(
        "vị trí: {:?}\nsố bước: {:?}\nepoch grant: {:?}",
        w.at, w.moves, w.epochs
    );
    let v = &w.violations;
    let shown = v.len().min(20);
    println!("vi phạm ({}):\n{}", v.len(), v[..shown].join("\n"));
    panic!("{msg}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn ext46_enable_swap_disable_package_via_api() {
    let env = Env::load();
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    // Tenant mới mỗi lượt: Postgres của hạ tầng giữ dữ liệu giữa các lượt, bản đồ phải là factory-1@1.
    let tenant = format!("e2e{}", secs % 1_000_000_000);
    let work = env.work.join(&tenant);
    std::fs::create_dir_all(&work).unwrap();
    let w = |name: &str, text: &str| {
        let p = work.join(name);
        std::fs::write(&p, text).unwrap();
        p
    };
    let s = |p: &Path| p.to_str().unwrap().to_string();

    // Cert Coord API của lượt: kernel, platform, gói mẫu (O = tenant).
    let api_dir = work.join("api");
    let o = Command::new(env.rbe_bin.join("e2e-certs"))
        .args([
            &s(&api_dir),
            "--tenant",
            &tenant,
            "--package",
            "sample-task-handler",
        ])
        .output()
        .unwrap();
    assert!(
        o.status.success(),
        "e2e-certs: {}",
        String::from_utf8_lossy(&o.stderr)
    );

    // Bản đồ + đồ thị đường thẳng s0..s29.
    let api = free_port();
    let health = loop {
        let p = free_port();
        if p != api {
            break p;
        }
    };
    let base = format!("https://localhost:{api}");
    let graph = w("graph.json", &graph());
    let map: Vec<u8> = b"PK\x03\x04"
        .iter()
        .copied()
        .chain((0..4092u32).map(|i| (i * 7 % 251) as u8))
        .collect();
    let map_path = work.join("map.zip");
    std::fs::write(&map_path, map).unwrap();
    let o = Command::new(env.rbe_bin.join("rbe-service"))
        .args([
            "map",
            "import",
            "--tenant",
            &tenant,
            "--public-base-url",
            &base,
        ])
        .args([
            "--map-id",
            "factory-1",
            "--format",
            "ros-occupancy",
            "--frame",
            "map",
        ])
        .args(["--file", &s(&map_path), "--resolution", "0.05"])
        .args(["--origin-x", "0", "--origin-y", "0", "--origin-yaw", "0"])
        .args(["--graph", &s(&graph)])
        .env("RBE_DATABASE_URL", &env.db)
        .output()
        .unwrap();
    assert!(
        o.status.success(),
        "map import: {}",
        String::from_utf8_lossy(&o.stderr)
    );

    let fleet = w(
        "fleet.json",
        &json!({"v": 1, "tenants": {&tenant: ROBOTS.iter().map(|r| json!({"deviceId": r.0, "capabilities": ["coord"]})).collect::<Vec<_>>()}}).to_string(),
    );
    let packages = work.join("packages.json");
    write_packages(&packages, &tenant, "coord-traffic", false);
    let types = work.join("types");
    std::fs::create_dir_all(&types).unwrap();
    std::fs::copy(
        env.rb_dir
            .join("api/testvectors/valid/task-type-transport.json"),
        types.join("transport.json"),
    )
    .unwrap();
    let routes = w("routes.json", r#"{"routes":[]}"#);

    let ca = |f: &str| s(&env.mqtt_ca.join(f));
    let mut kernel = Proc::spawn(
        "rbe-service",
        Command::new(env.rbe_bin.join("rbe-service"))
            .args(["--instance-id", "e2e-1"])
            .args(["--api-listen", &format!("127.0.0.1:{api}")])
            .args(["--health-listen", &format!("127.0.0.1:{health}")])
            .args(["--tls-cert", &s(&api_dir.join("api-server.pem"))])
            .args(["--tls-key", &s(&api_dir.join("api-server.key"))])
            .args(["--client-ca", &s(&api_dir.join("api-ca.pem"))])
            .args(["--database-url", &env.db])
            .args(["--mqtt-host", &env.mqtt_host, "--mqtt-port", "8883"])
            .args([
                "--mqtt-cert",
                &ca("coord.pem"),
                "--mqtt-key",
                &ca("coord.key"),
            ])
            .args(["--mqtt-ca", &ca("ca.pem")])
            .args(["--tenants", &tenant, "--task-types-dir", &s(&types)])
            .args(["--public-base-url", &base, "--traffic-map", "factory-1@1"])
            .args(["--lease-routes-file", &s(&routes)])
            .args(["--fleet-file", &s(&fleet), "--fleet-poll-ms", "200"])
            .args([
                "--packages-file",
                &s(&packages),
                "--packages-scan-ms",
                "200",
            ])
            .args(["--traffic-package-ids", "coord-traffic,coord-traffic-b"])
            .args(["--traffic-scan-ms", "200"])
            .args(["--lease-ttl-ms", "1000", "--lease-unreachable-ms", "1500"])
            .env("RUST_LOG", "info"),
        None,
    );
    let world: Shared = Arc::default();
    let plat = Api::new(&base, &api_dir, "platform");

    let up = eventually(Duration::from_secs(60), || {
        let plat = plat.clone();
        let tenant = tenant.clone();
        async move {
            traffic_owner(&plat, &tenant)
                .await
                .is_some_and(|(id, _)| id == "coord-traffic")
        }
    })
    .await;
    if !up {
        fail(
            &[&kernel],
            &world,
            "kernel không lên hoặc coord-traffic chưa giữ traffic@1",
        );
    }

    // Người quan sát lease, rồi hai robot giả (vị trí thật qua stdout).
    watch(&env, &tenant, world.clone()).await;
    for (dev, at, _, _) in ROBOTS {
        world
            .lock()
            .unwrap()
            .at
            .insert(dev.to_string(), at.to_string());
    }
    let robots: Vec<Proc> = ROBOTS
        .iter()
        .zip(STEP_MS)
        .map(|((dev, at, _, _), step)| {
            let wd = world.clone();
            Proc::spawn(
                dev,
                Command::new(env.rbe_bin.join("sim-robot"))
                    .args(["--tenant", &tenant, "--device", dev, "--at", at])
                    .args(["--mqtt-host", &env.mqtt_host, "--certs", &s(&env.mqtt_ca)])
                    .args(["--step-ms", step]),
                Some(Box::new(move |l: &str| {
                    if let Ok(v) = serde_json::from_str::<Value>(l)
                        && let (Some(d), Some(seg)) = (v["device"].as_str(), v["segment"].as_str())
                    {
                        wd.lock().unwrap().moved(d, seg);
                    }
                })),
            )
        })
        .collect();
    // Robot chưa có vị trí ở kernel lúc gói xin chặng → 422 no_route; gói mẫu thử lại (≤ 30 s) nên
    // không cần chờ ở đây (Coord API không có cổng đọc vị trí robot rảnh).

    // Gói mẫu chạy nhưng chưa bật: kernel từ chối đăng ký, loại task chưa có.
    let pkg = Proc::spawn(
        "sample-task-handler",
        Command::new(env.pk_bin.join("sample-task-handler"))
            .args(["--base-url", &base, "--tenant", &tenant])
            .args(["--cert", &s(&api_dir.join("pkg-sample-task-handler.pem"))])
            .args(["--key", &s(&api_dir.join("pkg-sample-task-handler.key"))])
            .args(["--ca", &s(&api_dir.join("api-ca.pem"))])
            .args(["--poll-ms", "300", "--heartbeat-ms", "2000"]),
        None,
    );
    let procs = [&kernel as &Proc, &pkg, &robots[0], &robots[1]];
    let refused = eventually(Duration::from_secs(20), || {
        let k = kernel.has(&[
            "package.not_enabled",
            "\"packageId\":\"sample-task-handler\"",
        ]);
        async move { k }
    })
    .await;
    if !refused {
        fail(
            &procs,
            &world,
            "kernel chưa từng từ chối đăng ký của sample-task-handler (gói chưa bật)",
        );
    }
    match has_type(&plat, &tenant).await {
        Ok(None) => {}
        Ok(Some(_)) => fail(
            &procs,
            &world,
            "loại task của gói có trước khi gói được bật",
        ),
        Err(e) => fail(&procs, &world, &e),
    }

    // Bật gói bằng file → loại task và form hiện.
    write_packages(&packages, &tenant, "coord-traffic", true);
    let shown = eventually(Duration::from_secs(20), || {
        let plat = plat.clone();
        let tenant = tenant.clone();
        async move { matches!(has_type(&plat, &tenant).await, Ok(Some(_))) }
    })
    .await;
    if !shown {
        fail(
            &procs,
            &world,
            "bật gói mà loại sample-task-handler.go-to không hiện trong /task-types",
        );
    }
    let ty = match has_type(&plat, &tenant).await {
        Ok(Some(t)) => t,
        other => fail(&procs, &world, &format!("đọc lại loại task: {other:?}")),
    };
    assert_eq!(
        ty["paramsSchema"]["required"],
        json!(["robot", "to"]),
        "form: {ty}"
    );
    assert!(
        ty["paramsSchema"]["properties"]["to"]["title"].is_string(),
        "form: {ty}"
    );

    // Platform tạo hai task chồng tuyến.
    let mut ids = Vec::new();
    for (dev, _, to, _) in ROBOTS {
        let (st, v) = plat
            .post(
                &format!("/v1/tenants/{tenant}/tasks"),
                &format!("e2e-{tenant}-{dev}"),
                &json!({"type": TASK_TYPE, "params": {"robot": dev, "to": to}}),
            )
            .await;
        if st != 201 {
            fail(&procs, &world, &format!("tạo task cho {dev}: {st} {v}"));
        }
        ids.push(v["id"].as_str().unwrap().to_string());
    }

    // Cả hai robot đã đi ≥ 2 đoạn → đổi chủ traffic@1 khi đang chạy.
    let moving = eventually(Duration::from_secs(40), || {
        let w = world.clone();
        async move {
            let w = w.lock().unwrap();
            ROBOTS
                .iter()
                .all(|r| w.moves.get(r.0).copied().unwrap_or(0) >= 2)
        }
    })
    .await;
    if !moving {
        fail(&procs, &world, "robot không đi sau khi tạo task");
    }
    let (_, old_epoch) = traffic_owner(&plat, &tenant).await.unwrap();
    write_packages(&packages, &tenant, "coord-traffic-b", true);
    let swapped = eventually(Duration::from_secs(30), || {
        let plat = plat.clone();
        let tenant = tenant.clone();
        async move {
            traffic_owner(&plat, &tenant)
                .await
                .is_some_and(|(id, e)| id == "coord-traffic-b" && e > old_epoch)
        }
    })
    .await;
    if !swapped {
        fail(
            &procs,
            &world,
            "chủ traffic@1 không chuyển sang coord-traffic-b",
        );
    }
    // Bước robot đi sau khi chủ mới đã nhận traffic@1.
    let before: usize = world.lock().unwrap().moves.values().sum();
    {
        let w = world.lock().unwrap();
        if ROBOTS
            .iter()
            .all(|r| w.at.get(r.0).map(String::as_str) == Some(r.3))
        {
            drop(w);
            fail(
                &procs,
                &world,
                "robot đã tới đích trước khi đổi gói: bài không kiểm được đổi khi đang chạy",
            );
        }
    }

    // Hai task xong, robot ở đúng đích; vi phạm "hai robot một đoạn" thì dừng ngay.
    for id in &ids {
        let done = eventually(Duration::from_secs(120), || {
            let plat = plat.clone();
            let tenant = tenant.clone();
            let id = id.clone();
            let bad = !world.lock().unwrap().violations.is_empty();
            async move { bad || task_state(&plat, &tenant, &id).await == "done" }
        })
        .await;
        if !world.lock().unwrap().violations.is_empty() {
            fail(&procs, &world, "hai robot một đoạn");
        }
        if !done {
            let st = task_state(&plat, &tenant, id).await;
            fail(
                &procs,
                &world,
                &format!("task {id} không tới done (đang {st})"),
            );
        }
    }
    {
        let w = world.lock().unwrap();
        let after: usize = w.moves.values().sum();
        assert!(after > before, "robot không đi tiếp sau khi đổi gói");
        for (dev, _, _, last) in ROBOTS {
            assert_eq!(
                w.at.get(dev).map(String::as_str),
                Some(last),
                "{dev} không ở đích; {:?}",
                w.at
            );
        }
        assert!(
            w.epochs.iter().any(|(e, _)| *e > old_epoch),
            "không thấy grant epoch > {old_epoch} (epoch slot trước khi đổi gói): {:?}",
            w.epochs
        );
        if !w.violations.is_empty() {
            let v = w.violations.join("\n");
            drop(w);
            fail(&procs, &world, &format!("hai robot một đoạn:\n{v}"));
        }
    }

    // Gỡ gói → loại task mất.
    write_packages(&packages, &tenant, "coord-traffic-b", false);
    let gone = eventually(Duration::from_secs(30), || {
        let plat = plat.clone();
        let tenant = tenant.clone();
        async move { matches!(has_type(&plat, &tenant).await, Ok(None)) }
    })
    .await;
    if !gone {
        fail(
            &procs,
            &world,
            "gỡ gói mà loại sample-task-handler.go-to vẫn còn",
        );
    }

    // Kernel không khởi động lại suốt bài.
    // Tiến trình còn sống, và chỉ khởi động (migrate) đúng một lần.
    assert!(kernel.alive(), "kernel đã thoát");
    assert_eq!(
        kernel.count("migrate xong"),
        1,
        "kernel khởi động lại giữa bài"
    );
    let w = world.lock().unwrap();
    println!(
        "EXT-46: task {ids:?} done; epoch grant {:?}; số bước {:?}",
        w.epochs, w.moves
    );
}
