# ADR-0037: Nhiều robot tự khám phá và quét bản đồ mới; bản đồ đang dùng của tenant
- Status: accepted; phần gộp bản đồ bằng `map_merge` (mục 8) superseded by ADR-0039; câu "đọc `/map_merged` nên không khám phá trùng chỗ" superseded by ADR-0041
- Date: 2026-12-22
- Covers: [EXP-01, EXP-02, EXP-03, EXP-04, EXP-05, EXP-06, EXP-07, EXP-08, EXP-09, EXP-10, AMP-01, AMP-02, AMP-03, AMP-04, AMP-05]

## Context

Founder đặt mục tiêu ngày 2026-12-22:
- 3 robot tự khám phá và quét một nơi hoàn toàn mới bằng SLAM.
- Bản đồ quét xong được lưu vào database.
- Dashboard vẽ bản đồ và cập nhật vị trí robot liên tục.
- Mục Bản đồ trong Settings bật lại được bất kỳ bản đồ nào, vào bất cứ lúc nào.

Founder chốt bốn điểm (câu hỏi ngày 2026-12-22):

1. **SLAM:** dùng SLAM mã nguồn mở đã được tin dùng trước. Phải đo tài nguyên nếu chạy 3D, hoặc nếu chạy 1 robot 3D cùng 2 robot 2D.
2. **"Bật lại" bản đồ:** đổi cả dashboard lẫn robot. Robot nạp bản đồ đó để định vị.
3. **Trong lúc quét:** dashboard thấy bản đồ lớn dần, khoảng 5 giây một ảnh xem trước. Ảnh xem trước không lưu thành phiên bản.
4. **Đường lệnh quét:** platform → robotics-backend → robot. Founder ghi rõ lý do: agent không cố định nên platform gọi thẳng agent thì không mở rộng ổn định được.

Hiện trạng trước ADR này:
- ADR-0032 dựng bản đồ tập trung bằng `graph_slam` (lidar 3D). Máy dev 16 GB chỉ chạy nổi E2E bản đồ cho một robot (ADR-0032, mục Consequences).
- Chưa có gì cho việc tự khám phá.
- Chưa có khái niệm "bản đồ đang dùng". Dashboard tự lấy bản mới nhất (`dashboard/lib/map-coord.ts`).
- API phiên quét của `slam-mapping` chỉ nghe `127.0.0.1` (chỗ đứt số 3 trên trang kiến trúc).

### Số đo (máy dev: WSL 10 GB RAM, 12 luồng CPU; ROS 2 Jazzy, Gazebo Harmonic không giao diện, TurtleBot3 waffle, lidar 2D 5 Hz)

| Cấu hình | RAM thêm (đỉnh) | Tải CPU trung bình (1 phút) | Ghi chú |
|---|---|---|---|
| 3 robot 2D: Nav2 (tham số mặc định) + slam_toolbox, chưa khám phá | 1,2 GB | ≈ 16 | Mỗi Nav2 ăn ≈ 110% CPU |
| 3 robot 2D + map_merge + explore_lite, tham số mặc định | 1,7 GB | ≈ 18 | Quá tải: TF trễ, Nav2 báo "Robot pose is not available", bản đồ gộp lệch tường |
| Như trên, tham số nhẹ (điều khiển 10 Hz, costmap 2 Hz/0,5 Hz, dung sai TF 1 s) | 1,3 GB | ≈ 4 | Hết lỗi TF |
| Như trên, chạy trọn 5 phút: 3 robot quay cùng hướng, một cầu `/clock` chung | 2,1 GB | ≈ 11 | Cả 3 bản đồ riêng kín toàn khu; bản đồ gộp lệch tường 1–2 ô (5–10 cm). Khu thử (TB3 sandbox) quét xong trong ≈ 2 phút |
| 1 robot 3D (lidar 16 tia, 450 điểm mỗi tia, 5 Hz; RTAB-Map) + 2 robot 2D, chạy trọn 5 phút | 1,4 GB | ≈ 9 | RTAB-Map ≈ 20% một nhân CPU, 290 MB RAM, 19 ms mỗi khung. Gazebo dựng lidar 3D bằng CPU tốn ≈ 30% một nhân |
| Như trên, lidar 3D 900 điểm mỗi tia, 10 Hz | — | ≈ 60 | Máy quá tải vì Gazebo dựng lidar bằng CPU (WSL không có GPU); không robot nào đi được. Đây là giới hạn của máy mô phỏng, không phải của RTAB-Map |

Khởi động 3 robot cùng một lúc thỉnh thoảng làm 2 robot mất TF `odom`. Cho mỗi robot khởi động cách nhau 8 giây thì hết lỗi này.

Kết luận về 3D (founder hỏi):
- Một robot 3D với RTAB-Map chạy cùng hai robot 2D được trên máy dev. Phần nặng của 3D nằm ở mô phỏng cảm biến, không ở SLAM.
- Trên robot thật, RTAB-Map cho một lidar 16 tia cần khoảng một phần năm nhân CPU và 300 MB RAM.
- Chạy cả 3 robot 3D trong mô phỏng thì phải giảm lidar (≤ 450 điểm mỗi tia, 5 Hz) hoặc có GPU.

Ba điều học được khi chạy thử:
- Mỗi robot trong mô phỏng bắc một cầu `/clock` riêng thì đồng hồ nhảy lùi và TF hỏng. Chỉ để một cầu `/clock`.
- Robot xuất phát quay ngược hướng (yaw = π) làm bản đồ riêng của nó bị xoay so với khai báo cho `map_merge`. Vị trí xuất phát khai cho `map_merge` phải đúng cả hướng, không chỉ toạ độ.
- Robot thứ ba thả vào khi hai robot kia đã quét gần hết thì `explore_lite` của nó báo "No frontiers" và đứng yên. Đó là hành vi đúng, không phải lỗi.
- Khi máy tải nặng, slam_toolbox của một robot đôi khi dừng ở trạng thái `configured`: robot đó không có `map → odom` và không đi. E2E phải kiểm và kích hoạt bù (S0023 của mechops-agent).
- Bước dọn của lượt đo phải giết hết node ROS. Một `map_merge` sót từ lượt trước phát bản đồ cũ đã đầy đủ, làm robot của lượt sau báo "No frontiers" ngay.

## Options đã cân nhắc

**SLAM và khám phá cho 3 robot**

| Phương án | Hỏng thế nào | Chi phí vận hành | Khoá vào | Đánh giá |
|---|---|---|---|---|
| A. Mỗi robot chạy SLAM 2D của riêng nó (slam_toolbox) và Nav2. `map_merge` gộp bản đồ khi biết vị trí xuất phát. `explore_lite` của từng robot chọn biên trên bản đồ chung | Biết sai vị trí xuất phát thì bản đồ gộp lệch | Thấp: toàn gói apt hoặc mã BSD nhỏ | Bản đồ 2D; robot phải có Nav2 | **Chọn**. Đã chạy thử 3 robot trên máy dev |
| B. Giữ `graph_slam` tập trung (ADR-0032) cho cả 3 robot, gửi lidar 3D về máy edge | Thiếu RAM trên máy dev; robot vẫn cần bản đồ 2D cục bộ để tự đi | Cao | `graph_slam` | Loại làm đường chính: không đủ máy để kiểm, và vẫn phải có A để robot tự đi |
| C. RTAB-Map 3D trên từng robot | CPU nặng hơn nhiều so với 2D | Vừa | RTAB-Map | Giữ làm lựa chọn cho từng robot có lidar 3D. Xuất được lưới 2D nên `map_merge` gộp chung với A được |
| D. Tự viết thuật toán tìm biên và gộp bản đồ | Mất nhiều tháng | Cao | — | Loại (constitution #6: đã có OSS) |

**Lệnh quét đi đường nào:** founder chọn platform → robotics-backend → robot.
- robotics-backend đã có kênh MQTT tới agent (kênh C, ADR-0020), nên lệnh đi tiếp theo kênh đó.
- Loại đường platform → agent: platform phải biết agent nào giữ robot nào, và cách đó không mở rộng được (lời founder).

**Bản đồ đang dùng nằm ở đâu:** robotics-backend.
- robotics-backend giữ bản gốc của bản đồ và gửi lệnh xuống robot, nên giữ luôn "đang dùng".
- Platform chỉ hiện ra và gọi API. Loại phương án để platform giữ: robot sẽ phải nghe hai nguồn.

## Decision

1. **Robot tự đi và tự quét (phần mềm của robot, không phải mã MechOps).**
   - Mỗi robot ROS 2 tự khám phá cần: Nav2, slam_toolbox (2D) hoặc RTAB-Map (3D, có xuất lưới 2D), và `explore_lite`.
   - Trong mô phỏng, các thứ này nằm trong image của robot giả.
   - MechOps chỉ bật và tắt việc khám phá. `explore_lite` có sẵn chỗ tạm dừng và tiếp tục (`explore/resume`).
2. **Gộp bản đồ trên máy edge.**
   - `map_merge` (m-explore-ros2) gộp các bản đồ, biết trước vị trí xuất phát của từng robot, và ra `/map_merged` ở frame `world`.
   - Vị trí xuất phát khai khi mở phiên quét.
   - `explore_lite` của mỗi robot đọc `/map_merged`, nên hai robot không khám phá lại cùng một chỗ.
3. **Gói mới `explore-maps` (mechops-packages, kind `fleet`).**
   - Chạy cạnh `map_merge` trên máy edge.
   - Hỏi robotics-backend phiên quét nào đang mở.
   - Cứ 5 giây đẩy một ảnh xem trước của `/map_merged`, chỉ khi ảnh đổi.
   - Khi phiên đóng, nạp bản cuối thành một phiên bản qua `maps-source@1`. Đây đúng là đường lưu vào database đã có.
   - Interface mới: `explore-session@1`.
4. **robotics-backend giữ phiên quét và bản đồ đang dùng.**
   - Phiên quét: `mapId`, danh sách robot kèm vị trí xuất phát, các trạng thái `open → stopping → done | failed | cancelled`. Mỗi tenant chỉ có một phiên mở.
   - Vị trí xuất phát khai theo **hệ toạ độ chung của nơi đó** (một tenant, một hệ). Nhờ vậy mọi bản đồ do phiên quét của tenant tạo ra dùng chung gốc (bản đồ của hãng, như MiR ở ADR-0036, giữ gốc riêng): vị trí trên bản này dùng được làm vị trí ban đầu trên bản khác. Tin `map` không có `initialPose` thì probe lấy vị trí cuối đã báo, kể cả khi vị trí đó thuộc bản đồ trước (steering S0024 của mechops-agent).
   - Ảnh xem trước: chỉ giữ ảnh mới nhất, không thành phiên bản.
   - Bản đồ đang dùng: mỗi tenant một cặp `mapId` + `version`.
   - Mỗi thay đổi phát một event trên kênh B: `scan.state`, `scan.preview`, `map.activated`.
   - Platform chuyển các event đó lên dashboard qua SSE.
5. **Kênh C thêm hai topic (chỉ thêm, `specs/` của agent).**
   - `devices/{deviceId}/coord/scan`: bắt đầu hoặc dừng khám phá.
   - `devices/{deviceId}/coord/map`: nạp bản đồ đang dùng.
   - Cả hai được ack trên `coord/ack`.
   - Agent chỉ subscribe cho device có năng lực `explore` hoặc `maps`, rồi chuyển tin cho probe qua Probe API (tin mới `scan` và `map`).
6. **`probe/ros2` (mechops-agent, Rust với `ros2-client` theo ADR-0038).**
   - Gửi `amr.pose` theo frame `world` của phiên, đặt tên frame theo `mapId`.
   - Bật và tắt `explore_lite`.
   - Khi nhận `map`:
     - dừng SLAM;
     - chạy AMCL trên `/mechops/active_map`;
     - đặt vị trí ban đầu theo tin `map`, nếu tin không có thì lấy vị trí cuối cùng đã biết;
     - báo xong bằng một event của probe.
7. **Dashboard.**
   - Trang `/map` có nút Bắt đầu quét và Kết thúc quét (quyền admin).
   - Trong lúc quét, trang vẽ ảnh xem trước dưới vị trí robot.
   - Settings › Bản đồ có nút "Dùng bản đồ này" và đánh dấu bản đang dùng. `/map` mặc định mở bản đang dùng.
8. **Thư viện mới.** Tất cả chỉ chạy trong robot giả hoặc trong image của gói, không vào agent hay server:

   | Thư viện | Giấy phép | Dùng ở đâu |
   |---|---|---|
   | Nav2 | Apache-2.0 | robot |
   | slam_toolbox | LGPL-2.1, liên kết động trong image | robot |
   | m-explore-ros2 (`explore_lite`, `multirobot_map_merge`), ghim theo commit | BSD | robot, gói |
   | RTAB-Map, chỉ cho robot 3D | BSD | robot |

## Consequences

**Được**
- 3 robot quét được trên máy dev 16 GB, chừa chỗ cho platform, robotics-backend và EMQX.
- Robot 3D vẫn ghép chung được, vì RTAB-Map xuất lưới 2D.

**Mất / còn treo**
- Robot phải có Nav2. Robot của hãng như MiR không tự khám phá qua MechOps; chúng dùng bản đồ của hãng (ADR-0036).
- Vị trí xuất phát phải khai đúng. Khai sai thì bản đồ gộp lệch. Đo bằng EXP-01 so với bản đồ thật của thế giới mô phỏng.
- Robot cần file bản đồ đang dùng, nhưng không gửi qua MQTT được vì MQTT giới hạn 64 KB. Cách làm:
  - Gói `explore-maps` tải file từ robotics-backend bằng cert của gói.
  - Gói phát file đó lên ROS ở topic `/mechops/active_map` (QoS transient local).
  - Tin `map` xuống probe chỉ báo `mapId`, `version`, `digest` và vị trí ban đầu.
  - Probe chuyển robot sang AMCL đọc topic đó và chờ tới khi `digest` khớp.
  - Probe không giữ giấy tờ đăng nhập nào.
- `graph_slam` (ADR-0032) vẫn là đường cho lidar 3D chất lượng cao. ADR này không thay ADR-0032, chỉ thêm một đường 2D.
- Pose vẫn đi qua telemetry (2 s, ADR-0022). Trong mô phỏng hạ xuống 1 s. Kênh ≥ 5 Hz vẫn để sau, như ADR-0032.
