# ADR-0029: Package API — gói tính năng mở rộng robotics-backend mà không sửa code lõi
- Status: proposed
- Date: 2026-12-13
- Covers: [] (bộ EXT-01..35 ở mục "Bộ test biên đề xuất" — vào catalog khi founder duyệt)
- Liên quan: ADR-0020 (hợp đồng robotics-backend), ADR-0024 (sự kiện platform), ADR-0025 (gói
  tính năng), ADR-0028 (repo mechops-packages), RBE-0002 (mTLS Coord API)

## Context

Founder hỏi (2026-12-13): robotics-backend có đang gắn cứng với gói điều phối không. Founder muốn lõi
tổng quát, có interface để cài thêm gói tính năng, hoặc làm tính năng mới mà không sửa code
robotics-backend. Gói được thêm từ giao diện.

Hiện trạng:

- **Đã mở:** loại task tự mô tả (`--task-types-dir`, `GET /v1/tenants/{tenant}/task-types`). Dashboard
  dựng form từ JSON Schema, nên platform không phải sửa (ADR-0020).
- **Gắn cứng:**
  - `rbe-alloc` chỉ chạy được loại task có `route` (đi A → B). Loại khác bị bỏ qua.
  - Danh mục loại task chỉ đọc lúc khởi động.
  - Gói khác không có cổng nào để:
    - giữ tài nguyên (cửa, thang, vùng);
    - nhận task;
    - xin tuyến và lease cho robot.
- `13-goi-tinh-nang.md` đã dự tính `charge-scheduler` tạo task `charge`, `doors-elevators` giữ đoạn
  cửa làm tài nguyên đặt chỗ. Nhưng robotics-backend chưa có giao diện cho việc đó.

Ràng buộc:

- ADR-0020 không cho thêm giao thức mới. Kênh 10 Hz (lease) phải giữ PRF-01.
- ADR-0025: gói `fleet` chạy dưới agent edge, cert CN `pkg-<id>`, MQTT trong `services/<id>/#`. Bật
  gói là deployment từ Kho gói.

## Options đã cân nhắc

### Q1. Gói cắm vào lõi bằng gì

1. **Gói là tiến trình riêng (container), gọi Package API của lõi qua HTTP/mTLS. Nhận sự kiện qua
   kênh B.** ← chọn
2. **Plugin trong tiến trình (thư viện động Rust).** Loại:
   - Rust không có ABI ổn định.
   - Gói lỗi thì sập lõi và cả kênh lease.
   - Trái `forbid(unsafe_code)`.
3. **Plugin WASM (wasmtime).** Loại:
   - Thư viện runtime mới, cần ADR riêng.
   - Gói ROS/Python khó viết.
   - Gói vẫn chạy chung tiến trình với lõi.
4. **Biên dịch chung, bật tắt bằng cờ.** Loại: gói mới vẫn phải sửa và phát hành lại robotics-backend,
   đúng điều founder muốn tránh.

### Q2. Giao thức của Package API

1. **HTTP/JSON, thêm path vào `api/coord.yaml` (kênh A), mTLS như RBE-0002.** ← chọn. Không thêm
   giao thức.
2. **MQTT request/response trên `services/<id>/#`.** Loại:
   - Phải tự làm tương quan, timeout và mã lỗi.
   - Khó trả lỗi rõ (409, 422).
3. **gRPC.** Loại: spec v2 và ADR-0020 đã loại.

### Q3. Ai cấp quyền cho gói

1. **Platform phát danh sách gói đang bật của tenant qua kênh B (sự kiện `package.enabled` và
   `package.disabled`, outbox ADR-0024). Lõi chỉ nhận đăng ký của gói có trong danh sách.** ← chọn
   - Dev và test dùng file `--packages-file` thay cho sự kiện.
2. **Tin mọi cert `pkg-*`.** Loại: gói bị gỡ trên giao diện vẫn dùng được API đến khi cert hết hạn.
3. **Lõi gọi Hub kiểm license.** Loại:
   - Lõi phụ thuộc mạng ra ngoài.
   - Trùng việc của platform (ADR-0026).

### Q4. Phạm vi bản đầu

1. **Bản đầu gồm:**
   - đăng ký;
   - loại task do gói xử lý;
   - giữ robot và giao chặng;
   - giữ tài nguyên;
   - sự kiện.

   **Chính sách phân công (allocation policy) cắm ngoài để bản sau.** ← chọn
2. **Mở luôn hook chính sách phân công.** Hoãn: hook nằm trên đường nóng mỗi lần phân công. Cần số đo
   PRF trước khi quyết timeout và fallback.

### Q5. Giữ tài nguyên đang có robot dùng

1. **Lệnh giữ ở trạng thái `pending`.**
   - Không cấp đoạn đó cho robot mới.
   - Robot đang ở trên đó đi tiếp.
   - Được giữ khi đoạn trống.
   - Một bộ tài nguyên được giữ theo kiểu nguyên khối: hoặc giữ đủ cả bộ, hoặc chưa giữ gì. Nhờ vậy
     gói không tự gây vòng chờ. ← chọn
2. **Trả 409 ngay.** Loại: gói phải tự thử lại. Trong lúc đó robot mới vẫn được cấp, nên cửa có thể
   không bao giờ đóng được.

## Decision

### Lõi và gói

Robotics-backend chia hai tầng:

- **Lõi** (giữ như hiện tại, chỉ thêm Package API):
  - tenant;
  - khoá chỉ huy và epoch;
  - sổ robot, bản đồ;
  - sổ đặt chỗ, máy lease;
  - máy trạng thái task;
  - outbox sự kiện.
- **Bộ xử lý task:**
  - `builtin:transport` là `rbe-alloc` hiện có.
  - `package:<id>` là gói ngoài.

Đường nóng 10 Hz (progress → lease) không gọi gói. Gói chậm hay chết không làm chậm lease của robot
khác.

### Package API (thêm vào `api/coord.yaml`, tag `package`, bump coord minor)

Chỉ cert CN `pkg-<id>` gọi được, và chỉ cho `<id>` của chính nó. Gói phải có trong danh sách đang bật
của tenant.

| Path | Việc |
|---|---|
| `PUT /v1/tenants/{t}/packages/{id}/registration` | Khai loại task, tài nguyên, TTL. Nguyên khối, idempotent theo nội dung |
| `POST …/packages/{id}/heartbeat` | Gia hạn đăng ký (TTL mặc định 15 s) |
| `POST …/tasks/{taskId}/claim` | Nhận task của loại mình xử lý. Một task chỉ một chủ |
| `POST …/tasks/{taskId}/transition` | Chuyển trạng thái theo máy trạng thái của lõi, có `idempotencyKey` |
| `POST/DELETE …/robots/{deviceId}/hold` | Giữ robot cho task của gói. Bộ phân công builtin không dùng robot đang bị giữ |
| `POST …/tasks/{taskId}/legs` | Xin lõi đưa robot đang giữ tới một node. Lõi tính tuyến, cấp lease, chạy luật giao thông (LSE-*) |
| `POST/DELETE …/resources/holds` | Giữ một bộ tài nguyên đã khai (đoạn, zone), nguyên khối, có TTL |

Sự kiện cho gói đi trên kênh B hiện có (`services/coord/events/...`) và thêm:

- `task.claimable`;
- `leg.done` và `leg.failed`;
- `hold.granted` và `hold.expired`.

Gói chỉ đọc được topic tenant của mình.

### Luật

- **Tên loại task của gói:** `<pkgId>.<tên>`. Tên trùng builtin hay trùng gói khác → 409.
- **Phiên bản schema:** task đang chạy giữ phiên bản schema lúc tạo. Đăng ký lại bỏ một loại task →
  task `pending` chưa ai nhận → `failed: type_removed`.
- **Gói mất heartbeat quá TTL:**
  - Loại task của gói hiện `available: false`. Tạo task mới loại đó → 503 `handler_unavailable`.
  - Quá thêm thời gian ân hạn (mặc định 30 s): task của gói → `failed: handler_gone`.
  - Robot dừng giữ chỗ tại đoạn đang đứng (LSE-11). Tài nguyên gói giữ được nhả.
- **Gói bị gỡ trên giao diện:** như mất heartbeat nhưng không có ân hạn.
- **Ghi có fencing:** mọi ghi mang epoch của lãnh đạo. Đăng ký và claim nằm trong Postgres, nên lãnh
  đạo mới giữ nguyên.
- **Giới hạn:**
  - tối đa 32 loại task mỗi gói;
  - schema ≤ 64 KiB;
  - tốc độ gọi theo từng gói. Vượt → 429.

### Thêm gói từ giao diện

Kho gói → Bật → deployment (ADR-0025) → gói chạy trên edge → đăng ký → loại task hiện trong
`GET /task-types` → dashboard tự dựng form. Không redeploy robotics-backend. Không sửa platform.

## Consequences

+ Tính năng mới (sạc, cửa/thang, tuần tra, nhiều robot một task) viết ở `mechops-packages` (ADR-0028),
  không sửa robotics-backend.
+ Gói lỗi bị cô lập trong container. Lõi giữ an toàn robot (LSE-11, LSE-15) cho cả task của gói.
− Lõi có thêm 7 nhóm path và 4 nhóm sự kiện phải giữ tương thích.
− Platform phải phát `package.enabled` và `package.disabled` (việc của đội web, theo ADR-0024).
− Một chặng phải vòng qua gói (vài trăm ms), chỉ hợp với quyết định ở mức giây.

## Bộ test biên đề xuất (EXT-xx, founder duyệt trước khi vào catalog)

Tầng I ở repo robotics-backend trừ khi ghi khác. Chạy với gói giả `pkg-demo` trong test.

### A. Đăng ký và danh tính

| ID | Kịch bản | Kết quả mong đợi |
|---|---|---|
| EXT-01 | Gói đang bật đăng ký 1 loại task hợp lệ | Loại `<pkg>.<tên>` hiện trong `GET /task-types` ≤ 1 s, kèm `handler`, không khởi động lại |
| EXT-02 | Cert không phải `pkg-*` (platform, device) gọi Package API | 403, không ghi gì |
| EXT-03 | Cert `pkg-a` đăng ký cho id `b` | 403 |
| EXT-04 | Gói không có trong danh sách đang bật của tenant | 403 `package_not_enabled` |
| EXT-05 | Tên loại task không có tiền tố `<pkg>.`, hoặc trùng builtin hay gói khác | 400 hoặc 409. Loại đang có không đổi |
| EXT-06 | Một trong N loại task sai schema, hoặc schema > 64 KiB, hoặc > 32 loại | 400, không loại nào được đăng ký (nguyên khối) |
| EXT-07 | Gói khởi động lại, đăng ký lại y hệt | Idempotent: không sự kiện trùng, task đang chạy không đổi |
| EXT-08 | Đăng ký lại, đổi schema, trong lúc có task đang chạy | Task cũ giữ phiên bản schema cũ. Task mới kiểm theo schema mới |
| EXT-09 | Đăng ký lại, bỏ một loại task đang có task `pending` | Task `pending` → `failed: type_removed`. Task đã claim chạy tiếp |

### B. Sống, chết, gỡ

| ID | Kịch bản | Kết quả mong đợi |
|---|---|---|
| EXT-10 | Heartbeat ngừng quá TTL | Loại task `available: false`. Tạo task loại đó → 503 `handler_unavailable`. Task builtin không ảnh hưởng |
| EXT-11 | Gói chết khi robot đang chạy chặng của nó, quá ân hạn | Task `failed: handler_gone` đúng một sự kiện. Robot giữ đúng đoạn đang đứng (LSE-11). Tài nguyên gói giữ được nhả |
| EXT-12 | Gói sống lại trong ân hạn | Đăng ký lại, giữ claim, robot và tài nguyên. Không có `failed` |
| EXT-13 | Gói bị gỡ trên giao diện (`package.disabled`) | Như EXT-11 nhưng ngay lập tức. Gọi API sau đó → 403 |
| EXT-14 | Heartbeat đến đúng ranh giới TTL (TTL − 1 ms và TTL + 1 ms) | Trước ranh giới: còn sống. Sau ranh giới: hết hạn. Không nhấp nháy `available` |

### C. Nhận task và máy trạng thái

| ID | Kịch bản | Kết quả mong đợi |
|---|---|---|
| EXT-15 | Hai bản sao cùng gói claim một task cùng lúc | Đúng một bên thắng, bên kia 409 |
| EXT-16 | Gói claim task của loại không phải của mình | 403 |
| EXT-17 | Chuyển trạng thái sai (`done → running`, `pending → done`, chưa claim) | 409, trạng thái không đổi |
| EXT-18 | Platform huỷ task khi gói đang chạy | Gói nhận sự kiện. Lõi dừng robot giữ chỗ. Gói chuyển trạng thái sau đó → 409 `task_cancelled` |
| EXT-19 | Gửi lại transition cùng `idempotencyKey` | Một lần chuyển, một sự kiện |
| EXT-20 | Đổi lãnh đạo giữa lúc claim. Request mang epoch cũ | Lãnh đạo mới giữ claim. Request epoch cũ bị từ chối (fencing) |

### D. Robot và chặng

| ID | Kịch bản | Kết quả mong đợi |
|---|---|---|
| EXT-21 | Gói giữ robot đang làm task builtin | 409. Ngược lại, bộ phân công builtin không bao giờ giao robot đang bị gói giữ |
| EXT-22 | Gói xin chặng cho robot mình không giữ | 403 |
| EXT-23 | Chặng tới node không có trong bản đồ, hoặc không có đường | 422, robot không bị cấp gì |
| EXT-24 | Chặng của gói đi qua giao lộ có robot builtin | Cùng luật lease và đặt chỗ (TRF, LSE-15). `leg.done` khi tới đích |
| EXT-25 | Robot rớt mạng giữa chặng của gói | `leg.failed: unreachable` gửi gói. Gói không quyết trong ân hạn → task `failed` (như ALC-03) |
| EXT-26 | Gói nhả robot khi robot đang giữa đoạn | Robot giữ đoạn đang đứng (LSE-11), không bị nhả đoạn dưới chân |

### E. Giữ tài nguyên

| ID | Kịch bản | Kết quả mong đợi |
|---|---|---|
| EXT-27 | Giữ đoạn đang trống | `hold.granted`. Không robot nào được lease đoạn đó tới khi nhả |
| EXT-28 | Giữ đoạn đang có robot lease | `pending`. Không cấp đoạn cho robot mới. Robot đang ở trên không bị dừng. Granted khi robot rời |
| EXT-29 | Giữ tài nguyên chưa khai trong đăng ký | 403 |
| EXT-30 | Hold hết TTL không gia hạn | Tự nhả, `hold.expired`. Robot chờ đoạn đó được cấp |
| EXT-31 | Hai gói giữ cùng tài nguyên | Chỉ một bên được. Bên kia `pending` theo thứ tự đến |
| EXT-32 | Bộ 2 đoạn, một đoạn bận | Không giữ đoạn nào tới khi cả hai trống (nguyên khối). Không có vòng chờ với robot |

### F. Cô lập và không hồi quy

| ID | Kịch bản | Kết quả mong đợi |
|---|---|---|
| EXT-33 | Gói treo hoặc gọi dồn API | 429 cho gói đó. p99 progress→lease của robot builtin vẫn < 200 ms (mức PRF-01) |
| EXT-34 | Gói tenant A đọc hoặc ghi task, tài nguyên, sự kiện của tenant B | 403 hoặc 404, không lộ dữ liệu |
| EXT-35 | E2E (repo chính, sim) | Bật gói mẫu từ Kho gói → form hiện trên dashboard → tạo task → robot sim chạy xong → gỡ gói → form mất. Digest image robotics-backend không đổi |
