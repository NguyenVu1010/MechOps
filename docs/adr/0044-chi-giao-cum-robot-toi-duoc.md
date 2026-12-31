# ADR-0044: Chỉ giao cụm robot đi tới được; không che ô chưa biết kề cụm được giữ
- Status: accepted
- Date: 2026-12-22
- Covers: EXP-13, EXP-02
- Supersedes: một phần ADR-0041, Decision 2 ("theo khoảng cách thẳng") và Decision 3 (che mọi ô chưa
  biết kề frontier của cụm không giao)

## Context

Gói `explore-maps` gọi một cụm frontier là một nhóm ô **trống** có ô chưa biết nằm kề. Cụm được giao
theo khoảng cách thẳng tới robot (ADR-0041).

`explore_lite` tìm frontier theo cách khác:
- Nó loang qua các ô trống, bắt đầu từ chỗ robot đứng.
- Nó gom các ô **chưa biết** nằm kề vùng vừa loang, rồi bỏ những nhóm ngắn hơn 0,5 m.

E2E explore lượt 26 (repo chính, 2026-12-22) có thêm log chẩn đoán, làm lại đúng cách tìm này trên bản
đồ riêng của từng robot. Log ghi 13 lần robot đang giữ một cụm mà không thấy frontier nào. Lần nào robot
cũng đứng yên tới khi bị cấm cụm, và bản đồ ghép không đổi trong 12,1 s.

Có hai nguyên nhân:
1. Cụm được giao không nối với chỗ robot đứng bằng ô trống, nên `explore_lite` không bao giờ thấy nó.
2. Một ô chưa biết vừa kề cụm được giữ, vừa kề một cụm bị che, đã bị che theo. Cụm được giữ vì thế mất
   luôn phần frontier đó.

## Options đã cân nhắc

| Phương án | Hỏng thế nào | Kết luận |
|---|---|---|
| Giữ nguyên, để luật cấm cụm (ADR-0042/0043) tự gỡ | Mỗi lần giao sai, robot đứng 10 s; nhiều lần cộng lại làm bản đồ đứng yên | Loại |
| Gói tự tìm frontier theo đúng cách của `explore_lite` rồi giao theo kết quả đó | Phải đổi cả `clusters`, `mask` và luật giữ cụm; phần ghép bản đồ ổn định của ADR-0041 bị xáo trộn | Loại |
| **Chỉ giao cụm có ô nằm trong vùng robot loang tới được qua ô trống; không che ô chưa biết kề cụm được giữ** | Robot ở vùng kín, không tới được cụm nào, sẽ không được giao gì cho tới khi bản đồ mở ra | **Chọn** |

## Decision

1. Mỗi vòng, với mỗi robot, gói tìm các ô trống robot đi tới được: loang 4 hướng từ ô robot đứng. Nếu
   ô đó không trống thì bắt đầu từ ô trống gần nhất, giống `explore_lite`.
2. Robot chỉ được giao, và chỉ được giữ, cụm có ít nhất một ô nằm trong vùng đó.
3. Khi che cụm không giao cho một robot, gói không che ô chưa biết nào cũng kề cụm của chính robot ấy.
4. Luật cấm khi đứng sát cụm (ADR-0043, mục 2) chỉ áp dụng khi vòng hiện tại vẫn còn một cụm cách đích
   ≤ 0,75 m. Cụm robot vừa quét xong thì không bị cấm.

## Consequences

- Mỗi vòng có thêm một lần loang lưới cho mỗi robot, dùng chung cho việc giao cụm và cho log chẩn đoán.
  Vòng chậm hơn 0,5 s sẽ được ghi log, để đo trên lưới E2E thật.
- Hai robot có thể cùng thấy một ô chưa biết nằm giữa cụm của mỗi đứa. Điều này chấp nhận được: đó vẫn
  là một frontier thật.
