# 12 — Bàn giao cho các đội (2026-12-05)

> Đọc trước: `constitution.md`, `CLAUDE.md`, `11-chuc-nang-platform.md` (định nghĩa chức năng),
> `10-bao-cao-tien-do.md` (đã làm gì), `08-master-plan.md` (milestone). Mọi lệnh qua `./mo`.
> Không ai cần hỏi lại các quyết định đã có ADR — đọc ADR.

## 0. Bắt đầu trong 15 phút

```
# repo đội clone CẠNH repo chính (README mục "Bố cục máy dev"), code ở đó, không trong repos/
git clone <url>/MechOps && git clone <url>/mechops-<repo>
cd mechops-<repo>
./mo doctor          # máy thiếu gì (chỉ cần Docker, ADR-0010)
./mo up              # giữ container dev ấm
./mo next            # đang ở bước nào của quy trình — hoặc gõ /dev trong Claude Code
./mo verify          # lệnh DUY NHẤT cập nhật tracker
```

Quy trình: `./mo steer plan new` → `/feature` → `/tech-plan` → `/task <ID>` (test đỏ trước) →
`./mo verify` → `/audit` → commit có `Implements: <ID>` → PR vào `develop`. Không merge `main`.

## 1. Hợp đồng giữa các đội — chỗ đọc, ai làm chủ

| Hợp đồng | File | Chủ | Tag hiện tại |
|---|---|---|---|
| MQTT agent ↔ server, Probe API | `mechops-agent/specs/` | agent | `spec-v0.3.0` |
| REST + SSE server ↔ dashboard/mobile | `mechops-platform/api/openapi.yaml` | platform | `api-v0.0.1` (mã đã ở 0.3.0 — cần tag mới, việc P0 bên dưới) |
| Coord API, sự kiện robotics-backend | `mechops-robotics-backend/api/` | robotics-backend | chưa có |
| Webhook provider cài gói | `mechops-platform/api/provider.yaml` | platform | chưa có (ADR-0023) |

Luật phiên bản (ADR-0019, ADR-0020): minor chỉ thêm; bên nhận chấp nhận N và N-1; major cần
ADR ở repo chính. Sửa `specs/` phải khai trong `contract:` của plan.

## 2. mechops-agent (Rust, public)

**Đã có** (`v0.1.0`, `spec-v0.3.0`): enroll/renew, mTLS + LWT, outbox SQLite, replay theo seq,
downsample 24h, đo lệch giờ, probe hub Unix socket. 11/23 ID của agent xanh.

**Việc tiếp theo, theo thứ tự:**

1. **PRB-02** — `ros2-probe` C++ (ADR-0013): node list, topic hz, battery, **pose kèm `frame`**
   (3D cần — ADR-0022), sim ROS 2 trong CI (ADR-0018).
2. **M3 OTA** — OTA-01..08, OTA-10..12: state machine `Persisted<_>`, SQLite trước hành động,
   pull theo digest (constitution #3). Master plan mục M3.
3. **Spec minor cho cấu hình robot** — channel `devices/{deviceId}/config` (retained) và
   `config/reported`, schema + test vector, tag `spec-v0.4.0`. Quyết câu hỏi Q2 của
   `11-chuc-nang-platform.md` (áp cấu hình vào file mount hay ROS param qua probe). Plan mới,
   khai `contract:`.
4. Kênh `coord/` (ADR-0020 kênh C) và watchdog lease + `epoch` — **chỉ bắt đầu khi
   robotics-backend đã có bản nháp `api/`**.

**Cần người (founder):** biên bản [H] PRV-05, TEL-07, PRB-06 trên Jetson + Pi.

## 3. mechops-platform (server Rust + dashboard Next.js + deploy)

**Đã có** (develop `924546b`): CA instance, enroll/renew, ACL EMQX, ingest, đăng nhập + RBAC,
SSE qua NOTIFY/LISTEN, API telemetry, dashboard (đăng nhập, danh sách realtime, biểu đồ, enroll
token), deploy compose + Caddy + `install.sh` idempotent.

**Việc tiếp theo, theo thứ tự:**

0. **P0 — phát hành:** tag `v0.2.0` và `api-v0.3.0` (mã OpenAPI đã ở 0.3.0) để mobile và
   repo chính ghim được.
1. **M2b — quản lý robot + 3D** (`11-chuc-nang-platform.md` mục 3.2–3.3, ADR-0022):
   - thêm nhóm RBT-01..04, MAP-01..05 vào catalog **ở repo chính trước** (mục 5 bên dưới);
   - plan `m2b-quan-ly-robot`: sửa/xoá robot, nhóm, model robot (upload zip URDF), thu hồi cert;
   - plan `m2b-ban-do-3d`: upload bản đồ ROS, volume `assets`, SSE `pose`, trang 3D với
     `three` + `@react-three/fiber` + `urdf-loader` (ghim phiên bản, `npm audit` sạch).
2. **M3 phía server:** OTA-09 (wave), deployment UI; cấu hình robot CFG-01..04 (sau khi agent
   tag `spec-v0.4.0`); provider ngoài PKG-01..04 + `api/provider.yaml` (ADR-0023).
3. M4–M5 như master plan: ALT, TRM-02, WLB-01, INS-01, INS-03.

**Luật an ninh khi viết endpoint mới:** mỗi endpoint trả lời được ba câu — ai được gọi, đầu vào
sai thì sao, ghi log gì (skill `security-guard`). Không log cert/khoá/token/payload thô; mọi
truy vấn dữ liệu thiết bị lọc theo tenant.

## 4. mechops-robotics-backend (repo đóng, đội riêng)

**Đã có:** khung repo, catalog, công cụ. **Chưa có mã.** `RBE-0001` (chọn stack) đang draft.

**Việc tiếp theo, theo thứ tự:**

1. Viết `RBE-0001` (ngôn ngữ, framework HTTP, client MQTT 5, Postgres) — quyết định của đội.
2. Bản nháp hợp đồng theo ADR-0020: `api/coord.yaml` (task lõi `id/type/state/version/robots/
   params/created_at`, `GET /v1/task-types` trả JSON Schema, `capabilities`, **bản đồ theo
   digest** — platform kéo về làm bản sao hiển thị 3D, ADR-0022) và `api/events.yaml` (kênh B).
   Kèm test vector. Tag `coord-v0.1.0`.
3. Gửi đội web và đội agent duyệt hợp đồng (ADR-0020: bên nhận duyệt).
4. Kịch bản kiểm chứng 1, 2, 4, 9 của ADR-0020 phải qua trên `mechops-agent/sim` **trước khi
   chạy robot thật**. Nhóm test ID cho các kịch bản này thêm vào catalog repo chính trước.

Ranh giới: không nói chuyện với người dùng; không điều khiển chuyển động trực tiếp (chỉ cấp
lease); ACL chỉ `devices/+/coord/#` và `services/coord/#`.

## 5. mechops-mobile

Chưa có việc tính năng (spec v2: mobile ngoài scope Phase 0). `MOB-0001` draft. Khi bắt đầu:
`./mo api-sync api-v0.3.0` sau khi platform tag.

## 6. Repo chính (MechOps)

1. Thêm 18 test ID dự kiến (`11-chuc-nang-platform.md` mục 6) vào `05-test-catalog.md`, đồng bộ
   `track.py` + `commit_msg.py` sang cả 5 repo (làm như nhóm DSH, PR #10 repo chính).
2. `./mo status --all`: gom `test-status.json` của các repo đội theo tag ghim.
3. Nâng submodule lên tag mới qua PR, chỉ merge khi E2E xanh.

## 7. Quyết định đang chờ founder

- Q1 định dạng bản đồ của design partner · Q3 hệ thống cài gói đầu tiên của design partner
  (`11-chuc-nang-platform.md` mục 8).
- Biên bản [H]: PRV-05, TEL-07, PRB-06.
