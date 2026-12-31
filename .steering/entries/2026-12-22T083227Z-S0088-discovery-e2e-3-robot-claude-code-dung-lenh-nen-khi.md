---
id: S0088
date: 2026-12-22T08:32:27Z
kind: discovery
outcome: kept
title: "E2E 3 robot: Claude Code dừng lệnh nền khi RAM Windows thấp; WSL 8 GB + dropcache"
decision: ""
reversible: yes
deciders: agent
revisit: 
area: infra
plan: explore-e2e
milestone: M3
test_ids: [EXP-01]
supersedes: []
branch: "feat/slam-e2e"
commit: 11bda25
evidence: "docs/evidence/ci/2026-12-22T082117Z-11bda25"
promoted_to: "none"
source: agent
---

# S0088 · E2E 3 robot: Claude Code dừng lệnh nền khi RAM Windows thấp; WSL 8 GB + dropcache

## Vì sao đụng tới
lượt 4 bị dừng vì RAM Windows còn ~1 GB; vmmemWSL giữ 8,1 GB dù container chỉ dùng ~4 GB (page cache, autoMemoryReclaim=gradual trả chậm)

## Tin rằng
WSL 10 GB trên máy 15,8 GB để Windows quá ít khi cache WSL đầy

## Đã cân nhắc
- Founder tự chạy E2E ngoài Claude Code
- tắt tự dừng của Claude Code bằng biến môi trường — founder chọn chỉnh .wslconfig

## Đã làm
- .wslconfig: memory 10GB→8GB, autoMemoryReclaim gradual→dropcache (founder chọn; bản cũ sao lưu ở scratchpad)
- e2e.sh explore dừng container dev ba repo và emqx/postgres của suite khác sau bước build

## Bằng chứng
sau wsl --shutdown: Windows 7,6 GB trống

## Kết luận
**kept** — E2E chạy nền với run_in_background, lượt 12–31

_Đóng 2026-12-22T15:24:11Z · commit `17380d8`_

## Đã nâng thành
none
