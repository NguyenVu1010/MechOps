# ADR-0042: Robot đứng yên trên cụm frontier được giao thì cấm cụm đó với robot ấy
- Status: accepted; ngưỡng 20 s (Decision 2) superseded by ADR-0043
- Date: 2026-12-22
- Covers: EXP-13
- Supersedes: một phần ADR-0041, cột "Hỏng thế nào" của phương án C ("`explore_lite` tự đưa đích không
  tới được vào danh sách loại trừ, vòng phân công sau giao frontier khác")

## Context

ADR-0041 cho gói `explore-maps` giao mỗi cụm frontier cho một robot và giữ cụm cũ để đích không nhảy
qua lại. ADR đó tin rằng khi đích không tới được, `explore_lite` sẽ loại đích đó và lần phân công sau sẽ
giao cụm khác.

Thực tế không như vậy. E2E explore lượt 20 (repo chính, 2026-12-22): `explore_lite` đưa đích không tới
được vào danh sách loại trừ của nó rồi đứng yên. Gói không biết điều đó, vẫn giữ cụm cũ cho robot.
tb3-2 nhận cụm (-2,28; 0,90) và đứng yên tới hết phiên. Bản `kho-2` chỉ phủ 63 %.

## Options đã cân nhắc

| Phương án | Hỏng thế nào | Kết luận |
|---|---|---|
| Đọc danh sách loại trừ của `explore_lite` | `explore_lite` không phát danh sách này ra topic nào | Loại |
| Bỏ việc giữ cụm cũ | Đích nhảy qua lại giữa các cụm gần bằng nhau, robot quay đầu liên tục | Loại |
| **Theo dõi robot: giữ một cụm 20 s mà đi < 0,3 m thì cấm cụm đó với robot ấy** | Robot đứng yên vì lý do khác (Nav2 đang tính đường) có thể bị cấm oan một cụm; robot khác vẫn nhận được cụm đó | **Chọn** |

## Decision

1. Gói ghi lại, cho mỗi robot, cụm đang giữ, lúc nhận và vị trí lúc nhận.
2. Robot giữ cùng một cụm (tâm lệch ≤ 0,75 m) từ 20 s trở lên mà đi được dưới 0,3 m: cụm đó bị cấm với
   robot ấy tới hết phiên. Robot đi được từ 0,3 m trở lên thì tính lại từ đầu.
3. Lần phân công sau không giao cho robot ấy cụm nào có tâm cách cụm bị cấm ≤ 0,75 m. Robot khác vẫn
   nhận được cụm đó.
4. Robot không biết vị trí (chưa có TF, hoặc TF im quá 3 s) thì không được giao cụm và không bị xét đứng
   yên.

## Consequences

- E2E explore lượt 21: hai robot bị cấm một cụm rồi nhận cụm khác. `kho-1` phủ 0,999, `kho-2` phủ 0,997.
- Một cụm không robot nào tới được sẽ lần lượt bị cấm với từng robot, mỗi lần mất 20 s.
- Danh sách cấm chỉ nằm trong bộ nhớ của gói và xoá khi đóng phiên.
