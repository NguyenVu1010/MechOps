---
id: S0089
date: 2026-12-22T08:56:49Z
kind: wrong
outcome: kept
title: "Test E2E explore đọc sai platform: mapId riêng, map.robot là applied; p90 không phải tiêu chí"
decision: ""
reversible: yes
deciders: agent
revisit: 
area: infra
plan: explore-e2e
milestone: M3
test_ids: [EXP-01, AMP-05]
supersedes: []
branch: "feat/slam-e2e"
commit: 55ac701
evidence: "docs/evidence/ci/2026-12-22T084347Z-55ac701"
promoted_to: "EXP-01"
source: agent
---

# S0089 · Test E2E explore đọc sai platform: mapId riêng, map.robot là applied; p90 không phải tiêu chí

## Vì sao đụng tới
lượt 5: platform đã lưu kho-1 và 3 robot đã nạp nó, nhưng test báo không có bản sao và hết 240 s chờ

## Tin rằng
platform đặt mapId riêng (map-…), id bên robotics-backend ở coordMapId; events.yaml của robotics-backend báo map.robot result applied/failed, test chờ done; p90 ≤ 0,15 do tôi thêm, clarify 8 chỉ ghi p90

## Đã cân nhắc
- none

## Đã làm
- platform_map so theo coordMapId
- chờ applied
- p90 chỉ eprintln

## Bằng chứng
GET /v1/maps trả coordMapId kho-1; log probe: đã nạp bản đồ, định vị bằng AMCL cho tb3-1..3 lúc 08:38:44–46

## Kết luận
**kept** — Test đọc mapId đúng; EXP-01 xanh liên tục

_Đóng 2026-12-22T15:24:17Z · commit `17380d8`_

## Đã nâng thành
EXP-01
