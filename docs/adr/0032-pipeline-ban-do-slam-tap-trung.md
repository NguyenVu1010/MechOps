# ADR-0032: Pipeline bản đồ — gói `ban-do-slam`: robot stream cảm biến qua zenoh, SLAM tập trung bằng `graph_slam` trên máy edge, bản đồ 2D + mesh `.glb` vào robotics-backend rồi lên giao diện
- Status: accepted
- Date: 2026-12-17
- Covers: [] (ID thêm vào catalog ở `/feature`: nạp bản đồ qua Package API, platform kéo bản đồ khi có `map.published`, hiển thị mesh `.glb`, E2E mô phỏng từ quét tới giao diện)
- Liên quan: ADR-0018 (ROS 2 Jazzy trong WSL), ADR-0020 (bản đồ thuộc robotics-backend), ADR-0022 (twin 3D; thay một phần), ADR-0025 (gói `robot+fleet`, máy edge), ADR-0028 (mã gói ở mechops-packages), ADR-0029 (Package API), ADR-0031 (cert gói agent xin hộ)

## Context

Founder cần một pipeline trọn: robot đang chạy (trước hết trong môi trường ROS 2 ảo) tạo bản đồ;
bản đồ 2D và 3D tự hiện lên giao diện; robot được vẽ theo thời gian thực trên bản đồ khi vận hành.

Hiện trạng (2026-12-17):

- Bản đồ vào robotics-backend chỉ bằng lệnh tay `rbe-service map import` (CMP-01..06). Mỗi version
  mới phát `map.published` trên `mechops/v1/{t}/services/coord/events/map` (kênh B, một luồng `seq`
  chung với `task` và `plan`). Chưa có endpoint HTTP để nạp.
- Platform có kho bản đồ hiển thị riêng (`/v1/maps`, MAP-01) do admin tải lên; chưa nghe
  `map.published`, dù ADR-0022 đã quyết: khi robotics-backend khai `maps`, platform kéo bản đồ theo
  digest và ẩn nút tải lên.
- ADR-0022 loại point cloud/lidar trực tiếp khỏi Phase 0: mỗi kênh như vậy cần `specs/` và ADR riêng.
- ADR-0025 đã dự liệu gói `robot+fleet` ("SLAM nhiều robot: robot quét, edge ghép") và máy edge GPU
  riêng cho SLAM 3D.
- Founder có sẵn repo `graph_slam` (github `NguyenVu1010/Graph_Slam`): SLAM lidar-quán tính trên
  factor graph (GTSAM), lõi C++17 không ROS, adapter ROS 2 Jazzy `mss_ros2` (vào: `/lidar/points`,
  `/imu/data`, `/wheel/odom`, `/gnss/fix`; ra: `/mss/odometry`, đường đi tối ưu, đám mây điểm, xuất
  `.pcd`), mô phỏng Gazebo Harmonic (kho, hành lang, ngoài trời; robot có lidar 3D + IMU). License
  trong `package.xml` còn `TODO`, repo chưa có file LICENSE.

## Options đã cân nhắc

Nơi chạy SLAM:

1. **Gói SLAM chạy trên từng robot**, chỉ bản đồ đã dựng đi qua mạng. Ít băng thông, dùng lại chuỗi
   Kho gói → deployment → agent. Không ghép được bản đồ nhiều robot; robot phải đủ sức tính.
2. **SLAM tập trung: robot stream cảm biến, máy edge chạy SLAM** (founder chọn). Ghép được dữ liệu
   nhiều robot, robot nhẹ. Băng thông lớn trong LAN nhà máy; cần một đường truyền cảm biến.
3. **Làm ít nhất:** SLAM tay trong sim, `map_saver`, `map import` tay; chỉ phần platform tự động.
   Là bước con của 1 và 2, không đáp ứng "tạo map trong khi vận hành".
4. **Dashboard nói thẳng ROS** (rosbridge/Foxglove). Bỏ qua robotics-backend làm chủ bản đồ (trái
   ADR-0020), thêm một công nghệ ở lớp giao diện. Loại.

Đường truyền cảm biến (khi chọn 2):

- **zenoh-bridge-ros2dds** (founder chọn): đưa topic ROS 2 qua mạng bằng zenoh, có TLS hai chiều,
  dựng bản đồ dần theo thời gian thực. Thêm một công nghệ truyền bên cạnh MQTT.
- **Ghi phiên `.mcap` rồi tải lên** qua HTTPS mTLS: không thêm công nghệ, nhưng bản đồ chỉ có sau
  khi phiên quét kết thúc.
- **MQTT, cắt tin ≤ 64 KB:** đổ tải point cloud lên EMQX một node (ADR-0014). Loại.

Thư viện SLAM: `slam_toolbox` + `rtabmap`, `mrg_slam`, GLIM, `lidarslam_ros2`, hoặc **`graph_slam`
của founder** (chọn: đã có mô phỏng Jazzy + Gazebo Harmonic cùng môi trường ADR-0018, founder làm
chủ mã và thuật toán).

Dạng 3D trên giao diện: đùn tường từ lưới 2D (đang có), point cloud, hoặc **mesh `.glb`** (founder
chọn). Dựng mesh: **Open3D** (MIT, Poisson reconstruction, xuất `.glb` trực tiếp) hoặc PCL + tự ghi glb.

## Decision

### Gói `ban-do-slam` (kind `robot+fleet`, mã nguồn ở mechops-packages theo ADR-0028)

- **Thành phần `robot`:** container `zenoh-bridge-ros2dds` chế độ client, chỉ cho phép (allowlist)
  các topic cảm biến SLAM cần: lidar 3D, IMU, odom bánh xe, GNSS nếu có, `/tf_static`. Không mở
  topic điều khiển nào theo chiều về robot.
- **Thành phần `fleet` (máy edge):** router zenoh + bridge phía edge; một tiến trình `mss_ros2`
  mỗi robot đang quét (namespace theo `deviceId`); bộ xuất bản đồ.
- Bật/tắt bằng Kho gói → deployment → agent (OTA-09, APP-13). Hai phía xác thực zenoh bằng **cert gói
  agent xin hộ** (`pkg-<id>`, `O` = tenant, ADR-0031); router từ chối cert tenant khác.
- Phiên quét: mở/đóng bằng API của gói. Đóng phiên → bộ xuất chạy, nạp một version bản đồ.

### Bản đồ ra

- `graph_slam` xuất đám mây điểm `.pcd` đã tối ưu. Bộ xuất (Python, **Open3D**) sinh:
  - **lưới 2D** `ros-occupancy` (`.pgm` + `map.yaml`), cắt theo dải độ cao cấu hình được — dùng cho
    dẫn đường và trang bản đồ 2D;
  - **mesh `.glb`** bằng Poisson reconstruction, giảm số tam giác tới ngưỡng cấu hình — trang 3D.
- Mỗi version bản đồ mang đúng một file (`map-meta` có một `uri`). Vì vậy lưới 2D là bản đồ
  `{mapId}` dạng `ros-occupancy`, mesh là bản đồ `{mapId}-3d` dạng `glb`, cùng `frame`, nạp cùng lúc
  khi đóng phiên. Dashboard ghép hai cái theo `mapId`. Đồ thị đoạn đường `graph.json` vẫn nạp tay.

### Nạp vào robotics-backend

- Thêm endpoint Package API (chỉ thêm, ADR-0029) để gói có năng lực `mapping` nạp một version bản đồ;
  gọi chung hàm `rbe_maps::import` với lệnh `map import` (cùng luật digest, cỡ, `frame`, CMP-05).
- Mỗi version mới vẫn phát `map.published` qua outbox như CMP-03. Không có đường nạp nào khác.

### Lên giao diện

- Platform subscribe `mechops/v1/{t}/services/coord/events/#` (cả luồng `seq`, như kernel làm với
  luồng platform ở EXT-47); `map.published` → kéo file theo `uri`, kiểm `digest`, lưu bản sao hiển
  thị; hụt `seq` hoặc nối lại → tải lại ảnh `GET /v1/tenants/{t}/maps`. Đúng nhánh "đã khai `maps`"
  của ADR-0022.
- Dashboard nhận sự kiện qua SSE và tự đổi bản đồ đang xem; mesh `.glb` nạp bằng `GLTFLoader` có sẵn
  trong `three` (không thêm thư viện).

### Robot theo thời gian thực

- Giữ pose qua telemetry + SSE như ADR-0022 (2 s, nội suy). Pose phải ở frame của bản đồ; khi đang
  quét, frame đó do `graph_slam` định nghĩa. Nhu cầu ≥ 5 Hz đo trong E2E mô phỏng rồi mới quyết kênh
  `pose` riêng (ADR khác).

### Môi trường ảo

- ROS 2 Jazzy + Gazebo Harmonic native trong WSL (ADR-0018), thế giới và robot của `graph_slam`
  (lidar 3D + IMU). Agent + probe chạy cạnh robot mô phỏng như một robot thật; máy edge mô phỏng là
  một agent `kind: edge` thứ hai trên cùng máy.

### Thay một phần ADR-0022

- Dòng "không có point cloud/lidar trực tiếp" của ADR-0022 không còn đúng **cho gói này**: dữ liệu
  cảm biến đi qua zenoh giữa thành phần của gói, không qua `specs/` hay MQTT của MechOps, nên không
  thêm kênh vào hợp đồng agent. Dashboard vẫn không nhận point cloud trực tiếp.

## Consequences

+ Dùng lại trọn chuỗi đợt 4b (Kho gói, deployment, cert gói, EXT-47); lõi Rust của platform và
  robotics-backend không chạy ROS; hợp đồng MQTT của agent không đổi.
+ Ghép bản đồ nhiều robot làm được ở thành phần `fleet` mà không đổi kiến trúc.
− **Thêm công nghệ:** zenoh (`zenoh-bridge-ros2dds`, Apache-2.0 theo trang phát hành — kiểm file
  LICENSE khi ghim), Open3D (MIT), GTSAM (BSD) và Python trong image gói. Tất cả nằm trong image của
  gói, không vào lõi; mỗi cái ghim phiên bản, qua bước kiểm giấy phép của ADR-0025.
− **`graph_slam` chưa có license:** dev và test được ngay; **trước khi phát hành image gói** founder
  phải chọn license cho repo (và kiểm license GTSAM, Sophus đi kèm).
− Băng thông LAN: lidar 3D thô vài chục Mbit/s mỗi robot. Thành phần `robot` lọc voxel trước khi gửi
  (ngưỡng cấu hình); con số thật đo trong E2E mô phỏng.
− Máy dev 16 GB: Gazebo + SLAM + platform + robotics-backend cùng lúc là sát giới hạn; E2E bản đồ
  chạy một robot, không chạy song song với bộ tích hợp khác.
− Mesh Poisson có thể "phồng" ở chỗ thiếu điểm; ngưỡng mật độ cắt bỏ là tham số của bộ xuất.
− `graph.json` (đặt chỗ của kernel) vẫn vẽ tay; kernel đổi version bản đồ vẫn phải khởi động lại
  (clarify 7 của `m3-do-thi-dat-cho`) — hai việc tách ra ADR/plan sau.
