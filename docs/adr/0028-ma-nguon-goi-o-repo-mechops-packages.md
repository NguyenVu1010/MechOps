# ADR-0028: Mã nguồn gói tính năng nằm ở repo riêng `mechops-packages`
- Status: accepted
- Date: 2026-12-09
- Covers: [] (test của từng gói gắn ID khi plan gói đầu tiên bắt đầu; E2E `APP-08` vẫn ở repo chính)
- Liên quan: ADR-0019 (tách repo), ADR-0020 (hợp đồng robotics-backend), ADR-0025 (gói tính năng),
  ADR-0026 (license), ADR-0027 (Hub), ADR-0013 (probe C++), ADR-0018 (sim ROS 2)

## Context

ADR-0025 định nghĩa gói và manifest `mechops-package.yaml`. ADR-0027 cho Hub giữ **bản build** đã
ký. Chưa có quyết định nào về chỗ đặt **mã nguồn** của các gói MechOps tự làm (`slam-2d`,
`localization`, `navigation`, `ros-bridge`, `event-recorder`, `diagnostics`, rồi `docking`,
`map-merge`…).

Founder hỏi (2026-12-09): có nên để các gói trong repo robotics-backend, vì "đều là các service song
song" không?

Sự thật cần nhìn:

- Phần lớn gói là kiểu `robot`: node ROS 2 (C++/Python) chạy trên từng robot, không phải service
  Rust trên edge. Chỉ một số ít là `fleet`.
- Robotics-backend được ADR-0020 giữ hẹp: chỉ cấp quyền đi từng đoạn đường bằng lease; biết gói khác
  qua hợp đồng (`map import`, năng lực `provides`), không qua code.
- Repo đội được ghim theo tag trong repo chính, đổi tag phải qua E2E (ADR-0019). Gói có semver và
  nhịp phát hành riêng qua Hub.
- Gói `addon` là hàng bán, phải ở repo riêng tư; gói `default` bọc mã mở (Nav2, SLAM Toolbox) với
  giấy phép khác nhau, phải khai từng thành phần (ADR-0025).

## Options đã cân nhắc

1. **Trong repo `mechops-robotics-backend`.** Ít repo hơn. Loại: trộn service Rust điều phối với
   workspace ROS 2 (hai stack, hai CI, hai kiểu test); ranh giới hợp đồng ADR-0020 mòn dần khi code
   chung một chỗ; sửa `docking` thành đổi tag robotics-backend và chạy lại E2E điều phối.
2. **Mỗi gói một repo.** Ranh giới sạch nhất. Loại lúc này: hơn mười repo cho một đội part-time, mỗi
   repo một bộ `./mo`, hook, CI. Xét lại khi có đội khác hoặc bên thứ ba làm chủ một gói.
3. **Trong `mechops-agent`.** Gần probe và sim. Loại: repo public, gói `addon` là hàng bán; agent phải
   giữ "không biết gói" (ADR-0025).
4. **Một repo riêng tư `mechops-packages`, mỗi gói một thư mục, tag theo gói.** ← chọn

## Decision

### Repo

- Repo mới `mechops-packages`, **riêng tư**, đội **robotics** làm chủ (cùng người làm probe và sim,
  cùng kỹ năng ROS 2). Là repo đội thứ năm của ADR-0019; ADR riêng của đội đánh số `PKS-NNNN`.
- Gắn vào repo chính bằng submodule `repos/packages` **khi có tag đầu tiên**, như mọi repo đội.

### Bố cục

```
packages/<id>/
  mechops-package.yaml      manifest (ADR-0025), một nguồn sự thật cho gói
  components/<tên>/         Dockerfile + mã của từng thành phần (robot hoặc fleet)
  ros/                      workspace ROS 2 khi gói có node riêng
  config/                   cấu hình mặc định, JSON Schema cho form dashboard
  test/                     test của gói (chạy trên sim, ADR-0018)
common/                     image nền chung (ROS Jazzy, rmw_zenoh), script build
pinned/                     bản ghim specs/ của agent và api/ của platform (không sửa tay)
```

### Phát hành

- Tag theo gói: `<id>-vX.Y.Z` (ví dụ `slam-2d-v0.1.0`). Gói nào đổi thì chỉ gói đó build lại.
- CI build image đa kiến trúc (`amd64`, `arm64`), lấy digest, điền manifest, chạy kiểm giấy phép
  (ADR-0025), rồi đẩy **ứng viên** lên Hub. **Khoá ký không có trong repo hay CI này**: Hub ký khi
  người có vai `release` duyệt (ADR-0027).
- Tag do người gắn, như repo agent.

### Robotics-backend

- Mã vẫn ở `mechops-robotics-backend`; CI ở đó build image.
- Manifest của gói `fleet` `robotics-backend` nằm ở `mechops-packages/packages/robotics-backend/`,
  trỏ image theo digest. Mọi gói MechOps, kể cả robotics-backend, đọc được ở một chỗ.

### Ranh giới

- Gói nói chuyện với robotics-backend và platform **chỉ qua hợp đồng**: `map import` và kênh C
  (ADR-0020), Probe API và manifest OTA trong `specs/` (bản ghim), `package-manifest.schema.json` của
  platform (bản ghim khi có). Không import mã của repo khác.
- Gói không đọc DB của platform hay robotics-backend (ADR-0025).
- Gói của bên thứ ba: ngoài phạm vi, ADR riêng khi mở kho (Phase 1+).

## Consequences

+ Mỗi gói phát hành độc lập; sửa một gói không đụng tag robotics-backend hay E2E điều phối.
+ Một chỗ duy nhất cho mọi manifest MechOps phát hành; kiểm giấy phép chạy một lần cho cả kho.
+ Robotics-backend giữ được phạm vi hẹp của ADR-0020.
+ Hàng bán (`addon`) nằm trong repo riêng tư; repo agent vẫn public mà không lộ gì.
− Thêm một repo đội (repo thứ sáu tính cả repo chính, thứ bảy nếu tính `mechops-hub`).
− Gói robotics-backend có hai nửa ở hai repo (mã và manifest): đổi image phải mở PR ở
  `mechops-packages` để cập nhật digest.
− Một repo nhiều gói: CI phải biết gói nào đổi để không build lại tất cả.
