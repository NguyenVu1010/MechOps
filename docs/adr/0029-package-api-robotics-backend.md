# ADR-0029: Robotics-backend bản 2 — kernel chỉ là interface, mọi chức năng (kể cả điều phối, điều hướng) là gói
- Status: accepted
- Date: 2026-12-13
- Covers: [EXT-01, EXT-02, EXT-03, EXT-04, EXT-05, EXT-06, EXT-07, EXT-08, EXT-09, EXT-10, EXT-11, EXT-12, EXT-13, EXT-14, EXT-15, EXT-16, EXT-17, EXT-18, EXT-19, EXT-20, EXT-21, EXT-22, EXT-23, EXT-24, EXT-25, EXT-26, EXT-27, EXT-28, EXT-29, EXT-30, EXT-31, EXT-32, EXT-33, EXT-34, EXT-35, EXT-36, EXT-37, EXT-38, EXT-39, EXT-40, EXT-41, EXT-42, EXT-43, EXT-44, EXT-45]
- Liên quan: ADR-0020 (hợp đồng robotics-backend), ADR-0024 (sự kiện platform), ADR-0025 (gói
  tính năng), ADR-0028 (repo mechops-packages), RBE-0002 (mTLS Coord API)

## Context

Founder hỏi (2026-12-13) robotics-backend có gắn cứng với gói điều phối không, rồi chốt hướng:

> "tôi muốn robotics backend như 1 interface sẵn sàng cắm gói bất kì bao gồm cả điều hướng, gắn tag
> cách cũ cho bản 1, thực hiện kiến trúc này ở bản 2"

### Bản 1

Bản 1 là tag `v1.0.0` (commit `5c1dd85`) trong `mechops-robotics-backend`. Nhánh `release/v1` dùng để
vá lỗi.

**Đã mở cho gói ngoài:**
- loại task tự mô tả (`--task-types-dir`);
- Coord API;
- sự kiện kênh B.

**Gắn cứng, biên dịch chung trong `rbe-service`:**
- lease, giao thông, phân công, tính tuyến, kế hoạch.
- `rbe-alloc` chỉ chạy được task có `route`.
- Gói khác không có cổng nào để giữ tài nguyên, nhận task, hay thay thuật toán.

### Ràng buộc giữ nguyên

- Kênh C (`specs/`, robot ↔ điều phối) không đổi. Robot và agent không biết bản 1 hay bản 2.
- Coord API cho platform (kênh A) giữ tương thích. Chỉ thêm path, không đổi nghĩa.
- PRF-01: 200 robot × 10 Hz, p99 progress→lease < 200 ms.
- ADR-0020 không cho thêm giao thức mới.
- ADR-0025: gói `fleet` chạy dưới agent edge, cert CN `pkg-<id>`, MQTT trong `services/<id>/#`. Bật gói
  là deployment từ Kho gói.

## Options đã cân nhắc

### Q1. Lõi giữ gì

1. **Kernel chỉ giữ cơ chế, không giữ chính sách.** ← chọn
   - Kernel giữ:
     - tenant;
     - danh tính và quyền gói;
     - sổ gói;
     - sổ robot, kho bản đồ;
     - kho task và máy trạng thái chung;
     - sổ tài nguyên chung;
     - outbox sự kiện;
     - Coord API cho platform.
   - Giao thông, phân công, tính tuyến, gỡ kẹt, xử lý từng loại task đều là gói.
2. **Kernel giữ điều phối, chỉ mở API cho gói phụ** (bản nháp đầu của ADR này). Loại: founder muốn cắm
   được cả điều phối.
3. **Plugin trong tiến trình (dylib, WASM).** Loại:
   - dylib: Rust không có ABI ổn định, và gói lỗi thì sập kernel.
   - WASM: thư viện runtime mới, và gói ROS/Python khó viết.

### Q2. Gói nói chuyện với kernel bằng gì

1. **HTTP/JSON có mTLS theo hai chiều, cộng sự kiện MQTT ở kênh B.** ← chọn
   - Gói gọi kernel.
   - Kernel gọi endpoint gói đã khai, cho các interface kernel phải hỏi gói (ví dụ "giữ đoạn này").
   - Không thêm giao thức.
2. **Chỉ MQTT request/response.** Loại: phải tự làm tương quan, timeout và mã lỗi.
3. **gRPC.** Loại: ADR-0020 đã loại.

### Q3. Đường nóng 10 Hz khi giao thông là gói

1. **Gói `traffic` sở hữu kênh C trực tiếp.**
   - ACL `devices/+/coord/#` cấp cho cert gói, như bản 1 cấp cho robotics-backend.
   - Gói giữ trạng thái trong bộ nhớ và trong schema Postgres riêng của nó.
   - Kernel không nằm trên đường nóng. ← chọn
2. **Kernel nhận progress rồi hỏi gói qua HTTP.** Loại: thêm một chặng mỗi 100 ms cho từng robot,
   nên PRF-01 có rủi ro.
3. **Sổ đặt chỗ ở kernel, gói gọi HTTP mỗi lần cấp.** Loại: cùng lý do với phương án 2.

### Q4. Chức năng chỉ được có một bên lo

1. **Interface có kiểu `exclusive` hoặc `shared`.**
   - `traffic` và `allocation` là `exclusive`: mỗi tenant đúng một gói đang chủ, có epoch fencing.
   - Đổi gói là bàn giao có fencing.
   - `task-handler:<type>` là `exclusive` theo từng loại task.
   - `resource:<kind>`, `routing` và `maps-source` là `shared`. ← chọn
2. **Cho chạy song song nhiều gói giao thông.** Loại: hai bên cùng cấp lease là đâm robot.

### Q5. Ai cấp quyền cho gói

1. **Platform báo danh sách gói đang bật của tenant qua kênh B (`package.enabled`, `package.disabled`,
   outbox ADR-0024).**
   - Kernel chỉ nhận đăng ký của gói trong danh sách, và chỉ cho interface gói đã khai trong
     `provides`.
   - Dev và test dùng file `--packages-file`. ← chọn
2. **Tin mọi cert `pkg-*`.** Loại: gói đã gỡ trên giao diện vẫn dùng được.
3. **Kernel gọi Hub kiểm license.** Loại: kernel phụ thuộc mạng ra ngoài.

### Q6. Mã nguồn các gói điều phối mặc định để đâu

1. **Ở repo `mechops-robotics-backend`, mỗi gói là một binary và một image riêng.** ← chọn
   - Giữ lịch sử, bộ test nhóm P và harness tích hợp. Cùng một đội làm.
   - ADR-0028 vẫn đúng cho gói robot và gói addon.
2. **Chuyển sang `mechops-packages`.** Loại: mất harness test chung, và vá chéo hai repo cho mọi lỗi
   giao thông.

### Q7. Giữ tài nguyên khi đoạn đang có robot

1. **Lệnh giữ ở trạng thái `pending`.**
   - Robot mới không được cấp đoạn đó.
   - Robot đang ở trên đi tiếp.
   - Một bộ tài nguyên được giữ nguyên khối: hoặc giữ đủ cả bộ, hoặc chưa giữ gì. ← chọn
2. **Trả 409 ngay.** Loại: robot mới vẫn được cấp, nên cửa có thể không bao giờ đóng được.

## Decision

### Kernel (robotics-backend bản 2)

| Phần | Kernel làm | Kernel KHÔNG làm |
|---|---|---|
| Gói | sổ gói, `provides`/`requires`, heartbeat, chủ `exclusive` và epoch | chạy hay cài gói (agent làm, ADR-0025) |
| Task | lưu, kiểm schema, máy trạng thái chung, chuyển task tới gói `task-handler:<type>` | chọn robot, đi đường |
| Tài nguyên | sổ chung theo tên (`segment:<map>/<id>`, `zone:…`, `door:…`), giữ nguyên khối, TTL, fencing. Tài nguyên `segment:*` uỷ quyền cho chủ `traffic` | quyết robot nào được đi |
| Robot, bản đồ | sổ robot (từ sự kiện platform), kho phiên bản bản đồ và đồ thị | tính tuyến |
| Sự kiện | outbox kênh B, sự kiện chung theo interface | — |
| Platform | Coord API hiện có, thêm path `packages` | — |

Kernel **không phụ thuộc** crate điều phối (`rbe-lease`, `rbe-alloc`, `rbe-traffic`). CI kiểm bằng
`cargo tree`.

### Interface (mỗi interface là một hợp đồng có semver: `api/interfaces/<tên>.yaml`)

| Interface | Kiểu | Gói mặc định (bản 2) | Việc |
|---|---|---|---|
| `traffic@1` | exclusive / tenant | `coord-traffic` (lease, LSE-*, TRF-*) | Sở hữu kênh C. Chủ của `segment:*`. Phát `robot-plan` |
| `allocation@1` | exclusive / tenant | `coord-alloc` (ALC-*) | Chọn robot cho task cần robot |
| `routing@1` | shared | `coord-routing` | Tính tuyến trên đồ thị, có danh sách né |
| `task-handler:<type>@1` | exclusive / loại | `coord-transport` cho `transport` | Chạy một loại task: claim, chặng, chuyển trạng thái |
| `resource:<kind>@1` | shared | (chưa có, ví dụ `doors-elevators`) | Khai và giữ tài nguyên |
| `maps-source@1` | shared | (`slam-2d`, map import) | Đẩy phiên bản bản đồ vào kernel |

- **Điều hướng trên robot** (Nav2) vẫn là gói `robot` (ADR-0025).
- **Điều hướng phía fleet** dùng `routing` và `traffic`. Gói thay thế cắm vào đúng các slot này, không
  sửa kernel.
- **Muốn gói điều khiển chuyển động trực tiếp:** vẫn phải có ADR mới (giới hạn của ADR-0020).

Gói khai trong `mechops-package.yaml`, ví dụ:

```yaml
provides: [traffic@1]
requires: [routing@1]
endpoint: https://...:port
```

Kernel kiểm phiên bản interface tương thích theo semver major.

### Luật vận hành

- **Đăng ký và sống:**
  - Đăng ký nguyên khối, idempotent theo nội dung.
  - Heartbeat với TTL mặc định 15 s. Thời gian ân hạn mặc định 30 s.
- **Chủ `exclusive` chết hoặc bị gỡ:**
  - `traffic`:
    - Robot không được gia hạn lease, nên dừng ở cuối đoạn đã cấp. Đây là an toàn sẵn có của kênh C.
    - Kernel báo interface `unavailable`.
    - Chủ mới (hoặc chủ cũ sống lại) nhận lại với epoch mới, đọc lại trạng thái đã lưu, rồi cấp tiếp.
  - `allocation` và `task-handler`: task mới ở `pending` kèm lý do `capability_unavailable`. Task của
    handler chết quá ân hạn → `failed: handler_gone`.
- **Bàn giao chủ `exclusive`** (đổi gói giao thông từ giao diện):
  - Chủ cũ dừng cấp và trả quyền.
  - Kernel tăng epoch. Chủ mới bắt đầu.
  - Không lúc nào có hai chủ cùng cấp lease (fencing epoch trên kênh C, như LDR hiện có).
- **Thiếu interface bắt buộc:** tạo task cần interface chưa ai cung cấp → 503 `capability_missing`.
- **Giới hạn:**
  - 32 loại task mỗi gói;
  - schema ≤ 64 KiB;
  - tốc độ gọi theo từng gói. Vượt → 429.

### Thêm gói từ giao diện

Kho gói → Bật → deployment (ADR-0025) → gói chạy trên edge → đăng ký với kernel → interface và loại
task của gói hiện trong `GET /task-types` và `GET /packages` → dashboard tự dựng form.

- Không redeploy kernel.
- Không sửa platform.
- Đổi gói giao thông cũng làm như vậy.

### Lộ trình

1. **Bản 1:**
   - Tag `v1.0.0`, nhánh `release/v1` để vá.
   - Repo chính giữ ghim bản 1 tới khi E2E bản 2 xanh.
2. **Bản 2 trên `develop`, theo thứ tự:**
   1. kernel và sổ gói;
   2. tách `coord-traffic`, `coord-alloc`, `coord-routing`, `coord-transport` thành gói. Toàn bộ nhóm P
      (LSE, TRF, ALC, PLN, FLT, PRF) phải xanh nguyên vẹn trên kernel cộng gói mặc định;
   3. interface `resource` và `task-handler` cho gói ngoài;
   4. E2E.
3. **Tag:**
   - `coord` bump minor (chỉ thêm path).
   - Interface có tag riêng: `iface-<tên>-vX.Y.Z`.

## Consequences

+ Thay hay thêm bất kì chức năng nào (giao thông, phân công, tính tuyến, sạc, cửa/thang, tuần tra,
  nhiều robot một task) mà không sửa kernel.
+ Đường nóng 10 Hz nằm trong một gói duy nhất, không thêm chặng. PRF-01 giữ được.
+ Gói lỗi bị cô lập trong container. Giao thông chết thì robot dừng an toàn nhờ lease hết hạn.
− Nhiều tiến trình hơn trên edge (5 gói mặc định thay 1 service). Nhiều hợp đồng interface phải giữ
  semver.
− Platform phải phát `package.enabled` và `package.disabled` (đội web).
− Tách code bản 1 thành gói là việc lớn. Bản 1 vẫn phải vá song song trên `release/v1`.

## Bộ test biên đề xuất (EXT-xx, founder duyệt trước khi vào catalog)

Tầng I ở repo robotics-backend trừ khi ghi khác. Dùng gói giả trong test.

### A. Đăng ký và danh tính

| ID | Kịch bản | Kết quả mong đợi |
|---|---|---|
| EXT-01 | Gói đang bật đăng ký `provides` hợp lệ và 1 loại task | Interface và loại task hiện trong `GET /packages`, `GET /task-types` ≤ 1 s. Kernel không khởi động lại |
| EXT-02 | Cert không phải `pkg-*` (platform, device) gọi API gói | 403, không ghi gì |
| EXT-03 | Cert `pkg-a` đăng ký cho id `b` | 403 |
| EXT-04 | Gói không có trong danh sách đang bật của tenant | 403 `package_not_enabled` |
| EXT-05 | Đăng ký interface không khai trong `provides` của manifest đã bật | 403 |
| EXT-06 | Interface sai major (`traffic@2` khi kernel hỗ trợ `@1`) | 409 `interface_incompatible`, không đăng ký phần nào |
| EXT-07 | Tên loại task không có tiền tố `<pkg>.`, hoặc trùng loại đã có | 400 hoặc 409. Loại đang có không đổi |
| EXT-08 | Một trong N loại task sai schema, hoặc schema > 64 KiB, hoặc > 32 loại | 400, không loại nào được đăng ký (nguyên khối) |
| EXT-09 | Gói khởi động lại, đăng ký lại y hệt | Idempotent: không sự kiện trùng, task đang chạy không đổi |
| EXT-10 | Đăng ký lại, đổi schema, trong lúc có task đang chạy | Task cũ giữ phiên bản schema cũ. Task mới kiểm theo schema mới |
| EXT-11 | Đăng ký lại, bỏ một loại task đang có task `pending` | Task `pending` → `failed: type_removed`. Task đã claim chạy tiếp |

### B. Slot exclusive và bàn giao

| ID | Kịch bản | Kết quả mong đợi |
|---|---|---|
| EXT-12 | Gói thứ hai đăng ký `traffic@1` khi đã có chủ sống | 409 `slot_taken`. Chủ cũ không đổi |
| EXT-13 | Đổi gói giao thông (gỡ A, bật B) khi robot đang chạy | Không lúc nào hai chủ cùng cấp (epoch). Robot dừng an toàn ở cuối đoạn đã cấp rồi đi tiếp dưới B. Không lease nào bị cấp trùng |
| EXT-14 | Chủ `traffic` cũ (epoch cũ) còn sống, gửi lease sau bàn giao | Agent bỏ qua lease epoch cũ (theo LSE và COE hiện có). Kernel từ chối ghi |
| EXT-15 | Chủ `traffic` chết giữa lúc 10 robot đang chạy | Lease hết hạn, robot dừng ở cuối đoạn đã cấp. Interface `unavailable`. Không robot nào đi vào đoạn chưa cấp |
| EXT-16 | Chủ `traffic` sống lại hoặc chủ mới lên | Đọc lại trạng thái đã lưu. Đoạn robot đang đứng vẫn bị giữ (LSE-11). Cấp tiếp, không đâm (hai robot không cùng đoạn) |
| EXT-17 | Không có gói `allocation`, tạo task `transport` | Task `pending` kèm `capability_missing: allocation`. Gói lên → task được giao |
| EXT-18 | Tenant không có gói `traffic` nào | Tạo task cần robot đi → 503 `capability_missing`. Kernel vẫn phục vụ bản đồ, robot, task-types |

### C. Sống, chết, gỡ (gói thường)

| ID | Kịch bản | Kết quả mong đợi |
|---|---|---|
| EXT-19 | Heartbeat ngừng quá TTL | Interface và loại task `available: false`. Tạo task loại đó → 503 `handler_unavailable`. Gói khác không ảnh hưởng |
| EXT-20 | Handler chết khi robot đang chạy chặng của nó, quá ân hạn | Task `failed: handler_gone` đúng một sự kiện. Robot giữ đúng đoạn đang đứng (LSE-11). Tài nguyên gói giữ được nhả |
| EXT-21 | Gói sống lại trong ân hạn | Giữ claim, robot và tài nguyên. Không có `failed` |
| EXT-22 | Gói bị gỡ trên giao diện (`package.disabled`) | Như EXT-20 nhưng ngay lập tức. Gọi API sau đó → 403 |
| EXT-23 | Heartbeat đúng ranh giới TTL (TTL − 1 ms và TTL + 1 ms) | Trước ranh giới: sống. Sau ranh giới: hết hạn. Không nhấp nháy `available` |

### D. Task và máy trạng thái

| ID | Kịch bản | Kết quả mong đợi |
|---|---|---|
| EXT-24 | Hai bản sao cùng handler claim một task cùng lúc | Đúng một bên thắng, bên kia 409 |
| EXT-25 | Gói claim task của loại không phải của mình | 403 |
| EXT-26 | Chuyển trạng thái sai (`done → running`, `pending → done`, chưa claim) | 409, trạng thái không đổi |
| EXT-27 | Platform huỷ task khi handler đang chạy | Handler nhận sự kiện. Robot dừng giữ chỗ. Transition sau đó → 409 `task_cancelled` |
| EXT-28 | Gửi lại transition cùng `idempotencyKey` | Một lần chuyển, một sự kiện |
| EXT-29 | Đổi lãnh đạo kernel giữa lúc claim. Request mang epoch cũ | Lãnh đạo mới giữ claim. Request epoch cũ bị từ chối |

### E. Robot, chặng, tính tuyến

| ID | Kịch bản | Kết quả mong đợi |
|---|---|---|
| EXT-30 | Handler giữ robot đang làm task của handler khác | 409. Gói `allocation` không bao giờ giao robot đang bị giữ |
| EXT-31 | Handler xin chặng cho robot mình không giữ | 403 |
| EXT-32 | Chặng tới node không có trong bản đồ, hoặc không có đường | 422, robot không bị cấp gì |
| EXT-33 | Robot rớt mạng giữa chặng của handler | `leg.failed: unreachable` gửi handler. Không quyết trong ân hạn → task `failed` |
| EXT-34 | Thay `coord-routing` bằng gói tính tuyến giả (tuyến khác, cùng đồ thị) | `traffic` dùng tuyến của gói mới, không sửa kernel. Kernel binary giữ nguyên digest |
| EXT-35 | Thay `coord-alloc` bằng gói phân công giả (chọn robot xa nhất) | Task được giao đúng robot gói giả chọn. Kernel giữ nguyên digest |

### F. Tài nguyên

| ID | Kịch bản | Kết quả mong đợi |
|---|---|---|
| EXT-36 | Giữ `segment:*` đang trống | Kernel uỷ quyền cho chủ `traffic`, `hold.granted`. Không robot nào được lease đoạn đó tới khi nhả |
| EXT-37 | Giữ đoạn đang có robot lease | `pending`. Không cấp đoạn cho robot mới. Robot đang ở trên đi tiếp. Granted khi robot rời |
| EXT-38 | Giữ tài nguyên chưa khai | 403 |
| EXT-39 | Hold hết TTL không gia hạn | Tự nhả, `hold.expired`. Robot chờ được cấp |
| EXT-40 | Bộ 2 đoạn, một đoạn bận, và hai gói giữ chồng nhau | Không giữ đoạn nào tới khi cả bộ trống. Bên đến sau `pending` theo thứ tự. Không vòng chờ với robot |
| EXT-41 | Giữ `segment:*` khi không có chủ `traffic` | 503 `capability_missing`, không giữ một nửa |

### G. Kiến trúc, cô lập, hồi quy

| ID | Kịch bản | Kết quả mong đợi |
|---|---|---|
| EXT-42 | Kiểm cây phụ thuộc của kernel | Kernel không phụ thuộc `rbe-lease`, `rbe-alloc`, crate traffic hay routing (`cargo tree` trong CI) |
| EXT-43 | Toàn bộ nhóm P (LSE, TRF, ALC, PLN, FLT, PRF-01) chạy trên kernel + 4 gói mặc định | Xanh nguyên vẹn, không sửa test. PRF-01 p99 < 200 ms. Gói treo hoặc gọi dồn API → 429 riêng gói đó, không ảnh hưởng PRF |
| EXT-44 | E2E (repo chính, sim) | Bật gói mẫu từ Kho gói → form hiện → tạo task → robot sim chạy xong. Đổi gói giao thông từ giao diện khi robot chạy → không đâm, chạy tiếp. Gỡ gói → form mất. Kernel không redeploy |
| EXT-45 | Gói tenant A đọc hoặc ghi task, tài nguyên, sự kiện, slot của tenant B | 403 hoặc 404, không lộ dữ liệu. Chủ `traffic` của A không nhận progress của robot tenant B |
