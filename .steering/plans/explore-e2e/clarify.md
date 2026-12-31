---
plan: explore-e2e
milestone: M3
status: answered
created: 2026-12-22T07:13:25Z
covers: [EXP-01, EXP-02, AMP-05]
adr: [0037, 0038]
requirements:
  - "ADR-0037, ADR-0038; mục tiêu founder 2026-12-22"
answered: 2026-12-22T07:14:59Z
questions: 10
---

# explore-e2e · clarify — CHƯA RÕ CÁI GÌ

> Agent điền câu hỏi. **Người** điền đáp án. Chưa có đáp án thì chưa sang plan.md.

> Founder uỷ quyền (2026-12-01, 2026-12-22): tự điền theo phương án đề xuất, ghi lý do chọn và lý do loại.

### 1. "Admin bấm trên dashboard": bấm thật trong trình duyệt hay gọi API của nút?
**Đáp:** Gọi đúng API mà nút gọi, đăng nhập bằng `POST /v1/auth/login` với admin thật, và đọc `GET /v1/stream`
(SSE) như dashboard. Loại trình duyệt: cần dựng Next.js và Playwright (EXT-44 chưa có), mà phần hiển thị đã có
test riêng (EXP-10, AMP-02). Loại "ký JWT trong test" như IT của platform: E2E phải đi đường đăng nhập thật.

### 2. Cert: robotics-backend cần cert server mà platform tin (platform chỉ tin `ca.pem` của instance)
**Đáp:** `mechops-server init-ca --server-names server,localhost,rbe` rồi cho `rbe-service` dùng chung
`server.pem/.key` làm cert server Coord API (chỉ trong E2E). Cert MQTT của robotics-backend xin bằng
`mechops-server service-cert --service coord --instance a` để có ACL thật. Loại: thêm lệnh cấp cert server
có SAN cho dịch vụ vào platform — là tính năng mới cần ID và plan riêng; ghi thành việc sau.

### 3. Broker và database
**Đáp:** Một EMQX theo cấu hình của platform (ACL từ Postgres của platform), một Postgres timescale chứa hai
database (`mechops` cho platform, `rbe` cho robotics-backend). Loại EMQX `it` của robotics-backend: ACL khác
bản thật, agent enroll qua platform sẽ không có quyền.

### 4. Gói `explore-maps` chạy thế nào
**Đáp:** Container từ `components/bridge/Dockerfile` (target `runtime`), `network_mode` chung mạng DDS với
robot, cert gói `pkg-explore-maps` do `e2e-certs` cấp; `--client-ca` của robotics-backend gộp `ca.pem` của
platform và `api-ca.pem` của `e2e-certs`; `MECHOPS_PACKAGE_CA` = `ca.pem` của platform (kiểm cert server
`rbe`). robotics-backend dùng `--packages-file`. Loại triển khai qua platform: cần ký gói và agent edge có
docker, ngoài mục tiêu của ba ID này.

### 5. Agent và probe
**Đáp:** Một `mechops-agent` (kind `edge`, không docker) enroll bằng token thật, một `ros2-probe` khai 3 robot
(`/tb3_1`, `/tb3_2`, `/tb3_3`). Agent đã phục vụ nhiều device qua `hello` của probe. Binary build trong runner
(Rust 1.91 như dev image của agent). Loại ba agent: thêm ba lần enroll mà không thử thêm gì.

### 6. Robot mô phỏng
**Đáp:** Image mới `e2e/explore-sim` từ `ros:jazzy-ros-base-noble` ghim digest: Gazebo Harmonic không giao diện,
`nav2-minimal-tb3-sim` (thế giới `tb3_sandbox`), Nav2 tham số nhẹ, `slam_toolbox` (node lifecycle tên
`slam_toolbox`), `amcl`, `explore_lite` build từ m-explore-ros2 ghim cùng commit với gói. Launch lấy từ lượt đo
của ADR-0037: một cầu `/clock`, robot cách nhau 8 s, tham số nhẹ. `explore_lite` mặc định chạy ngay khi lên,
nên launch gửi `explore/resume false` cho từng robot sau khi explore lên (robot đứng yên tới khi có phiên).
Loại dựng sim native trong WSL như lượt đo: không lặp lại được trên máy khác và CI.

### 7. Vị trí thật và bản đồ thật để so
**Đáp:** Bản đồ thật: `nav2_bringup/maps/tb3_sandbox.pgm` (0,05 m, gốc (−10, −10), cùng frame thế giới Gazebo).
Vị trí thật: cầu `gz` → ROS của pose model, sim ghi `{name, x, y, yaw, t}` ra volume chung 2 Hz. Hệ toạ độ của
nơi đó = frame thế giới Gazebo, nên vị trí xuất phát khai trong `POST /v1/scans` là toạ độ spawn. Loại so với
bản đồ gộp do test tự dựng: vòng tròn, không đo được lệch.

### 8. Cách đo phủ và lệch tường
**Đáp:** Đặt bản đồ quét (frame phiên = thế giới) lên lưới bản đồ thật theo gốc và độ phân giải. Phủ = số ô trống
của bản đồ thật (đi tới được từ vị trí xuất phát, flood fill) mà bản quét biết (trống hoặc chiếm) / tổng.
Lệch tường = trung vị (median) khoảng cách từ mỗi ô chiếm của bản quét tới ô chiếm gần nhất của bản thật
(biến đổi khoảng cách), phải ≤ 0,15 m; kèm phân vị 90 trong log. Loại lấy lớn nhất: một ô nhiễu làm hỏng cả lượt.

### 9. Hạn thời gian
**Đáp:** Khám phá tối đa 6 phút mỗi bản đồ (khu sandbox quét xong ≈ 2 phút ở ADR-0037); hết hạn mà phủ chưa
đủ thì test đỏ với số đo trong log. Kết thúc quét khi `explore_lite` cả 3 robot báo hết biên (probe không báo
điều này, nên test chờ bản xem trước ngừng đổi 30 s) hoặc hết hạn.

### 10. Bản đồ thứ hai cho AMP-05
**Đáp:** Cùng thế giới, mapId khác (`kho-2`), quét lần hai. Sau đó chọn lại `kho-1`. Kiểm robot định vị trên
`kho-1` bằng `pose.frame == kho-1` và lệch ≤ 0,3 m so với vị trí thật. "Khởi động lại platform": dừng và chạy
lại tiến trình `mechops-server`, gọi `GET /v1/active-map`.
