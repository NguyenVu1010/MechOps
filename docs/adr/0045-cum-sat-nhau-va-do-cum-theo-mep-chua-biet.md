# ADR-0045: Không giao hai cụm sát nhau cho hai robot; đo độ dài cụm theo mép chưa biết
- Status: accepted
- Date: 2026-12-22
- Covers: EXP-13, EXP-02, AMP-05
- Supersedes: một phần ADR-0041. Thay cách đo độ dài cụm, và thêm một luật vào bước giao

## Context

Đây là kết quả E2E explore lượt 29 (repo chính, 2026-12-22).

Thứ nhất, tb3-3 được giao cụm (1,18; 1,48) trong lúc tb3-1 đang giữ cụm (1,45; 1,73). Hai cụm cách nhau
0,36 m. Hai robot cùng đi vào một góc, va nhau và kẹt 60 s. SLAM của tb3-3 trôi 1,0 m. Vì thế AMP-05 đỏ,
EXP-02 đỏ ở phần vị trí, và bản đồ kho-2 lệch tường p90 0,69 m. ADR-0041 chỉ cấm hai robot cùng một cụm,
không cấm hai cụm sát nhau.

Thứ hai, log chẩn đoán ghi 12 lần robot giữ một cụm mà `explore_lite` không thấy frontier nào.
- Gói đo độ dài cụm bằng số ô **trống**. `explore_lite` đo bằng số ô **chưa biết** kề vùng trống.
- Một ô chưa biết kề tối đa 4 ô trống. Vì vậy một lỗ chưa biết nhỏ giữa vùng đã quét có thể là cụm 0,6 m
  với gói, nhưng chỉ 0,25 m với `explore_lite`. `explore_lite` bỏ qua lỗ đó, robot đứng yên chờ bị cấm.

## Options đã cân nhắc

| Phương án | Hỏng thế nào | Kết luận |
|---|---|---|
| Để Nav2 tự tránh robot kia | Lượt 19 và lượt 29: hai robot vẫn đẩy nhau hàng chục giây khi cùng nhắm một góc | Loại |
| Che vùng quanh robot khác trên bản đồ riêng | Đổi chỗ đứng của vật cản trên bản đồ Nav2 không dùng; robot vẫn chọn đích trong góc đó | Loại |
| **Cụm cách cụm đã giao cho robot khác ≤ 1 m thì không giao; độ dài cụm = số ô chưa biết kề cụm × độ phân giải** | Hai frontier thật cách nhau dưới 1 m chỉ một robot làm; robot kia nhận cụm khác hoặc chờ | **Chọn** |

## Decision

1. Độ dài một cụm bằng số ô chưa biết kề cụm (4 hướng) nhân độ phân giải. Cụm ngắn hơn 0,5 m thì bỏ, giống
   `min_frontier_size` của `explore_lite`.
2. Khi giao, kể cả lúc giữ cụm cũ, robot không nhận cụm nào có tâm cách tâm cụm đã giao cho robot khác
   ≤ 1,0 m.

## Consequences

- Robot không còn được giao những lỗ nhỏ mà `explore_lite` không thấy.
- Ở góc có nhiều frontier sát nhau, chỉ một robot vào; robot thứ hai đi nơi khác.
- Robot dư, không còn cụm nào cách xa đủ 1 m, sẽ không có cụm. Cùng hệ quả với robot dư trong ADR-0041.
