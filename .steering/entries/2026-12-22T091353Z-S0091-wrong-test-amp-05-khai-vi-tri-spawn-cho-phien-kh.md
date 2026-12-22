---
id: S0091
date: 2026-12-22T09:13:53Z
kind: wrong
outcome: kept
title: "Test AMP-05 khai vị trí spawn cho phiên kho-2: khung kho-2 lệch quãng robot đã đi"
decision: ""
reversible: yes
deciders: agent
revisit: 
area: infra
plan: explore-e2e
milestone: M3
test_ids: [AMP-05]
supersedes: []
branch: "feat/slam-e2e"
commit: d0d2a2e
evidence: "docs/evidence/ci/2026-12-22T091225Z-d0d2a2e"
promoted_to: "AMP-05"
source: agent
---

# S0091 · Test AMP-05 khai vị trí spawn cho phiên kho-2: khung kho-2 lệch quãng robot đã đi

## Vì sao đụng tới
lượt 7: EXP-01, EXP-02 xanh; AMP-05 lệch 5,1–8,7 m sau khi chọn lại kho-1

## Tin rằng
ADR-0037: vị trí xuất phát khai theo hệ toạ độ chung của tenant; sau phiên kho-1 robot không còn ở chỗ spawn, nên bản kho-2 lệch, pose cuối trên kho-2 làm initialpose sai cho kho-1

## Đã cân nhắc
- Lấy vị trí thật từ truth.jsonl: người dùng không có, không đúng luồng sản phẩm

## Đã làm
- scan() nhận vị trí xuất phát; phiên kho-2 lấy pose cuối mỗi robot báo trên kho-1, như dashboard defaultStarts

## Bằng chứng
lệch 5–9 m cỡ quãng robot đi trong 110 s quét; dashboard lib/scan.ts defaultStarts lấy pose hiện tại

## Kết luận
**kept** — AMP-05 khai vị trí đúng; xanh lượt 31

_Đóng 2026-12-22T15:24:29Z · commit `17380d8`_

## Đã nâng thành
AMP-05
