---
id: S0078
date: 2026-12-18T19:34:14Z
kind: risky
outcome: kept
title: "cd /c/Users/NguyenVD/workspace/mechops-packages && cat tools/testtrack"
decision: ""
reversible: yes
deciders: hook
revisit: 
area: infra
plan: 
milestone: M1
test_ids: []
supersedes: []
branch: "feat/slam-e2e"
commit: 5d0fc9f
evidence: "docs/evidence/ci/2026-12-18T192936Z-8ab4547"
promoted_to: "none"
source: hook
---

# S0078 · cd /c/Users/NguyenVD/workspace/mechops-packages && cat tools/testtrack

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
cd /c/Users/NguyenVD/workspace/mechops-packages && cat tools/testtrack/pyunit.py; grep -rn -B3 -A12 "contract-4-bridge\|contract-\*\|contract-\|down -v\|--volumes" mo tools/*.sh Makefile tools/mk 2>/dev/null | head -120; grep -n "slm06\|slm29\|slm22" docs/evidence/ci/2026-12-18T032538Z-b4f26f5/raw.txt docs/evidence/ci/2026-12-18T032310Z-b4f26f5/raw.txt | head -20
```

## Kết luận
**kept** — Báo nhầm: test-auditor chạy grep chỉ đọc có chuỗi 'down -v' trong mẫu tìm; không lệnh xoá nào chạy

_Đóng 2026-12-18T19:35:13Z · commit `5d0fc9f`_

## Đã nâng thành
none
