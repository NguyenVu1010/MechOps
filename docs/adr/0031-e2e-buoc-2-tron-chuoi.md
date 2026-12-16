# ADR-0031: E2E bước 2 — trọn chuỗi Kho gói → deployment → máy edge, cert gói do agent xin hộ, trình duyệt bằng fantoccini
- Status: accepted
- Date: 2026-12-16
- Covers: [EXT-44, APP-06, APP-12, APP-13, APP-14, EXT-47]
- Liên quan: ADR-0016 (enroll, CA), ADR-0020 (kênh A/B/C), ADR-0024 (outbox kênh B), ADR-0025 (gói tính năng,
  Kho gói), ADR-0029 (kernel + gói, Q5 danh sách gói), ADR-0030 (E2E repo chính, bước 1)

## Context

ADR-0030 làm xong bước 1 (EXT-46): kernel thật, robot giả, gói mẫu chạy như tiến trình do harness bật,
danh sách gói bật đọc từ file. Bước 2 (EXT-44) là cùng kịch bản nhưng người dùng làm trên dashboard.

Ngày 2026-12-16, những mảnh còn thiếu:
- Platform đã có Kho gói (APP-01, 02, 03, 05, 07 ✅, WEB-0007): nạp manifest có chữ ký, bật/gỡ/đổi chế độ.
  Nhưng "bật gói" mới **ghi ý định** (bản cài đặt `state: recorded`), chưa đẩy gì xuống robot: platform
  chưa có phần điều phối deployment (OTA-09 ⬜) vì lúc đó `specs/` chưa có lệnh deploy.
- `api/package-manifest.schema.json` và `api/events.yaml` (sự kiện `device`, outbox WEB-0005) đã có ở
  platform. Chưa có sự kiện gói.
- Agent đã có OTA, gói nhiều container, chế độ edge, `replaces` (APP-09..11 ✅); hợp đồng 0.5.0 có lệnh
  `ota.deploy` và manifest OTA nhưng chưa gắn tag `spec-v`.
- **Chưa có cách nào đưa cert `pkg-<id>` (O = tenant, EXT-45) vào container gói chạy trên máy edge.**
  Manifest OTA không có trường danh tính. ADR-0025 nói "mỗi thành phần `fleet` có danh tính riêng" mà
  không nói cấp thế nào.
- Dashboard (Next.js) chưa có công cụ test nào.

Founder chốt ngày 2026-12-16: làm trọn chuỗi, trình duyệt bằng fantoccini, cert gói do agent xin hộ.

## Options đã cân nhắc

### Q1. Kho gói làm tới đâu

1. **Lát mỏng.** Platform nạp manifest, bật/gỡ theo tenant, phát sự kiện; tiến trình gói do harness chạy.
   Loại: EXT-44 không chứng minh được đường cài gói thật, APP-06 vẫn bỏ trống.
2. **Trọn chuỗi.** ← chọn
   - Bật gói = tạo deployment xuống máy edge qua OTA builtin (agent `kind: edge`).
   - Platform cấp cert gói, kernel nghe sự kiện thay file.

### Q2. Container gói lấy cert `pkg-<id>` thế nào

1. **Agent xin hộ.** ← chọn
   - Container khai trong manifest OTA rằng nó cần danh tính gói.
   - Agent trên máy sinh khoá riêng cho gói đó, gửi CSR lên platform bằng cert agent của chính nó.
   - Platform chỉ ký khi agent đó là đích của một deployment **đang hiệu lực** của đúng gói đó, trong đúng
     tenant. Cert: CN `pkg-<id>`, một `O` = tenant, hạn ngắn.
   - Agent ghi cert, khoá, CA vào thư mục gắn **chỉ đọc** vào container, gia hạn trước hạn và khởi động
     lại không cần thiết (gói đọc lại file khi kết nối lại).
   - Khoá không rời máy; không bí mật nào đi qua MQTT; gói không phải tự viết luồng enroll.
2. **Token enroll một lần trong manifest.** Loại: token nằm trong tin `cmd` qua broker; mọi gói phải tự
   enroll và tự gia hạn.
3. **Platform sinh khoá rồi đẩy xuống.** Loại: khoá riêng đi qua mạng.

### Q3. Công cụ điều khiển trình duyệt

1. **fantoccini** (client WebDriver bằng Rust) với Chromium headless + chromedriver trong runner. ← chọn
   - Giữ một harness Rust (ADR-0030 Q4); bài EXT-44 dùng lại `Proc`, `World`, `watch` của EXT-46.
2. **Playwright (TypeScript).** Loại: thêm toolchain test Node vào `e2e/`, gọi chéo hai ngôn ngữ.
3. **chromiumoxide** (CDP). Loại: ít người dùng, API đổi nhiều giữa các bản.

### Q4. Gói chạy trong tiến trình kernel (`coord-traffic`, `coord-traffic-b`…)

1. **Manifest không có thành phần (`components: []`), bật = chỉ phát sự kiện.** ← chọn
   Mã nằm trong binary robotics-backend (ADR-0029 Q6), không có gì để cài.
2. **Mỗi gói điều phối là một image riêng.** Loại lúc này: kernel chưa có đường cấp epoch kênh C cho gói
   ngoài tiến trình (mục 11, "đợt image").

### Q5. Bật gói thứ hai cho interface `exclusive` (ví dụ `traffic@1`)

1. **Platform coi là thay thế:** một thao tác người dùng, hai sự kiện liên tiếp trong cùng luồng `seq`
   (`package.disabled` gói cũ rồi `package.enabled` gói mới), cùng giao dịch outbox. ← chọn
   Kernel đã bàn giao có fencing epoch (EXT-46 kiểm).
2. **Từ chối, bắt người dùng gỡ trước.** Loại: giữa hai thao tác tenant không có gói giao thông, robot đứng.

## Decision

### Hợp đồng (chỉ thêm)

| File | Repo | Thêm gì |
|---|---|---|
| `api/events.yaml` + schema | platform | Kênh `services/platform/events/package`: `package.enabled`/`package.disabled` mang `packageId`, `version`, `provides`; chung luồng `seq` với sự kiện `device` của tenant (WEB-0005) |
| `api/openapi.yaml` | platform | Ảnh trạng thái `GET /v1/services/me/packages` (gói đang bật của tenant + `seq`); `POST /v1/package-certs` (agent xin cert gói) |
| `api/package-manifest.schema.json` | platform | Không đổi nếu đủ; thiếu gì cho gói trong tiến trình kernel (Q4) thì chỉ thêm |
| `specs/schemas/ota-manifest.schema.json` | agent | `Container.packageIdentity: boolean` (mặc định `false`); gắn tag `spec-v` gồm cả 0.5.0 |

### Test ID mới

| ID | Repo | Nội dung |
|---|---|---|
| APP-12 | agent | Container có `packageIdentity` → agent sinh khoá, xin cert, gắn chỉ đọc; khoá không ra MQTT, log; gia hạn trước hạn |
| APP-13 | platform | Xin cert gói: agent không phải đích của deployment đang hiệu lực của gói đó trong tenant → 403; đúng → CN `pkg-<id>`, `O` = tenant |
| APP-14 | platform | Bật gói thứ hai cùng interface `exclusive` → thay thế: `disabled` cũ rồi `enabled` mới, `seq` liên tiếp, không lúc nào hai gói chủ |
| EXT-47 | robotics-backend | Kernel nhận `package.enabled`/`disabled` từ kênh B → danh sách gói đổi không khởi động lại; tin `seq` cũ không áp; file chỉ còn cho dev |

### Thứ tự đợt

1. **5a hợp đồng:** các file trên, tag `spec-v…` (agent) và `api-v…` (platform).
2. **5b platform deployment:** bản cài đặt `recorded` thành deployment: gửi `ota.deploy`, theo `ota/state`,
   wave dừng-khi-fail (OTA-09). Platform ghim `spec-v` mới.
3. **5c platform gói:** APP-13, APP-14; sự kiện gói qua outbox WEB-0005; ảnh trạng thái gói.
4. **5d agent:** APP-12.
5. **5e robotics-backend:** EXT-47.
6. **5f dashboard:** trang Kho gói, form tạo task dựng từ `paramsSchema`.
7. **5g E2E:** APP-06 rồi EXT-44 ở `e2e/`: thêm platform, EMQX dùng chung, registry nội bộ, agent edge
   (socket docker của runner), agent robot + probe sim, fantoccini.

## Consequences

+ EXT-44 kiểm đúng đường người dùng đi: bấm trên dashboard tới container chạy trên máy edge.
+ Gói không giữ bí mật dài hạn nào ngoài khoá sinh tại máy; thu hồi = deployment hết hiệu lực, cert hạn
  ngắn tự chết.
+ Một harness Rust cho cả hai bước.
− Platform phải làm phần điều phối deployment trước Kho gói: đợt dài nhất.
− Agent có thêm vai trò ký hộ; agent bị chiếm trên máy edge xin được cert cho đúng các gói đang cài trên
  máy đó (không hơn).
− E2E bước 2 cần socket docker của máy chạy và registry nội bộ: chạy lâu hơn, nặng hơn bước 1.
− Thêm crate `fantoccini` (chỉ trong `e2e/`, dev-dependency).
