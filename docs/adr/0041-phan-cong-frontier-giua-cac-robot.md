# ADR-0041: Gói explore-maps phân công frontier cho từng robot, explore_lite chỉ thấy phần của mình
- Status: accepted; cột "Hỏng thế nào" của phương án C superseded by ADR-0042; Decision 2–3 superseded một phần by ADR-0044; đo độ dài cụm và luật cụm sát nhau theo ADR-0045
- Date: 2026-12-22
- Covers: EXP-13, EXP-01, EXP-02, AMP-05
- Supersedes: một phần ADR-0037 mục Decision ("`explore_lite` của mỗi robot đọc `/map_merged`, nên hai
  robot không khám phá lại cùng một chỗ")

## Context

ADR-0037 cho mọi robot đọc chung `/map_merged` và tin rằng như vậy các robot sẽ không khám phá trùng
chỗ. Bản đồ chung chỉ giúp robot biết chỗ nào đã quét. Mỗi `explore_lite` vẫn tự chọn frontier gần
mình nhất và không biết robot khác đang nhắm đâu.

E2E explore 3 robot (repo chính, 2026-12-22, lượt 13–19):

- Lượt 18: khi mở phiên `kho-2`, tb3-1 và tb3-2 ở trong vòng 0,32 m của nhau suốt 93 s. Hai robot cùng
  chạy tới một frontier rồi đứng cạnh nhau. Vị trí do SLAM ước lượng trôi tới 0,45 m, AMP-05 đỏ.
- Lượt 19: trong phiên `kho-1`, tb3-1 và tb3-2 sát nhau 50 s. tb3-2 lệch 0,34 m, EXP-02 đỏ.
- Mỗi lượt thường có một test đỏ chỉ vì robot va nhau: trượt bánh, che laser của nhau, SLAM trôi.

Founder chọn sửa tận gốc bằng phân công frontier (2026-12-22).

## Options đã cân nhắc

| Phương án | Hỏng thế nào | Chi phí vận hành | Khoá vào gì | Kết luận |
|---|---|---|---|---|
| A. OSS cho nhiều robot (`rrt_exploration` có bộ phân công) | Bản gốc chạy trên ROS 1; các bản port ROS 2 bỏ dở, thay cả cách dẫn đường | Cao: tự giữ một bản fork | Mã ngoài không ai bảo trì | Loại |
| B. Bản đồ riêng cho từng robot, vùng quanh robot khác coi như đã biết | Robot đứng dồn thì cả nhóm mất frontier gần, vẫn có thể cùng chạy tới một frontier xa | Thấp | Không | Loại: không chặn được đúng lỗi đã đo |
| **C. Gói phân công frontier, che frontier của robot khác trong bản đồ riêng của từng robot; `explore_lite` vẫn chọn đích và dẫn đường** | Phân công theo khoảng cách thẳng có thể giao đích bị tường chắn; `explore_lite` tự đưa đích không tới được vào danh sách loại trừ, vòng phân công sau giao frontier khác | Thấp: một module Python thuần trong gói, có unit test | Robot cấu hình `explore_lite` đọc topic riêng | **Chọn** |
| D. Gói tự phân công và tự gửi đích Nav2, bỏ `explore_lite` | Phải viết lại danh sách loại trừ và kiểm tra tiến độ của `explore_lite`; vai trò `explore/resume` của probe (EXP-06) đổi theo | Cao hơn | Gói gọi action Nav2 | Để dành nếu C chưa đủ |

## Decision

1. Gói `explore-maps` tìm frontier trên bản đồ ghép của phiên.
   - Frontier là ô trống có ít nhất một ô kề (4 hướng) chưa biết.
   - Các ô frontier kề nhau (8 hướng) gộp thành một cụm. Bỏ cụm ngắn hơn 0,5 m, bằng
     `min_frontier_size` của `explore_lite`.
2. Mỗi lần ghép, gói giao cụm cho robot.
   - Vị trí robot trong khung phiên = neo của robot (ADR-0040) ∘ `map → odom` ∘ `odom → base`.
   - Giao tham lam theo khoảng cách thẳng từ robot tới tâm cụm, ngắn trước. Mỗi robot nhận tối đa
     một cụm, mỗi cụm thuộc tối đa một robot.
   - Robot giữ cụm cũ nếu vẫn còn một cụm có tâm cách tâm cũ ≤ 0,75 m và chưa ai nhận, để đích không
     nhảy qua lại.
   - Robot nhiều hơn số cụm thì robot dư không nhận cụm nào.
3. Mỗi robot nhận bản đồ riêng `/<ns>/explore_map`, cùng khung, QoS và chu kỳ với `/map_merged`.
   - Ô chưa biết kề frontier của các cụm không giao cho robot đó được ghi là có vật cản. Nhờ vậy
     `explore_lite` của robot đó không thấy các cụm ấy.
   - Robot không có cụm nào thì thấy "No frontiers" và dừng. Probe gửi lại `explore/resume` mỗi 5 s
     (S0034 của agent), nên robot đó chạy lại khi có cụm cho nó.
4. `/map_merged` giữ nguyên: dùng cho ảnh xem trước và bản cuối của phiên.
5. Robot cấu hình `explore_lite` với `costmap_topic` = `/<ns>/explore_map`. Sim của E2E đổi theo. Với
   robot thật, đây là một dòng cấu hình của gói trên robot.
6. Không thêm thư viện. Không đổi `specs/`.

## Consequences

- Hai robot không còn cùng nhắm một cụm frontier. Robot vẫn có thể đi ngang qua nhau trên đường tới
  đích; Nav2 tránh nhau bằng laser như trước.
- Khi chỉ còn ít cụm, robot dư đứng chờ thay vì chen vào. Việc quét có thể chậm hơn một chút ở cuối
  phiên.
- Gói phải theo dõi `map → odom` và `odom → base` của từng robot suốt phiên, không chỉ lúc đặt neo.
- Bản đồ riêng của từng robot không phải bản đồ thật: ô "có vật cản" ở đó chỉ để che frontier. Không
  module nào khác được đọc `/<ns>/explore_map`.
- Nếu C vẫn để robot va nhau nhiều, phương án D là bước tiếp theo, kèm ADR mới.
