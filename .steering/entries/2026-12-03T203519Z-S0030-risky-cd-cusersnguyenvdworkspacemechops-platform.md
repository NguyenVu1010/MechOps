---
id: S0030
date: 2026-12-03T20:35:19Z
kind: risky
outcome: kept
title: "cd /c/Users/NguyenVD/workspace/mechops-platform; gh pr merge 7 --squas"
decision: ""
reversible: yes
deciders: hook
revisit: 
area: infra
plan: 
milestone: M1
test_ids: []
supersedes: []
branch: "develop"
commit: 704450c
evidence: "docs/evidence/ci/2026-07-14T193011Z-544e2a4"
promoted_to: "none"
source: hook
---

# S0030 · cd /c/Users/NguyenVD/workspace/mechops-platform; gh pr merge 7 --squas

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
cd /c/Users/NguyenVD/workspace/mechops-platform; gh pr merge 7 --squash 2>&1 | tail -1; git fetch -q origin; git stash push -u -q -m ui && git rebase -q --onto origin/develop feat/m2-dashboard-api 2>&1 | tail -2; git stash pop -q 2>&1 | tail -3; git log --oneline -3; git status -s | wc -l; git push -q origin --delete feat/m2-dashboard-api 2>&1 | tail -1
```

## Kết luận
**kept** — Rebase feat/m2-dashboard-ui lên develop sau khi PR #7 squash-merge

_Đóng 2026-12-03T20:35:39Z · commit `704450c`_

## Đã nâng thành
none
