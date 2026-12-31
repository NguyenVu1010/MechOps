---
id: S0101
date: 2026-12-22T15:16:54Z
kind: wrong
outcome: kept
title: "Trả slam_toolbox về 0,2 m / 0,2 rad: ngưỡng 0,1 nghi làm SLAM khớp vòng sai"
decision: ""
reversible: yes
deciders: agent
revisit: 
area: infra
plan: 
milestone: M1
test_ids: [EXP-02, AMP-05]
supersedes: []
branch: "feat/slam-e2e"
commit: 98259bc
evidence: "docs/evidence/ci/2026-12-22T151604Z-98259bc"
promoted_to: "none"
source: agent
---

# S0101 · Trả slam_toolbox về 0,2 m / 0,2 rad: ngưỡng 0,1 nghi làm SLAM khớp vòng sai

## Vì sao đụng tới
E2E explore lượt 30: SLAM tb3-2 trôi 2,9 m trong kho-1 không có va chạm; lượt 29 trôi 1,0 m

## Tin rằng
Hạ ngưỡng ở 74892f5 để robot đứng sát frontier vẫn có scan mới (EXP-02 cũ). Nhiều scan hơn → slam_toolbox thử khớp vòng nhiều hơn trong kho lặp hình; lượt 20–27 với 0,2 hầu hết lệch ≤ 0,3 m. EXP-02 nay đo độ trễ (S0099) nên không cần nữa

## Đã cân nhắc
- <phương án khác đã nghĩ tới — và vì sao không chọn. Không có thì ghi rõ: 'không có phương án nào khác'>

## Đã làm
- e2e/explore-sim/tune_params.py: minimum_travel_distance/heading 0,1 → 0,2

## Bằng chứng
<quan sát đã kết luận: file:dòng, output lệnh, dòng log — không phải cảm nhận>

## Kết luận
**kept** — Trả 0,2 m / 0,2 rad; lượt 31 lệch ≤ 0,12 m

_Đóng 2026-12-22T15:25:26Z · commit `17380d8`_

## Đã nâng thành
none
