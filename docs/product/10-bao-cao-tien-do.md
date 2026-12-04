# Báo cáo tiến độ Phase 0 — 2026-12-04

> Báo cáo do người viết, chụp tại một thời điểm. Nguồn số liệu: `docs/test-status.json`
> của `mechops-agent` (develop `488ddce`) và `mechops-platform` (nhánh PR #9 `495114f`),
> gom theo catalog `docs/product/05-test-catalog.md` (53 ID). `docs/test-status.md` và
> `docs/PROGRESS.md` của repo chính vẫn ghi 0/53 vì chưa có lệnh gom tracker từ repo đội
> (`./mo status --all`, xem mục 6) — đó là con số của repo chính, không phải của sản phẩm.
> Bản HTML: `docs/product/html/tien-do.html`.

## 1. Tóm tắt

- **23/53 test ID xanh (43%)**, mọi ID có evidence trong CI. [U] 2/2, [I] 21/42, [H] 0/9.
- **M1 và M1–M2: toàn bộ ID máy chạy được đã xanh (14/14).** Còn PRV-05 và TEL-07, cả hai
  là [H] — cần founder chạy trên Jetson + Pi thật (`./mo hw-test`).
- **M2: 8/10.** Còn PRB-02 [I] (cần ros2-probe C++ + ROS 2 trong CI) và PRB-06 [H].
- **Server đã chuyển sang Rust** (ADR-0021) — cùng ngôn ngữ với agent; gate rút lui của
  ADR-0012 (PRV-01 và TEL-03 xanh trong 8 tuần) đã qua.
- **Sản phẩm chạy được đầu-cuối:** agent thật enroll vào server thật, lên online, mất mạng
  thành offline; dashboard Next.js đăng nhập, danh sách thiết bị cập nhật realtime, biểu đồ
  telemetry; vendor cài cả instance bằng `deploy/install.sh` (Caddy HTTPS, EMQX mTLS,
  TimescaleDB).

## 2. Theo milestone

| Milestone | Xanh | Còn lại |
|---|---|---|
| M1 — agent v0 + provisioning | 8/9 | PRV-05 [H] |
| M1–M2 — telemetry/offline (nhóm C) | 6/7 | TEL-07 [H] |
| M2 — probe ROS 2 + dashboard v0 | 8/10 | PRB-02 [I], PRB-06 [H] |
| M3 — OTA ⭐ | 0/12 | chưa bắt đầu |
| M4 — alert | 0/4 | chưa bắt đầu |
| M4–M5 — terminal/log | 0/4 | chưa bắt đầu |
| M5 — white-label, installer | 1/4 | INS-02 xanh (PR #9 chờ merge); WLB-01, INS-01 [H], INS-03 |
| M6 — hardening | 0/3 | chưa bắt đầu |

Nghiệm thu M1 theo master plan còn hai điều kiện người: biên bản PRV-05, TEL-07, và "dashboard
thấy 2 thiết bị thật online/offline realtime" (phần mềm đã sẵn: DSH-02, TEL-03).

## 3. Chi tiết từng ID đã xanh

| ID | Tầng | Kịch bản | Repo |
|---|---|---|---|
| PRV-01 | I | Enroll token hợp lệ → cert, lên online | platform |
| PRV-02 | I | Token đã dùng/hết hạn bị từ chối, không rác | platform |
| PRV-03 | I | Gia hạn cert qua mTLS, không ngắt phiên | platform |
| PRV-04 | I | Cert hết hạn hoàn toàn: không crash-loop | agent |
| ACL-01 | I | Agent A publish topic của B → bị ngắt | platform |
| ACL-02 | I | Subscribe wildcard bị giới hạn | platform |
| ACL-03 | I | Không cert → chặn ở tầng TLS | platform |
| ACL-04 | I | Payload > 64 KB bị từ chối | agent |
| TEL-01 | U | Test vector validate đúng ở cả hai phía | agent, platform |
| TEL-02 | I | Chạy dài không leak, seq liền | agent |
| TEL-03 | I | Rút mạng → LWT → agent và device offline | platform |
| TEL-04 | I | Replay đúng seq/ts; server khử trùng, giữ thứ tự | agent, platform |
| TEL-05 | I | Buffer 24h, downsample | agent |
| TEL-06 | I | Lệch giờ > 30s có event cảnh báo và hết cảnh báo | agent |
| PRB-01 | U | Probe sai apiVersion bị từ chối sạch | agent |
| PRB-03 | I | Probe chết/treo → device degraded + PROBE_DOWN | agent |
| PRB-04 | I | Probe khởi động lại không nhân đôi inventory | agent |
| PRB-05 | I | Hai probe cùng lúc, data không lẫn device | agent |
| DSH-01 | I | Đăng nhập argon2 + JWT, RBAC admin/viewer | platform |
| DSH-02 | I | Trạng thái device realtime qua SSE, đúng tenant | platform |
| DSH-03 | I | Telemetry theo khoảng cho biểu đồ | platform |
| DSH-04 | I | Dashboard cùng origin: cookie httpOnly, proxy, SSE | platform |
| INS-02 | I | `install.sh` chạy lại không mất dữ liệu | platform (PR #9) |

## 4. Việc đã giao theo repo

**mechops-agent** (public; tag `v0.1.0`, `spec-v0.3.0`)
- Workspace Rust (ADR-0012), hợp đồng MQTT v0.1 (5 message, AsyncAPI 0.2.0) và Probe API v1
  (hello/helloAck/data/event/ping), kiểu sinh bằng typify.
- Agent: enroll/renew, mTLS + LWT, outbox SQLite (chỉ xoá khi PUBACK), replay theo seq,
  downsample 24h, đo lệch giờ SNTP, probe hub Unix socket (ping, degraded, inventory hợp nhất),
  unit systemd.
- Plan đã đóng: `m1-hop-dong-v01`, `m1-agent-ket-noi`, `m1-agent-offline`, `m2-probe-hub`.

**mechops-platform** (PR #1–#8 đã merge, #9 chờ CI)
- Server Rust: CA của instance (khoá PKCS#8 mã hoá, WEB-0001), enroll/renew, ACL EMQX theo
  Postgres, ingest status/inventory/state/events/telemetry (TimescaleDB), đăng nhập + RBAC,
  SSE qua Postgres NOTIFY/LISTEN, API telemetry, OpenAPI 0.3.0.
- Dashboard Next.js 16: đăng nhập, danh sách device realtime, chi tiết + biểu đồ ECharts, tạo
  enroll token cho admin.
- Deploy (PR #9): image release server/dashboard, compose thật, Caddy (WEB-0002),
  `install.sh` idempotent.
- Plan đã đóng: `m1-danh-tinh`, `m1-trang-thai`, `m2-dashboard-api`, `m2-dashboard-ui`,
  `m0-deploy-compose`.

**MechOps (repo chính)**: ADR-0021 (server Rust); catalog thêm nhóm J · DSH (DSH-01..04);
`track.py` tự thêm ID mới của catalog vào tracker. **mechops-mobile**, **robotics-backend**:
chỉ đồng bộ catalog/công cụ — chưa có việc tính năng.

## 5. Quyết định trong đợt này

| Quyết định | Ở đâu | Ai quyết |
|---|---|---|
| Server viết bằng Rust, bỏ Go | ADR-0021 | founder |
| Listener HTTPS mTLS tuỳ chọn, khoá CA mã hoá PKCS#8 | WEB-0001 | agent (uỷ quyền) |
| Caddy kết thúc TLS trước dashboard | WEB-0002 | founder |
| SNTP viết tay cho đo lệch giờ | ROB-0002 | agent (uỷ quyền) |
| SSE đi qua Postgres NOTIFY/LISTEN | platform S0002 | agent (uỷ quyền) |
| Next 16 + ECharts 6 thay 15/5 (lỗ hổng npm audit) | platform S0003 | agent (uỷ quyền) |
| Cấp ACL device mặc định ngay lúc enroll (lỗi do smoke test tìm ra) | platform PR #5 | agent (uỷ quyền) |

## 6. Rủi ro và việc còn mở

- **Test [H] chưa chạy (9 ID):** PRV-05, TEL-07, PRB-06 chặn nghiệm thu M1/M2. Cần founder
  với Jetson + Pi.
- **PRB-02:** cần ros2-probe C++ (rclcpp, ADR-0013) và ROS 2 trong CI (ADR-0018) — việc lớn
  kế tiếp của M2.
- **Repo chính chưa gom tracker** (`./mo status --all` trong kế hoạch 09-tach-repo chưa làm):
  `master-plan.html` và `PROGRESS.md` ở đây vẫn 0/53. Submodule còn ghim `v0.0.2`/`v0.0.1`.
- **CI GitHub Actions** từng kẹt hàng đợi > 26 giờ (2026-12-02): workflow `pull_request` không
  chạy khi PR conflict với commit nightly; phải merge develop vào nhánh.
- **Deploy:** IPv6 chưa hỗ trợ; Node tải về chưa kiểm SHASUMS; đổi SAN/mật khẩu Postgres sau
  khi cài không qua `.env`.
- **Máy dev Windows:** shim docker không chuyển biến môi trường, stdin, dấu `\` — đã có cách
  tránh trong `mo` và script, ghi trong memory.

## 7. Việc tiếp theo

1. Merge platform PR #9; gắn tag release `mechops-platform v0.2.0`, `mechops-agent v0.1.1`;
   nâng submodule repo chính qua PR.
2. `./mo status --all` ở repo chính: gom `test-status.json` của repo đội theo tag ghim.
3. PRB-02: ros2-probe C++ + sim ROS 2 trong CI.
4. Founder: biên bản PRV-05, TEL-07, PRB-06 trên phần cứng.
5. Mở M3 — OTA (12 ID, trọng tâm Phase 0).
