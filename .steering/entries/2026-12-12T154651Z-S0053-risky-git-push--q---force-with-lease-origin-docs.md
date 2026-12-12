---
id: S0053
date: 2026-12-12T15:46:51Z
kind: risky
outcome: kept
title: "git push -q --force-with-lease origin docs/catalog-pln02 2>&1 | grep -"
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
commit: a544ffc
evidence: "docs/evidence/ci/2026-07-14T193011Z-544e2a4"
promoted_to: "none"
source: hook
---

# S0053 · git push -q --force-with-lease origin docs/catalog-pln02 2>&1 | grep -

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
git push -q --force-with-lease origin docs/catalog-pln02 2>&1 | grep -v "^remote" | tail -1; gh pr view 57 --json mergeable -q .mergeable
```

## Kết luận
**kept** — force-with-lease nhánh PR #57 của chính mình sau rebase; không đè thay đổi người khác

_Đóng 2026-12-12T15:47:01Z · commit `a544ffc`_

## Đã nâng thành
none
