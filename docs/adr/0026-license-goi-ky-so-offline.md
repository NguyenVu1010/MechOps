# ADR-0026: License gói tính năng — file ký số kiểm offline, dùng thử, ân hạn an toàn
- Status: accepted
- Date: 2026-12-08
- Covers: [] (nhóm LIC-xx thêm vào catalog trước bài test đầu tiên — `docs/product/13-goi-tinh-nang.md` mục 7)
- Liên quan: ADR-0025 (gói tính năng), ADR-0002 (open-core), ADR-0021 (bộ crate server)

## Context

Founder (2026-12-08): lần đầu chỉ có gói mặc định; gói thêm tải về khi cần, **trả phí theo robot,
có dùng thử**. Khách chính là nhà máy chạy on-prem, nhiều nơi cách ly internet (`01-spec-v2.md`).
`01-spec-v2.md` ghi "không bán SaaS per-robot cho SME giai đoạn đầu": license năm theo bản cài vẫn
là chính; gói thêm theo robot là **phần cộng thêm**, không phải SaaS.

An toàn: gói điều hướng tắt đột ngột khi robot đang đi là nguy hiểm. Hết hạn license không được
gây ra điều đó.

## Options đã cân nhắc

1. **File license ký Ed25519, platform kiểm offline bằng khoá công khai nhúng trong bản build.** ← chọn
   Chạy được khi không có internet; không có máy chủ license nào phải sống để robot chạy.
2. **Gọi máy chủ license định kỳ (phone-home).** Không dùng được ở nhà máy cách ly; máy chủ MechOps
   sập là khách sập.
3. **Khoá bằng registry: chỉ cấp quyền tải image.** Không chặn được việc dùng tiếp sau hết hạn hay
   chép sang robot khác. Dùng làm lớp phụ (mục Decision), không làm lớp chính.

## Decision

### File license

- JSON có chữ ký Ed25519 (khoá bí mật chỉ ở công cụ cấp license nội bộ của MechOps, không nằm trong
  repo nào public). Nội dung: `instanceId`, `packageId`, `maxRobots`, `notBefore`, `notAfter`,
  `trial` (bool), `issuedAt`, `licenseId`.
- Người dùng tải file lên ở Cài đặt → License (hoặc platform tự lấy khi có internet). Platform kiểm
  chữ ký bằng khoá công khai nhúng trong bản build, kiểm `instanceId` khớp bản cài.
- Không log nội dung file hay chữ ký; audit ghi `licenseId`, gói, kết quả kiểm.
- Lớp phụ: registry của MechOps cấp token tải image `addon` theo license còn hạn.

### Cưỡng chế ở platform, không ở robot

- Platform từ chối deployment vượt `maxRobots` hay khi license hết hạn. Agent không biết license
  (không đổi `specs/` vì license).

### Dùng thử

- 30 ngày, mỗi gói một lần trên mỗi bản cài, tối đa 3 robot. File trial ký như license thường
  (`trial: true`); platform ghi bền "đã dùng thử gói X" để không cấp lại.

### Hết hạn — an toàn trước

1. Từ `notAfter`: gói **vẫn chạy**; không thêm robot, không nâng cấp, dashboard cảnh báo ở mọi trang.
2. Ân hạn 14 ngày. Hết ân hạn: platform dừng gói **chỉ trên robot đang đứng yên và không giữ task**
   (đọc từ robotics-backend/telemetry). Robot đang chạy được dừng khi về trạng thái đó.
3. Gói không bao giờ bị dừng giữa chừng một nhiệm vụ vì license.

### Đồng hồ

- Bản cài lùi giờ để kéo dài license: platform lưu mốc thời gian lớn nhất đã thấy; giờ hiện tại nhỏ
  hơn mốc đó quá 24 h thì coi như hết hạn và báo lỗi đồng hồ.

### Crate

Thêm vào danh sách ADR-0021, chỉ platform: `ed25519-dalek` (feature mặc định, chỉ kiểm chữ ký).

## Consequences

+ Chạy offline; không có điểm hỏng phía MechOps làm robot của khách dừng.
+ Hết hạn không làm robot dừng giữa nhiệm vụ.
− Khách có quyền root trên máy cài có thể vá bỏ kiểm license. Chấp nhận: license là hợp đồng
  thương mại, không phải DRM.
− Khoá bí mật ký license là tài sản quan trọng nhất của mảng này; lộ là phải xoay khoá và phát lại
  bản build. Quy trình giữ khoá ghi ở công cụ cấp license.
− `01-spec-v2.md` phải sửa câu "không bán per-robot" thành license năm + gói thêm theo robot.

## Bổ sung 2026-12-08 (ADR-0027)

"Công cụ cấp license nội bộ" là **MechOps Hub**. Khoá license tách khỏi khoá phát hành gói, nằm
trong KMS hoặc máy ký riêng. License trả phí có hạn 1 năm để thu hồi có hiệu lực khi đồng bộ.
