# ADR-0027: MechOps Hub — service riêng phía MechOps quản lý gói, danh mục, license
- Status: accepted
- Date: 2026-12-08
- Covers: [] (nhóm HUB-xx thêm vào catalog trước bài test đầu tiên — `docs/product/14-mechops-hub.md` mục 7)
- Liên quan: ADR-0025 (gói tính năng), ADR-0026 (license ký số), ADR-0019 (tách repo), ADR-0002 (open-core)

## Context

Founder (2026-12-08): "admin" quản lý gói là **phía công ty MechOps**, không phải admin trong bản cài
của khách. MechOps cần một chỗ để phát hành gói, đặt giá, cấp license, theo dõi dùng thử và khách
hàng. ADR-0025 và ADR-0026 mới nhắc "registry của MechOps" và "công cụ cấp license nội bộ", chưa
định nghĩa.

Ràng buộc: khách chạy on-prem, nhiều nơi cách ly internet. Khoá bí mật ký license và ký gói là tài
sản quan trọng nhất của mảng này; không được nằm trong bất kỳ bản build nào giao cho khách.

## Options đã cân nhắc

1. **Service riêng `mechops-hub`, repo riêng, chỉ chạy ở MechOps.** ← chọn
   Khoá ký không bao giờ ở cùng mã giao cho khách. Hub hỏng không ảnh hưởng robot của khách.
2. **Platform có thêm "chế độ Hub".** Ít mã hơn nhờ dùng lại, nhưng mã ký và cấu hình khoá nằm trong
   bản build của khách; một cờ cấu hình sai là lộ. Loại.
3. **Dùng sẵn hệ thống license thương mại (Keygen, Cryptlex…).** Nhanh, nhưng phụ thuộc bên thứ ba
   cho đường tiền chính, khó chạy offline đúng cách ADR-0026 yêu cầu, và vẫn phải tự làm registry,
   danh mục, phát hành gói. Xét lại nếu Hub tự làm quá tải.

## Decision

### Hub

- Repo mới `mechops-hub` (riêng tư), đội web làm chủ, cùng stack server với platform (ADR-0021:
  Rust, axum, Postgres) để dùng lại người và công cụ. Chạy trên VPS/cloud của MechOps.
- Chức năng: registry gói (image + manifest đã ký), danh mục và giá, kênh phát hành `beta`/`stable`,
  thu hồi phiên bản, khách hàng và bản cài, cấp/gia hạn/thu hồi license, dùng thử, báo cáo.
- Vai trò nội bộ: `owner` (mọi thứ, khoá ký, thêm người) · `release` (duyệt, phát hành, chuyển
  kênh, thu hồi phiên bản) · `sales` (khách, license, dùng thử, giá) · `support` (chỉ xem bản cài,
  gói, lỗi). Đăng nhập bắt buộc 2FA. Mọi thao tác ghi vào audit; mọi thao tác ký ghi riêng.

### Khoá ký

- **Hai khoá Ed25519 tách nhau:** khoá **license** (ADR-0026) và khoá **phát hành** (ký manifest gói
  và danh mục). Lộ một khoá không làm hỏng khoá kia.
- Khoá bí mật nằm trong KMS hoặc máy ký riêng, không nằm trên đĩa của máy chạy Hub. Hub gửi yêu cầu
  ký, không đọc khoá.
- Xoay khoá cần hai `owner` xác nhận. Bản build platform nhúng khoá công khai hiện hành và khoá kế
  tiếp, để xoay khoá không bắt mọi khách nâng cấp cùng lúc.

### Bổ sung cho ADR-0025: gói và danh mục phải có chữ ký

- Manifest gói và danh mục gói do Hub ký bằng khoá phát hành. Platform của khách kiểm chữ ký trước
  khi hiện gói trong Kho hay cho cài. Sai chữ ký → từ chối, audit.
- Image vẫn theo digest; digest nằm trong manifest đã ký, nên ký manifest là đủ, không cần ký từng
  image.

### Đồng bộ với bản cài của khách

- **Online:** platform gọi Hub (HTTPS, xác thực bằng `instanceId` + khoá riêng của bản cài) để kéo
  danh mục, license, danh sách phiên bản bị thu hồi; gửi số robot đang dùng mỗi gói và phiên bản
  đang chạy. Không gửi telemetry robot hay dữ liệu vận hành.
- **Offline:** admin MechOps xuất **gói dữ liệu đã ký** (danh mục, license, image cần thiết) để
  mang vào. Số robot đang dùng báo về khi gia hạn license.
- Thu hồi license chỉ có hiệu lực khi bản cài đồng bộ được; vì vậy license trả phí có hạn 1 năm.
- Hub sập: bản cài của khách chạy tiếp bình thường; chỉ không kéo được gói mới.

### Phát hành gói

CI của gói → kiểm manifest, quét giấy phép mã nguồn, quét lỗ hổng image, chạy thử trên sim → `release`
duyệt → Hub ký → kênh `beta` → `release` chuyển lên `stable`. Thu hồi phiên bản: platform không cho
cài mới bản đó và cảnh báo nơi đã cài; **không tự gỡ** (an toàn robot đang chạy).

## Consequences

+ Khoá ký không bao giờ nằm trong bản giao cho khách.
+ Một chỗ cho phát hành, giá, license; khách online và offline đi cùng một luồng dữ liệu đã ký.
+ Hub sập không làm robot của khách dừng.
− Thêm một repo (thứ năm, ADR-0019) và một service phải vận hành 24/7 ở phía MechOps.
− Platform thêm client đồng bộ Hub và kiểm chữ ký danh mục (`api/hub.yaml`, hợp đồng mới có tag).
− Cần chọn KMS hoặc quy trình máy ký riêng trước khi phát hành gói trả phí đầu tiên.
