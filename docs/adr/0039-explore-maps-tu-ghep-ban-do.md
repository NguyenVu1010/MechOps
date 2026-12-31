# ADR-0039: Gói explore-maps tự ghép bản đồ các robot theo vị trí xuất phát, bỏ map_merge
- Status: accepted; công thức đặt bản đồ robot (mục Decision) superseded by ADR-0040
- Date: 2026-12-22
- Covers: EXP-07, EXP-01
- Supersedes: một phần ADR-0037 mục 8 (dùng `map_merge` của m-explore-ros2 để gộp bản đồ)

## Context

ADR-0037 chọn `map_merge` (m-explore-ros2) để gộp bản đồ của các robot khi biết vị trí xuất phát,
ra `/map_merged` ở frame `world` cho `explore_lite` và cho bản đồ cuối của phiên quét.

Lượt E2E 3 robot đầu tiên chạy hết vòng (repo chính, plan explore-e2e, 2026-12-22) cho bản đồ
phủ 95% nhưng lệch tường trung vị 0,35 m, p90 0,72 m so với bản đồ thật của thế giới mô phỏng. Đọc
mã `map_merge` ở commit đã ghim (`merging_pipeline.h`, `merging_pipeline.cpp`) thấy hai chỗ:

- `feed` biến mỗi lưới thành ảnh và bỏ `info.origin`: ô (0, 0) của bản đồ robot bị đặt đúng tại
  vị trí xuất phát. slam_toolbox để origin âm và dời dần khi bản đồ lớn lên, nên mỗi robot lệch
  một khoảng khác nhau và khác nhau theo thời gian. Mã có ghi chú `TODO: attempt fix for SLAM
  toolbox`.
- `composeGrids` đặt origin của bản gộp ở tâm ảnh (`-width/2 * resolution`), không theo frame
  `world`.

Lượt đo cho ADR-0037 không lộ lỗi vì bản đồ đã phủ gần hết khu sáu cạnh đối xứng quanh (0, 0). Bản
gộp đo lại bằng cùng công cụ: trung vị 0,05 m. Quét dở hoặc khu không đối xứng thì lệch.

`explore_lite` cũng đọc `/map_merged` làm costmap, nên đích khám phá bị tính trên bản đồ lệch.

## Options đã cân nhắc

| Phương án | Hỏng thế nào | Vận hành | Khoá vào | Quyết định |
|---|---|---|---|---|
| A. Gói tự ghép: đọc `/<ns>/map` của từng robot, đặt theo vị trí xuất phát ∘ origin của bản đồ, luật "chiếm > trống > chưa biết", phát `/map_merged` frame `world` | Sai vị trí xuất phát thì lệch (như mọi cách dùng vị trí đã biết) | Thấp: khoảng 80 dòng Python thuần, test đơn vị không cần ROS; image bỏ OpenCV, Boost, bước build C++ | Không | **Chọn** |
| B. Vá `map_merge` lúc build (dùng origin khi warp, đặt origin bản gộp theo ROI) | Bản vá C++ trên mã người khác, phải giữ khi đổi commit | Vừa: vẫn build C++ với OpenCV | m-explore-ros2 | Loại: sửa hai chỗ trong pipeline ảnh của người khác khó hơn tự viết phép đặt lưới |
| C. Giữ `map_merge`, căn bản gộp về frame thế giới bằng cách so với bản của một robot | Đoán thêm một phép biến đổi, sai khi bản đồ thưa | Vừa | m-explore-ros2 | Loại: chữa triệu chứng, không chữa phép đặt từng bản |
| D. `map_merge` chế độ tự ước lượng (không cần vị trí xuất phát) | Ước lượng hỏng khi bản đồ ít điểm chung, nhất là lúc mới quét | Vừa | m-explore-ros2 | Loại: ADR-0037 đã chọn vị trí xuất phát biết trước |

## Decision

Chọn A. Thành phần `bridge` của gói explore-maps:

- Khi phiên quét mở, đăng ký `/<ns>/map` của từng robot trong phiên.
- Mỗi giây, nếu có bản đồ robot mới, ghép tất cả vào frame của phiên (frame `world` của máy edge):
  - pose của ô (0, 0) mỗi bản = vị trí xuất phát ∘ origin của bản đồ đó (có cả yaw);
  - lưới kết quả có origin là bội số nguyên của độ phân giải tính từ (0, 0), để ô không trôi khi
    bản đồ lớn lên;
  - mỗi ô lấy giá trị lớn nhất robot báo (chiếm > trống > chưa biết), như `map_merge`.
- Phát kết quả lên `/map_merged` (reliable + transient local, frame `world`) cho `explore_lite`, và
  dùng chính lưới đó cho ảnh xem trước và bản đồ cuối.

`explore_lite` (m-explore-ros2) vẫn dùng như ADR-0037; chỉ phần gộp bản đồ đổi.

## Consequences

- Image của bridge chỉ còn ROS 2 Jazzy base và mã Python của gói; bỏ dependency m-explore-ros2 khỏi
  gói explore-maps (`dependencies.yaml`). Bản vá Boost.Thread (packages S0013) không còn cần.
- Test đơn vị EXP-07 kiểm phép ghép: origin của bản đồ, yaw xuất phát, yaw của origin, luật ghép,
  nhiều robot, độ phân giải lệch.
- E2E EXP-01 đo lệch tường so với bản đồ thật; đó là chỗ canh lỗi này ở mức hệ thống.
- Ghép bằng Python thuần tốn CPU theo diện tích bản đồ. Với bản đồ vài chục mét vuông, mỗi lần
  ghép dưới một giây và chỉ chạy khi có bản đồ robot mới (slam_toolbox phát mỗi 2 s). Kho lớn cần
  đo lại.
