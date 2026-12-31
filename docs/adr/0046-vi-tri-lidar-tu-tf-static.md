# ADR-0046: Gói slam-mapping lấy vị trí lidar so với IMU từ `/tf_static` của từng robot
- Status: accepted
- Date: 2026-12-23
- Covers: SLM-34
- Bổ sung: ADR-0032 (SLAM tập trung trên edge bằng graph_slam)

## Context

Theo ADR-0032, robot không tự chạy SLAM. Bridge chở lidar, IMU, odom và `/tf_static` thô về máy edge;
graph_slam (`mss_node`, một tiến trình mỗi robot) ghép lidar với IMU để sinh keyframe, rồi `mapper`
dựng bản đồ từ keyframe. Muốn ghép đúng, `mss_node` phải biết lidar đặt ở đâu so với IMU
(`frames.T_b_l` trong cấu hình graph_slam). Nó chỉ đọc khoá này từ file cấu hình, mặc định lidar trùng
gốc IMU, và không đọc `/tf_static` (S0082). Cấu hình gói lại theo tenant, không theo robot. Một robot
gắn lidar lệch IMU 10 cm và nghiêng 2° sẽ cho bản đồ méo mà không có lỗi nào báo ra.

Founder hỏi (2026-12-23): "tưởng gói chỉ nhận keyframe". Đúng với `mapper`; nhưng keyframe do
graph_slam trên edge sinh ra từ dữ liệu thô, nên bước sinh keyframe cần vị trí lidar.

## Options đã cân nhắc

1. **Đọc `/tf_static` robot đã phát, sinh overlay cho từng robot (chọn).** URDF của robot đã mô tả
   vị trí lidar và IMU; robot_state_publisher phát nó lên `/tf_static`, bridge đã chở về edge dưới
   `/<ns>/tf_static`. Không nhập tay, không sửa `../graph_slam` (graph_slam đã nhận `config_overlay`
   riêng cho từng tiến trình).
2. **Admin nhập tay theo từng robot trong cấu hình gói.** Đơn giản nhưng dễ nhập sai, và lặp lại thông
   tin URDF đã có. Giữ làm đường đè: overlay của admin có `frames.T_b_l` thì dùng nó (hiệu chuẩn đo
   tay chính xác hơn URDF).
3. **Chuyển SLAM lên robot, gói chỉ nhận keyframe.** Đổi kiến trúc ADR-0032, tốn CPU robot; không đáng
   chỉ để giải bài vị trí lidar.

## Decision

- Trước khi chạy `mss_node` cho robot `/<ns>`, thành phần `slam` đọc `/<ns>/tf_static` (QoS transient
  local), lấy frame của lidar từ `header.frame_id` của `/<ns>/lidar/points` và frame của IMU từ
  `/<ns>/imu/data`, rồi tính lidar trong khung IMU qua cây TF tĩnh (đi xuôi hay ngược cạnh đều được).
- Kết quả ghi vào một overlay riêng của robot: overlay chung của gói (`OVERLAY`) cộng `frames.T_b_l`.
  Quaternion theo thứ tự Hamilton (w, x, y, z) như graph_slam.
- Overlay chung đã có `frames.T_b_l` thì dùng nguyên overlay đó, không đọc `/tf_static`.
- Không có đủ TF tĩnh nối hai frame trong 5 s thì **không mở phiên** (`start_failed`, thông điệp nêu
  robot và hai frame thiếu). Bản đồ méo lặng lẽ tệ hơn một phiên không mở được.

## Consequences

- Robot phải phát `/tf_static` có đường nối frame lidar với frame IMU (URDF chuẩn đã có), hoặc admin
  khai `frames.T_b_l` trong overlay. Bài E2E SLM-01 phải dùng robot mô phỏng có `/tf_static`.
- Mở phiên chậm thêm khoảng 0,5 s mỗi robot khi dữ liệu có sẵn; robot im lặng tốn đủ 5 s rồi phiên bị từ chối.
  Probe chạy lần lượt từng robot (tối đa 8 robot, ADR-0032).
- `run_slam.sh` (script dev, dùng cho contract SLM-23) không đọc `/tf_static`: nó luôn chạy với overlay có
  sẵn `frames.T_b_l`.
- Mã lỗi API phiên không đổi (`start_failed`); không chạm `specs/`.
