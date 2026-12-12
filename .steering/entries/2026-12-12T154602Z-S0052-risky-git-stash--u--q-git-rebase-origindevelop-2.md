---
id: S0052
date: 2026-12-12T15:46:02Z
kind: risky
outcome: kept
title: "git stash -u -q && git rebase origin/develop 2>&1 | tail -3; git diff"
decision: ""
reversible: yes
deciders: hook
revisit: 
area: infra
plan: 
milestone: M1
test_ids: []
supersedes: []
branch: "docs/catalog-pln02"
commit: 70d68d3
evidence: "docs/evidence/ci/2026-07-14T193011Z-544e2a4"
promoted_to: "none"
source: hook
---

# S0052 · git stash -u -q && git rebase origin/develop 2>&1 | tail -3; git diff 

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
git stash -u -q && git rebase origin/develop 2>&1 | tail -3; git diff --name-only --diff-filter=U
```

## Kết luận
**kept** — rebase xong; xung đột dev-flow.html giải bằng bản develop + catalog-count 170 (159 + 11 ID của platform #51)

_Đóng 2026-12-12T15:46:38Z · commit `6296af1`_

## Đã nâng thành
none
