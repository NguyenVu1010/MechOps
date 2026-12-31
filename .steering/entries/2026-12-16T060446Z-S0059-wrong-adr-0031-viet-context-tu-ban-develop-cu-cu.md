---
id: S0059
date: 2026-12-16T06:04:46Z
kind: wrong
outcome: kept
title: "ADR-0031 viết Context từ bản develop cũ của platform ở máy"
decision: "Sửa Context và bảng hợp đồng của ADR-0031 trước khi đẩy (chưa push, chưa ai đọc). Quy tắc: khảo sát repo đội luôn từ origin/<nhánh> sau git fetch."
reversible: yes
deciders: agent
revisit: 
area: infra
plan: 
milestone: M1
test_ids: [EXT-44]
supersedes: []
branch: "feat/v2-e2e-buoc2"
commit: dd00f1f
evidence: "docs/evidence/ci/2026-12-15T185722Z-2f7b39f"
promoted_to: "none"
source: agent
---

# S0059 · ADR-0031 viết Context từ bản develop cũ của platform ở máy

## Vì sao đụng tới
Khảo sát bước 2 trên nhánh develop ở máy của mechops-platform, chưa fetch (sau origin 2026-12-10 → 12-13).

## Tin rằng
Tưởng platform chưa có Kho gói và events.yaml; thật ra PR #42-44 đã làm APP-01,02,03,05,07, WEB-0005/0007, package-manifest.schema.json.

## Đã cân nhắc
- Viết ADR mới supersede: ADR chưa rời máy, chưa ai dựa vào

## Đã làm
- docs/adr/0031: Context, bảng hợp đồng, đợt 5a-5c

## Bằng chứng
git log origin/develop của platform: 1acd6a9 (PR #42 m3b-kho-goi), b642377 (PR #44)

## Kết luận
**kept** — ADR-0031 đã sửa theo origin/develop của platform

_Đóng 2026-12-16T06:04:54Z · commit `dd00f1f`_

## Đã nâng thành
none
