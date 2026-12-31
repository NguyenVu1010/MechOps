# ADR-0035: E2E của gói chạy bằng image ROS: compose và test Python, cạnh harness Rust
- Status: accepted
- Date: 2026-12-18
- Covers: [SLM-30]
- Liên quan: ADR-0030 (E2E repo chính; ADR này bổ sung Q4, Q5 cho gói có image), ADR-0032 (pipeline bản
  đồ), ADR-0033 (định danh tiếng Anh)

## Context

ADR-0030 chọn một harness Rust cho E2E: tiến trình thật của repo đội, chạy trong runner. Harness chỉ điều
phối tiến trình; "image cho mọi thành phần, dựng bằng compose" để lại cho bước 2.

Gói `slam-mapping` (ADR-0032) chỉ chạy được dưới dạng image:
- graph_slam cần ROS 2 Jazzy;
- bộ xuất cần Open3D;
- bridge là zenoh-bridge-ros2dds.

Không thành phần nào chạy được như tiến trình trong runner Rust. Runner cũng không có docker. SLM-30
(đường dữ liệu bản đồ không giao diện, plan `slam-e2e-headless`) cần chính các image đó cùng
`rbe-service` thật.

## Options đã cân nhắc

1. **Compose (profile riêng trong `e2e/compose.yml`) và test Python chạy bằng `pyunit.py` của
   mechops-packages.** ← chọn
   - Test chạy trong image `slam` (có ROS 2 CLI, `rclpy`), chung network namespace với thành phần edge.
   - Output đúng dạng `test <tên> ... ok`, nên `track.py --cargo` đọc chung với test Rust.
   - Kernel là binary đã build trong volume cargo của runner, chạy như một service.
   - Không thư viện mới: chỉ stdlib Python và `rclpy` có sẵn trong image.
2. **Gắn socket docker vào runner, harness Rust điều khiển container.** Loại vì:
   - test có quyền root trên host;
   - harness Rust phải tự gọi API docker.
3. **Dựng lại thành phần gói thành tiến trình trong runner.** Loại: không còn là image thật, mất đúng thứ
   SLM-30 muốn kiểm.

## Decision

- Bài E2E có thành phần gói dạng image dùng compose profile riêng và test Python `pyunit`. Test được
  đặt tên theo ID, như `slm30_…`.
- Bài không có image (EXT-46, rồi EXT-44 theo ADR-0031) giữ harness Rust.
- `tools/e2e.sh` chạy các suite theo `E2E_SUITES` (mặc định `rust map`), nối output vào cùng
  `e2e/out/last.txt`. Sau mỗi suite image, nó dọn service và volume của suite đó.
- Suite `map` cần image `graph_slam` (`GRAPH_SLAM_IMAGE`) và bag ghi sẵn (`E2E_GRAPH_SLAM_BAG`). Máy
  không có hai thứ này phải đặt `E2E_SUITES=rust` để bỏ suite đó, và người chạy thấy rõ mình đã bỏ.

## Consequences

+ Kiểm đúng image sẽ phát hành. SLM-30 đã bắt được một bug thật: SLM-31, quyền ghi volume chung.
+ Không thêm thư viện hay ngôn ngữ mới vào repo chính. Python vốn đã là ngôn ngữ test của gói.
− Hai kiểu harness trong `e2e/`. Người viết bài mới phải chọn theo việc thành phần có image hay không.
− Suite `map` nặng: khoảng 6 GB RAM, vài phút mỗi lượt, cần graph_slam và bag. CI phải cung cấp đủ cả hai.
