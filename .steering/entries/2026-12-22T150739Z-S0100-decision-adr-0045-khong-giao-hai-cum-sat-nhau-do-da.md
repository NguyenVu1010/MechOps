---
id: S0100
date: 2026-12-22T15:07:39Z
kind: decision
outcome: kept
title: "ADR-0045: không giao hai cụm sát nhau; độ dài cụm theo mép chưa biết"
decision: "Gói explore-maps: cụm cách cụm của robot khác ≤ 1 m không giao; độ dài cụm = ô chưa biết kề cụm"
reversible: yes
deciders: agent
revisit: 
area: infra
plan: 
milestone: M1
test_ids: [EXP-13, AMP-05]
supersedes: []
branch: "feat/slam-e2e"
commit: c3e71e0
evidence: "docs/evidence/ci/2026-12-22T150405Z-c3e71e0"
promoted_to: "ADR-0045"
source: agent
---

# S0100 · ADR-0045: không giao hai cụm sát nhau; độ dài cụm theo mép chưa biết

## Vì sao đụng tới
E2E explore lượt 29: va chạm tb3-1/tb3-3, SLAM trôi 1,0 m

## Tin rằng
Xem ADR-0045

## Đã cân nhắc
- <phương án khác đã nghĩ tới — và vì sao không chọn. Không có thì ghi rõ: 'không có phương án nào khác'>

## Đã làm
- <file / lệnh cụ thể>

## Bằng chứng
<quan sát đã kết luận: file:dòng, output lệnh, dòng log — không phải cảm nhận>

## Kết luận
**kept** — ADR-0045; lượt 31 không còn va chạm, cả ba xanh

_Đóng 2026-12-22T15:25:20Z · commit `17380d8`_

## Đã nâng thành
ADR-0045
