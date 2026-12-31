---
id: S0098
date: 2026-12-22T12:30:31Z
kind: decision
outcome: kept
title: "ADR-0043: cấm cụm sớm hơn để bản đồ không đứng yên quá 10 s"
decision: "Gói explore-maps: 10 s đứng yên hoặc 3 s đứng sát cụm còn → cấm cụm; không nới EXP-02"
reversible: yes
deciders: agent
revisit: 
area: infra
plan: 
milestone: M1
test_ids: [EXP-13, EXP-02]
supersedes: []
branch: "feat/slam-e2e"
commit: 1476793
evidence: "docs/evidence/ci/2026-12-22T122716Z-1476793"
promoted_to: "ADR-0043"
source: agent
---

# S0098 · ADR-0043: cấm cụm sớm hơn để bản đồ không đứng yên quá 10 s

## Vì sao đụng tới
E2E explore lượt 23: EXP-02 đỏ 14,3 s; các lượt trước 12; 24,1; 34 s

## Tin rằng
Nới EXP-02 giấu hành vi robot đứng yên; đẩy ảnh trùng thì vướng EXP-08

## Đã cân nhắc
- <phương án khác đã nghĩ tới — và vì sao không chọn. Không có thì ghi rõ: 'không có phương án nào khác'>

## Đã làm
- <file / lệnh cụ thể>

## Bằng chứng
<quan sát đã kết luận: file:dòng, output lệnh, dòng log — không phải cảm nhận>

## Kết luận
**kept** — ADR-0043; vế 'cụm còn' thêm ở ADR-0044

_Đóng 2026-12-22T15:25:07Z · commit `17380d8`_

## Đã nâng thành
ADR-0043
