# ADR-0022: Twin hình ảnh 3D ngay trong Phase 0 — three.js + urdf-loader trong dashboard
- Status: accepted; một phần thay bởi ADR-0032 (dữ liệu lidar cho gói `ban-do-slam`, bản đồ 3D dạng mesh `.glb` từ SLAM)
- Date: 2026-12-05
- Covers: [] (nhóm MAP-xx thêm vào catalog trước bài test đầu tiên — `docs/product/11-chuc-nang-platform.md` mục 6)
- Liên quan: ADR-0017 (Next.js), ADR-0020 (bản đồ thuộc robotics-backend), ADR-0007 (SSE)

## Context

Ngày 2026-12-05 founder yêu cầu dashboard hiển thị **map 3D, model robot và digital twin**,
làm **ngay trong Phase 0**. Điều này ngược với roadmap đang ghi:

- spec v2 mục 6 gạch ThreeJS ("Phase 1 khi có map view");
- phase plan 1.4: "map view 2D (canvas/deck.gl — chưa cần ThreeJS)", Phase 2 "chưa cần 3D trừ
  khi khách trả tiền";
- phase plan Phase 4 và master plan mục 6: digital twin "chỉ khi có khách tài trợ".

Founder đã được nêu đánh đổi (OTA M3 — sản phẩm chủ lực — lùi vài tuần) và vẫn chọn 3D
trong Phase 0. ADR này ghi quyết định đó và chốt **cỡ** của "digital twin" để nó không trôi
thành dự án mô phỏng.

Dữ liệu đã có: telemetry `profiles.amr.pose {x, y, yaw, frame}` mỗi 2 s (spec v0.3.0),
battery, `missionState`, `velocity`. Chưa có: bản đồ, model robot, joint state.

"Digital twin" có ba mức:

1. **Twin trạng thái** — bản sao trạng thái + cấu hình (desired/reported). Làm cùng chức năng
   cấu hình robot (`11-chuc-nang-platform.md` mục 3.4), không thuộc ADR này.
2. **Twin hình ảnh** — bản đồ nhà máy và robot đặt đúng pose realtime, vẽ bằng model thật.
3. **Twin mô phỏng** — chạy thử nhiệm vụ/OTA trên mô phỏng vật lý (Gazebo/Isaac).

## Options đã cân nhắc

1. **three.js + @react-three/fiber + urdf-loader trong dashboard.** ← chọn
   - three.js (MIT) là chuẩn WebGL phổ biến nhất; urdf-loader (Apache-2.0) đọc URDF + mesh
     STL/DAE/OBJ ra cây three.js; fiber (MIT) cho viết cảnh bằng component React như phần
     còn lại của dashboard (ADR-0017).
   - Hỏng thế nào: GPU yếu ở PC nhà máy, nhiều robot làm tụt fps — giảm bằng instancing và
     LOD; WebGL không có → chế độ nhìn từ trên 2D cùng dữ liệu.
   - Khoá vào: three.js. Đổi sang engine khác chỉ phải viết lại lớp vẽ, dữ liệu (map, model,
     pose) không đổi.
2. **Nhúng / link-out Lichtblick** (fork MPL-2.0 của Foxglove Studio, có panel 3D, URDF, map).
   Ít công nhất, nhưng là một ứng dụng khác: không white-label được (spec v2 bán white-label),
   cần nối thẳng ROS bridge tới robot (đi vòng mTLS + ACL của ta), không biết khái niệm
   tenant/nhóm/OTA. Giữ làm **công cụ debug sâu** link-out như phase plan 1.4, không làm màn
   giám sát chính.
3. **deck.gl.** Mạnh cho bản đồ 2D/2.5D nhiều điểm, nhưng không đọc URDF, mesh robot phải tự
   lo — mất đúng phần founder muốn (model robot).
4. **Babylon.js.** Đủ năng lực, nhưng nặng hơn, không có loader URDF tương đương urdf-loader,
   hệ React kém hơn.
5. **Chỉ 2D trong Phase 0, 3D sau** (đề xuất ban đầu). Founder loại ngày 2026-12-05.

## Decision

### Phạm vi: chỉ mức 2 (twin hình ảnh)

- Có: bản đồ 3D, robot đặt theo pose realtime, model robot từ URDF (tư thế tĩnh), đường đi /
  task khi robotics-backend có (ADR-0020), chọn robot để mở chi tiết.
- Không có trong Phase 0: joint state động (tay máy cử động), point cloud/lidar trực tiếp,
  camera, mô phỏng vật lý (mức 3 vẫn ở Phase 4). Mỗi món trong số này cần thêm kênh dữ liệu
  trong `specs/` và một ADR riêng.

### Thư viện

- `three`, `@react-three/fiber`, `urdf-loader` — ghim phiên bản chính xác trong
  `dashboard/package.json`, `npm audit` sạch khi thêm (cùng luật S0003).
- Chỉ nạp ở trang bản đồ và tab vị trí (`next/dynamic`, `ssr: false`): trang khác không tải
  bundle 3D.
- Không thêm thư viện 3D nào khác (drei, postprocessing…) nếu không có ADR bổ sung.

### Bản đồ

- Nguồn: **bản đồ ROS** (`.pgm`/`.png` + `map.yaml`: `resolution`, `origin`,
  `occupied_thresh`) — đúng định dạng Nav2 `map_server` mà robot AMR đã có.
- 3D dựng từ occupancy grid: mặt sàn là ảnh bản đồ, ô bị chiếm đùn thành tường cao cố định.
  Tuỳ chọn: một file layout `.glb` do vendor cung cấp đè lên (kệ, máy) — căn bằng origin.
- **Chủ dữ liệu không đổi so với ADR-0020:** bản đồ dẫn đường thuộc robotics-backend.
  Platform chỉ giữ **bản sao hiển thị**, chỉ đọc:
  - khi robotics-backend chưa khai năng lực `maps`: admin tải bản đồ lên dashboard;
  - khi đã khai `maps`: platform kéo bản đồ qua Coord API theo digest (cùng cơ chế ADR-0020
    "phát bản đồ"), nút tải lên bị ẩn.
- Pose có `frame` khác frame của bản đồ (mặc định `map`) → **không vẽ**, hiện cảnh báo. Vẽ
  sai chỗ tệ hơn không vẽ.

### Model robot

- Thực thể **model robot** (ví dụ "AMR-500 rev B") thuộc platform: URDF + mesh (một file
  `.zip`), footprint (dài × rộng × cao), schema cấu hình (mục 3.4 của tài liệu chức năng).
  Mỗi robot gắn một model; chưa gắn → hộp theo footprint mặc định.
- Tải lên chỉ admin. Kiểm khi nhận: cỡ ≤ 50 MB, chỉ đuôi `.urdf .stl .dae .obj .glb .png
  .jpg`, đường dẫn trong zip không thoát thư mục (zip slip), `package://` chỉ trỏ vào trong
  zip. URDF chỉ được parse trong trình duyệt, server không thực thi gì từ nó.
- File lưu trong volume `assets` của server (không vào Postgres), phục vụ cùng origin qua
  proxy dashboard (ADR-0017), có kiểm quyền tenant như mọi API.

### Pose realtime

- Pose đi theo telemetry hiện có (2 s/lần) qua SSE: thêm sự kiện `pose` vào `/v1/stream`
  (bản minor của `api/openapi.yaml`, lọc tenant như `status`). Dashboard nội suy giữa hai mẫu
  để chuyển động mượt.
- Tần số cao hơn (≥ 5 Hz) cần kênh `pose` riêng trong `specs/` — để dành, quyết khi đo được
  nhu cầu thật; không làm trong ADR này.

### Ngưỡng nghiệm thu

- 200 robot trên bản đồ 4000 × 4000 ô: ≥ 30 fps trên laptop đồ hoạ tích hợp (biên bản [H]).
- Pose mới hiện trên bản đồ ≤ 3 s sau khi agent gửi telemetry.

## Consequences

+ Đáp ứng yêu cầu founder: giám sát trực quan bằng bản đồ 3D và model robot thật, điểm bán
  khác biệt so với dashboard monitoring giá rẻ.
+ Dữ liệu (bản đồ ROS, URDF, pose) là chuẩn ROS sẵn có: vendor không phải làm gì mới, và lớp
  vẽ thay được mà không đổi hợp đồng.
− Phase 0 dài thêm: ước 3–4 tuần cho MAP + quản lý model, chen trước M3. OTA (lý do khách trả
  tiền) lùi tương ứng.
− Thêm 3 dependency frontend phải theo dõi bản vá; bundle trang bản đồ nặng hơn (~600 KB gzip).
− Server thêm volume `assets` và luồng tải file lên — bề mặt tấn công mới (zip, mesh); đã
  khoá bằng luật ở trên, test MAP-03 kiểm.
− Các đoạn roadmap nói "chưa cần ThreeJS / 3D" (spec v2 mục 6, phase plan 1.4 và Phase 2) và
  "digital twin Phase 4" nay chỉ còn đúng cho **mức 3** (mô phỏng). Các file đó trỏ về ADR này.
