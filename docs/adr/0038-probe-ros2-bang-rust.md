# ADR-0038: probe ros2 viết bằng Rust với `ros2-client` (thay ADR-0013)
- Status: accepted
- Date: 2026-12-22
- Covers: [EXP-06, AMP-04]
- Supersedes: ADR-0013

## Context

ADR-0013 chọn C++ rclcpp cho `probe/ros2` vì lúc đó team có người viết C++ và chưa có ai viết Rust. Probe chưa từng được viết: `probe/ros2/` chỉ có `.gitkeep`.

Từ đó tới nay có ba thay đổi:
- Agent và `mir-probe` đều đã viết bằng Rust. Kiểu của Probe API sinh bằng `typify` từ `specs/schemas/` và nằm trong crate `mechops-protocol`. Probe C++ phải tự viết lại toàn bộ kiểu đó và cần thêm một thư viện JSON C++.
- ADR-0037 giao cho probe ros2 việc cụ thể: gửi vị trí, bật/tắt `explore_lite`, kiểm `digest` bản đồ trên `/mechops/active_map`, đổi từ SLAM sang AMCL. Toàn là tin tần số thấp. Lý do hiệu năng của ADR-0013 (đo hz hàng chục topic, pointcloud) không áp vào việc này.
- Founder chọn Rust khi được hỏi (2026-12-22), thay vì thêm thư viện JSON C++.

## Options đã cân nhắc

| Phương án | Hỏng thế nào | Chi phí vận hành | Khoá vào | Đánh giá |
|---|---|---|---|---|
| A. Giữ C++ rclcpp + `nlohmann/json` | Kiểu Probe API viết tay lệch schema | Thêm ma trận build C++, thêm ADR thư viện | rclcpp | Loại: hai bản kiểu cho cùng một hợp đồng |
| B. Rust + `ros2-client` (Atostek, Apache-2.0): DDS viết thuần Rust (RustDDS), không link rcl | Lệch tương thích với DDS của robot (FastDDS, CycloneDDS), không chạy với `rmw_zenoh` | Chỉ `cargo build`, không cần cài ROS khi build | RustDDS | **Chọn** |
| C. Rust + `r2r`: binding bindgen tới rcl | Build phải có ROS đã source; FFI và `unsafe` trong cây phụ thuộc | Ma trận build theo distro như C++ | rcl C API | Dự phòng nếu B không nói chuyện được với DDS của robot |
| D. Rust + `rclrs` (ros2-rust, client chính thức) | Sinh kiểu message qua colcon | Kéo colcon vào build | colcon | Loại lúc này; xét lại khi `rclrs` build được bằng `cargo` thuần |

## Decision

- `probe/ros2` là một crate Rust trong workspace của mechops-agent, như `probe/mir`. Nó dùng lại `mechops-protocol` cho mọi kiểu Probe API.
- Phía ROS dùng `ros2-client` (bản 0.10 trở lên, feature `jazzy`). Mỗi message ROS cần dùng là một struct `serde` khai tay trong probe, chỉ với các field probe đọc hoặc ghi.
- Luật của ADR-0012 áp nguyên cho probe: `#![forbid(unsafe_code)]`, không `unwrap`/`expect`/`println!` ngoài test, `tracing` cho log, `cargo-deny` như agent.
- Ranh giới an toàn của ADR-0013 giữ nguyên. Probe chạy trong network namespace DDS của robot, nói với agent qua `/run/mechops/agent.sock`. Probe chết thì agent thấy qua ping (PRB-03).
- Robot dùng `rmw_zenoh` hoặc DDS không nói chuyện được với RustDDS thì đổi sang phương án C. Việc đổi đó cần ADR mới.

## Consequences

+ Một nguồn kiểu cho Probe API. Schema đổi thì probe ros2 hỏng lúc compile, không hỏng lúc chạy.
+ CI build probe không cần image ROS. Chỉ test tích hợp cần ROS thật (mô phỏng Gazebo ở E2E).
+ Không thêm ngôn ngữ thứ ba vào repo agent.
− Tương thích DDS phải tự kiểm. E2E EXP-01 chạy probe với Gazebo Jazzy (FastDDS mặc định) là chốt kiểm đầu tiên.
− Struct message ROS khai tay có thể lệch định nghĩa `.msg`. Mỗi struct ghi rõ gói và tên message, và test tích hợp đọc message thật.
− Người viết C++ trong team không có việc ở probe này.

Nguồn: [ros2-client](https://github.com/jhelovuo/ros2-client), [r2r](https://github.com/sequenceplanner/r2r), [rclrs, FOSDEM 2026](https://fosdem.org/2026/events/attachments/J8ZLKG-introducing_rclrs_the_official_ros_2_client_library_for_rust/slides/266838/fosdem_20_yvdpxuz.pdf).
