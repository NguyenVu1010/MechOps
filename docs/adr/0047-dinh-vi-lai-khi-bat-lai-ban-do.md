# ADR-0047: Định vị lại khi bật lại bản đồ: giữ AMCL hay chuyển sang slam_toolbox localization
- Status: proposed (dự thảo, chờ founder quyết; founder hẹn ngày 2026-12-30 khi chọn "Giữ AMCL, mở ADR cho slam_toolbox localization sau")
- Date: 2026-12-31
- Covers: [AMP-04, AMP-05, AMP-08, EXP-16]
- Liên quan: ADR-0037 (khám phá nhiều robot, AMCL trên `/mechops/active_map`), ADR-0038 (probe ros2 bằng Rust),
  ADR-0040 (đặt bản đồ robot theo vị trí trong bản đồ SLAM), ADR-0032 (graph_slam, chưa có định vị lại: backlog L25
  của repo graph_slam), steering S0032, S0033, S0107, S0108, S0109, S0112; agent S0039, S0040

## Context

Bật lại một bản đồ (Settings › "Dùng bản đồ này") thì probe dừng SLAM, chạy AMCL trên `/mechops/active_map` và đặt
vị trí ban đầu bằng vị trí cuối robot báo (ADR-0037 mục 6). E2E cho thấy ba điểm yếu:

1. **Vị trí mồi chỉ đúng khi SLAM của phiên trước đúng.** Lượt 30, 35, 37: SLAM trôi 0,3–0,4 m, AMCL được mồi ở
   vị trí đã trôi. Lượt 49 (S0112): SLAM của hai robot trôi 2,5 m và 1,9 m trong phiên quét thứ hai, bật lại bản
   đầu thì lệch 3,4 m và 2,9 m. Chưa rõ nguyên nhân trôi; EXP-16 nay canh nó.
2. **AMCL không tự sửa khi robot đứng yên.** AMCL chỉ cập nhật khi robot đi hay quay. Gọi
   `request_nomotion_update` (AMP-08 bản đầu, agent S0039) thì lượt 40 AMCL nhảy sang mode sai, lệch 1,08 m; đã bỏ
   (S0040).
3. **E2E đang bù bằng một bước người vận hành ngoài đời không có.** Sau khi nạp bản đồ, E2E cho mỗi robot quay tại
   chỗ một vòng (S0109); catalog AMP-05 ghi rõ điều kiện đó. Robot thật ngoài kho sẽ không tự quay.

AMCL dùng lưới chiếm ô (OccupancyGrid) nên robot nào cũng định vị được trên bản gộp của cả đội, kể cả robot không tham
gia phiên quét. Đó là lý do ADR-0037 chọn nó.

## Options đã cân nhắc

1. **Giữ AMCL, quay tại chỗ là việc của E2E (hiện trạng).**
   - Được: không đổi gì; robot nào cũng định vị trên bản gộp.
   - Mất: ngoài đời robot đứng yên thì vị trí mồi sai vẫn sai tới khi robot chạy; dashboard không biết vị trí có
     chắc hay không.
2. **Giữ AMCL; probe quay tại chỗ một vòng khi nạp bản đồ (tuỳ chọn theo robot), và báo độ chắc của vị trí.**
   - Probe thêm bước "định vị lại": nếu cấu hình robot cho phép và quanh robot trống, quay một vòng bằng Nav2
     `Spin` (có kiểm va chạm), rồi mới báo `coordResult accepted`.
   - Probe đọc hiệp phương sai của AMCL (`amcl_pose`) và báo kèm `amr.pose` một trường độ chắc (thêm trường,
     không đổi nghĩa: `specs/` add-only).
   - Dashboard tô khác robot chưa định vị chắc.
   - Được: sửa được trường hợp mồi lệch vừa (≤ ~0,5 m, phạm vi hạt của AMCL), không cần dữ liệu mới, robot nào cũng
     dùng được. Người dùng thấy được khi vị trí chưa đáng tin.
   - Mất: robot tự quay khi bật bản đồ (phải để tắt được); mồi lệch lớn (lượt 49: 2,5 m) vẫn không sửa được; thêm
     trường trong `specs/` và việc ở dashboard.
3. **slam_toolbox chế độ localization trên pose graph đã lưu.**
   - Cuối phiên quét, mỗi robot gọi `slam_toolbox/serialize_map`; gói `explore-maps` tải `.posegraph` + `.data` lên
     cùng phiên bản bản đồ. Bật lại thì probe chạy slam_toolbox `localization` với file của chính robot đó, đặt
     `map_start_pose` theo vị trí cuối.
   - Được: scan matching trên đồ thị tìm vị trí trong vùng rộng hơn AMCL (tìm vòng lặp), sửa được mồi lệch lớn hơn.
   - Mất:
     - Pose graph của mỗi robot chỉ phủ phần robot đó đã đi, trong frame SLAM riêng của nó, không phải bản gộp; phải
       đổi frame theo phép đặt của ADR-0040.
     - Robot không tham gia phiên quét (hay robot mới) không có pose graph nên không định vị được: mất tính chất
       quan trọng nhất của AMCL.
     - Thêm file vào phiên bản bản đồ (hợp đồng tải file của robotics-backend), dung lượng lớn hơn nhiều so với lưới.
     - Vẫn cần robot chuyển động để khớp nếu mồi lệch xa.
4. **AMCL định vị toàn cục (`reinitialize_global_localization`) khi vị trí mồi đáng ngờ.**
   - Được: không cần vị trí mồi.
   - Mất: hạt rải khắp bản đồ; kho có hành lang giống nhau thì hội tụ sai mode (cùng kiểu lỗi lượt 40); vẫn cần
     robot chạy để hội tụ.
5. **graph_slam định vị lại.** Loại: graph_slam chưa có định vị lại (backlog L25 của repo đó), và MechOps không sửa
   `../graph_slam`.

## Decision (đề xuất, chờ founder)

**Chọn phương án 2, không chuyển sang slam_toolbox localization (phương án 3).**

- Lý do nặng ký nhất: AMCL trên bản gộp là cách duy nhất để mọi robot, kể cả robot không đi trong phiên quét, định vị
  trên một bản đồ chung. Phương án 3 mất điều đó và chỉ sửa được trường hợp mồi lệch lớn, vốn bắt nguồn từ SLAM trôi
  trong phiên quét (S0112). Chỗ đó phải sửa ở gốc, và EXP-16 đã canh nó.
- Phương án 2 đưa bước "quay một vòng" từ E2E vào sản phẩm (có công tắc), và cho người dùng thấy lúc vị trí chưa
  chắc thay vì hiện một chấm sai một cách tự tin.

Nếu founder chọn phương án 2, cần:
- ID mới trong catalog: probe quay định vị lại khi nạp bản đồ (U, `probe/ros2`); pose kèm độ chắc (U, probe + dashboard);
  AMP-05 viết lại để robot tự quay thay vì E2E gửi `cmd_vel`.
- `specs/` của agent: thêm trường độ chắc cho `amr.pose` (add-only, plan khai `contract:`).
- Không thêm thư viện: Nav2 `Spin` và `amcl_pose` đã có trong stack ADR-0037.

## Consequences

**Được**
- Bật lại bản đồ ngoài đời hành xử giống E2E (robot tự quay), AMP-05 không còn dựa vào bước chỉ E2E có.
- Dashboard phân biệt vị trí chắc và chưa chắc.

**Mất / còn treo**
- Robot tự quay khi bật bản đồ: cần công tắc theo robot, mặc định bật cho robot mô phỏng, tắt cho robot của hãng
  (ADR-0036).
- Mồi lệch lớn (SLAM trôi mét) vẫn không tự sửa: phụ thuộc việc tìm và sửa S0112.
- Thêm một trường vào `specs/` và việc ở dashboard.
