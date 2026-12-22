---
id: S0096
date: 2026-12-22T12:09:28Z
kind: decision
outcome: kept
title: "ADR-0042: cấm cụm frontier khi robot đứng yên 20 s"
decision: "Gói explore-maps cấm cụm với robot giữ nó 20 s mà đi < 0,3 m; robot không biết vị trí không được giao"
reversible: yes
deciders: agent
revisit: 
area: infra
plan: 
milestone: M1
test_ids: [EXP-13]
supersedes: []
branch: "feat/slam-e2e"
commit: d0907b6
evidence: "docs/evidence/ci/2026-12-22T120454Z-938033e"
promoted_to: "ADR-0042"
source: agent
---

# S0096 · ADR-0042: cấm cụm frontier khi robot đứng yên 20 s

## Vì sao đụng tới
E2E explore lượt 20: kho-2 phủ 63 %, robot đứng yên trên cụm không tới được; spec-guardian packages chỉ ra ADR-0041 chưa ghi cơ chế này

## Tin rằng
explore_lite không phát danh sách loại trừ; bỏ giữ cụm thì đích nhảy qua lại

## Đã cân nhắc
- <phương án khác đã nghĩ tới — và vì sao không chọn. Không có thì ghi rõ: 'không có phương án nào khác'>

## Đã làm
- <file / lệnh cụ thể>

## Bằng chứng
<quan sát đã kết luận: file:dòng, output lệnh, dòng log — không phải cảm nhận>

## Kết luận
**kept** — ADR-0042, ngưỡng thay bởi ADR-0043

_Đóng 2026-12-22T15:24:58Z · commit `17380d8`_

## Đã nâng thành
ADR-0042
