---
id: S0104
date: 2026-12-27T04:56:49Z
kind: risky
outcome: kept
title: "cd /c/Users/NguyenVD/workspace/MechOps; grep -n rm -rf tools/e2e.sh;"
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
commit: 6fe7260
evidence: "docs/evidence/ci/2026-12-22T194318Z-fde2dbf"
promoted_to: "none"
source: hook
---

# S0104 · cd /c/Users/NguyenVD/workspace/MechOps; grep -n rm -rf tools/e2e.sh;

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
cd /c/Users/NguyenVD/workspace/MechOps; grep -n "rm -rf" tools/e2e.sh; grep -n "out/explore" tools/e2e.sh | head; sed -n 285,300p e2e/compose.yml
```

## Kết luận
**kept** — Hook bắt chuỗi 'rm -rf' trong một lệnh grep/sed chỉ đọc tools/e2e.sh; không có gì bị xoá

_Đóng 2026-12-27T04:57:17Z · commit `6fe7260`_

## Đã nâng thành
none
