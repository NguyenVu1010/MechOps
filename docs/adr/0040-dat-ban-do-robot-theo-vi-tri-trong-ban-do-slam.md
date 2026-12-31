# ADR-0040: Đặt bản đồ của robot theo cả vị trí của robot trong bản đồ SLAM lúc mở phiên
- Status: accepted
- Date: 2026-12-22
- Covers: EXP-07, AMP-05
- Supersedes: một phần ADR-0039 mục Decision (pose ô (0, 0) của bản robot = vị trí xuất phát ∘ origin)

## Context

ADR-0039 đặt bản đồ SLAM của từng robot vào khung của phiên bằng "vị trí xuất phát ∘ origin của bản
đồ". Công thức ngầm cho rằng lúc mở phiên robot đứng ở gốc khung bản đồ SLAM của nó.

Điều đó chỉ đúng ở lần quét đầu sau khi robot bật. Khi robot đã định vị trên một bản đồ, probe khởi
động lại `slam_toolbox` cho phiên mới (EXP-11). `slam_toolbox` đặt khung bản đồ mới ở gốc odom (chỗ
robot bật máy), không ở chỗ robot đang đứng.

E2E explore lượt 10 (repo chính, 2026-12-22): phiên thứ hai `kho-2` phủ 12 %, lệch tường trung vị
0,81 m. `explore_lite` thấy robot nằm ngoài vùng đã biết và báo "No frontiers" suốt phiên. Vị trí cuối
trên `kho-2` sai, nên khi chọn lại `kho-1` (AMP-05) robot lệch 1,8–4 m.

## Options đã cân nhắc

| Phương án | Hỏng thế nào | Vận hành | Khoá vào | Quyết định |
|---|---|---|---|---|
| A. Gói đọc TF của robot: `odom → base` lúc mở phiên, `map → odom` của SLAM; khung bản đồ = xuất phát ∘ nghịch đảo(vị trí robot trong bản đồ) | Robot đã đi trước khi gói đọc TF thì lệch đúng quãng đó | Thấp: thêm một subscription `/<ns>/tf` mỗi robot | Robot phải phát TF `map → odom → base_footprint` (đã là điều kiện của probe) | **Chọn** |
| B. Probe đặt SLAM bắt đầu ở vị trí hiện tại khi khởi động lại | `slam_toolbox` chế độ mapping không có tham số đặt gốc bản đồ mới | — | `slam_toolbox` | Loại: không làm được với `slam_toolbox` |
| C. Bắt robot về chỗ bật máy trước mỗi phiên quét | Người vận hành phải lái robot về | Cao | Không | Loại: vô lý với người dùng |

## Decision

Chọn A. Khi phiên mở, thành phần `bridge` của gói explore-maps đăng ký `/<ns>/tf` của từng robot:

- `odom → base_footprint` (hoặc `base_link`) đầu tiên sau khi phiên mở: chỗ robot đứng khi khai vị
  trí xuất phát.
- Khi bản đồ SLAM đầu tiên của robot tới: vị trí robot trong bản đồ = `map → odom` mới nhất ∘
  `odom → base` ở trên (chưa có `map → odom` thì coi là đồng nhất: SLAM vừa khởi động).
- Khung bản đồ của robot trong khung phiên = vị trí xuất phát ∘ nghịch đảo(vị trí đó). Phần còn lại
  của ADR-0039 giữ nguyên.

## Consequences

- Lần quét đầu không đổi kết quả: robot ở gốc bản đồ SLAM, nghịch đảo là đồng nhất.
- Gói cần TF của robot. Robot nào probe ros2 dùng được thì đã có TF này.
- Lệch nếu robot đi trước khi gói nhận TF đầu tiên của phiên: robot chỉ đi khi probe bật khám phá,
  sau khi phiên mở; gói đọc TF trong vòng một nhịp hỏi phiên (2 s).
- Test đơn vị EXP-07 kiểm `anchor` và phép ghép khi robot không ở gốc; E2E AMP-05 kiểm ở mức hệ thống
  (phiên thứ hai, rồi chọn lại bản đầu).
