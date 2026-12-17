# e2e/ — test cần các thành phần thật của nhiều repo đội cùng chạy

Test ID ở đây chỉ quan sát được khi các repo đội ghép lại (ADR-0019). Cách dựng: ADR-0030.

## Chạy

```
./mo e2e
```

`tools/e2e.sh` (trên host, cần docker) làm lần lượt:

1. Dựng Postgres và EMQX (mTLS, cùng cấu hình broker với test [I] của robotics-backend) trong compose
   `e2e/compose.yml` (project `mechops-e2e`).
2. Trong runner (image dev của robotics-backend): `build.sh` build `rbe-service`, `it-certs`,
   `e2e-certs`, `sim-robot` (robotics-backend) và `sample-task-handler` (mechops-packages), sinh cert MQTT.
3. `run.sh` chạy test Rust trong `e2e/tests/`; output ở `e2e/out/last.txt` rồi vào tracker
   (`./mo e2e-track` → `track.py --cargo`).

Biến môi trường:

| Biến | Mặc định | Dùng khi |
|---|---|---|
| `E2E_RB_DIR` | `../../mechops-robotics-backend` (tính từ `e2e/`) | CI trỏ sang `../repos/robotics-backend` |
| `E2E_PK_DIR` | `../../mechops-packages` | CI trỏ sang `../repos/packages` |
| `E2E_CARGO_TARGET`, `E2E_CARGO_HOME` | volume riêng `mechops-e2e_*` | máy dev đặt `mechops-robotics-backend-dev_cargo-target` / `_cargo-home` để khỏi build lại kernel |

## Bài hiện có

| ID | File | Nội dung |
|---|---|---|
| EXT-46 | `tests/ext46_package_via_api.rs` | Bật gói mẫu bằng file gói → loại task và form hiện → tạo task → hai robot giả chạy xong; đổi chủ `traffic@1` khi robot chạy → không hai robot một đoạn; gỡ gói → loại task mất; kernel không khởi động lại |

Bước 2 (EXT-44: platform, dashboard, trình duyệt, agent thật) chưa làm — ADR-0030.
Các ID E2E khác của repo chính (PRV-01..05, TEL-03/04, TRM, LOD, COE, APP-04/06/08) chưa có bài.
