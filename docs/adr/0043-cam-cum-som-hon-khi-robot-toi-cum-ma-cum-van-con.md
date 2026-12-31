# ADR-0043: Cấm cụm sau 10 s đứng yên, hoặc sau 3 s đứng sát cụm mà cụm vẫn còn
- Status: accepted; mục 2 bổ sung điều kiện "cụm còn" by ADR-0044
- Date: 2026-12-22
- Covers: EXP-13, EXP-02
- Supersedes: một phần ADR-0042, ngưỡng 20 s ở mục Decision 2

## Context

ADR-0042 cấm một cụm với robot đã giữ nó 20 s mà đi dưới 0,3 m.

E2E explore lượt 23 (repo chính, 2026-12-22) cho thấy hai trường hợp robot đứng yên trên cụm được giao:

- `explore_lite` đã tự loại cụm đó. Nó báo "No frontiers found" và dừng hẳn, dù gói vẫn giao cụm.
- Robot tới đích ("Reached the goal"), nhưng cụm vẫn còn: các ô chưa biết nằm sau vật cản, cảm biến
  không nhìn tới.

Lúc cả ba robot cùng rơi vào một trong hai trường hợp, bản đồ ghép không đổi. Gói chỉ đẩy ảnh xem trước
khi bản đồ đổi (EXP-07), robotics-backend bỏ ảnh trùng `digest` (EXP-08). Vì vậy dashboard không nhận ảnh
mới trong 14,3 s, vượt hạn 10 s của EXP-02. Các lượt trước cũng có khoảng 12; 24,1 và 34 s.

## Options đã cân nhắc

| Phương án | Hỏng thế nào | Kết luận |
|---|---|---|
| Nới EXP-02: chỉ đòi ≤ 10 s khi bản đồ đổi | Người xem dashboard vẫn thấy bản đồ đứng yên khi robot không làm gì; test bên ngoài không phân biệt được "bản đồ không đổi" với "đường ảnh hỏng" | Loại |
| Gói đẩy ảnh ít nhất mỗi 10 s dù không đổi | robotics-backend bỏ ảnh trùng `digest` (EXP-08), phải đổi cả hợp đồng ảnh xem trước; bản đồ vẫn đứng yên | Loại |
| Đọc danh sách loại trừ của `explore_lite` | `explore_lite` không phát danh sách này | Loại |
| **Hạ ngưỡng đứng yên xuống 10 s, thêm luật đứng sát cụm (≤ 0,5 m) 3 s mà cụm còn thì cấm** | Robot dừng hơn 10 s để Nav2 tính đường có thể bị cấm oan một cụm, robot khác vẫn nhận cụm đó | **Chọn** |

## Decision

1. Robot giữ cùng một cụm 10 s mà đi dưới 0,3 m: cụm bị cấm với robot ấy. Thay cho 20 s của ADR-0042.
2. Robot đứng cách tâm cụm của nó ≤ 0,5 m liên tục 3 s mà cụm vẫn còn: cụm bị cấm với robot ấy. Rời
   khỏi 0,5 m thì tính lại.
3. Các mục còn lại của ADR-0042 giữ nguyên: cấm theo từng robot tới hết phiên, robot không biết vị trí
   không bị xét.

## Consequences

- Một cụm không tới được làm robot đứng yên tối đa 10 s thay vì 20 s.
- Robot tốc độ 0,26 m/s đi 0,3 m trong khoảng 1,2 s, nên 10 s vẫn để đủ chỗ cho Nav2 tính đường và
  quay đầu.
- Khoảng ảnh xem trước ≤ 10 s vẫn chưa được bảo đảm tuyệt đối khi cả ba robot cùng kẹt. Đo lại qua các
  lượt E2E.
