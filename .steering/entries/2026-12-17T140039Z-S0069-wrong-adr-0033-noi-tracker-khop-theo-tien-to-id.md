---
id: S0069
date: 2026-12-17T14:00:39Z
kind: wrong
outcome: kept
title: "ADR-0033 nói tracker khớp theo tiền tố ID — sai ở mechops-agent"
decision: ""
reversible: yes
deciders: agent
revisit: 
area: flow
plan: 
milestone: M1
test_ids: []
supersedes: []
branch: "feat/ban-do-slam"
commit: 3609a58
evidence: "docs/evidence/ci/2026-12-15T185722Z-2f7b39f"
promoted_to: "none"
source: agent
---

# S0069 · ADR-0033 nói tracker khớp theo tiền tố ID — sai ở mechops-agent

## Vì sao đụng tới
Đổi tên test sang tiếng Anh ở mechops-agent (nhánh chore/english-identifiers)

## Tin rằng
track.py của mechops-agent có expected_tests() so tên test đầy đủ với dòng Tên test trong testcases.md của plan; plan đã freeze giữ tên cũ nên 34 ID sẽ tụt về pending nếu chỉ đổi tên

## Đã cân nhắc
- Sửa testcases.md của plan đã freeze: cấm
- Giữ tên cũ cho test của plan đã freeze: trái quyết định đổi toàn bộ

## Đã làm
- mechops-agent thêm tools/testtrack/renamed-tests.tsv (76 dòng cũ → mới), track.py quy tên cũ về tên mới khi đọc; 34 ID khai trong plan đều trỏ tới hàm có thật. Bốn repo còn lại không có expected_tests() nên câu trong ADR-0033 đúng cho chúng

## Bằng chứng
grep 'def expected_tests' ở năm repo: chỉ mechops-agent có; tracker mechops-agent 34 pass trước, 35 pass sau (thêm OTA-19), không mất ID

## Kết luận
**kept** — Đã xử lý bằng bảng bí danh ở mechops-agent; repo khác không cần

_Đóng 2026-12-17T14:00:44Z · commit `3609a58`_

## Đã nâng thành
none
