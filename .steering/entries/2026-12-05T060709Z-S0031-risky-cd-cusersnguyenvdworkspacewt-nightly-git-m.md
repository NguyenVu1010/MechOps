---
id: S0031
date: 2026-12-05T06:07:09Z
kind: risky
outcome: kept
title: "cd /c/Users/NguyenVD/workspace/wt-nightly; git merge --abort; cd ../me"
decision: ""
reversible: yes
deciders: hook
revisit: 
area: infra
plan: 
milestone: M1
test_ids: []
supersedes: []
branch: "catalog/m2b-m3-rbt-map-cfg-pkg"
commit: 2ff388f
evidence: "docs/evidence/ci/2026-07-14T193011Z-544e2a4"
promoted_to: "none"
source: hook
---

# S0031 · cd /c/Users/NguyenVD/workspace/wt-nightly; git merge --abort; cd ../me

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
cd /c/Users/NguyenVD/workspace/wt-nightly; git merge --abort; cd ../mechops-platform; git worktree remove --force ../wt-nightly; git stash push -u -q -m h1-fix -- server/src/db.rs server/queries/agent_lock_for_device.sql docs/test-status.json docs/test-status.md docs/evidence && git status --short | head; git checkout -q ci/nightly-giai-phong-dia && git pull -q --ff-only origin ci/nightly-giai-phong-dia; git merge -q origin/develop -m "Merge develop vào nhánh sửa nightly (catalog 70 ID)\n\nImplements: none" 2>&1 | tail -3; git log --oneline -1
```

## Kết luận
**kept** — Huỷ merge trong worktree tạm (hook commit-msg chạy trong Docker không thấy worktree), xoá worktree, stash bản sửa H1 để merge develop vào nhánh nightly của platform rồi pop lại đủ

_Đóng 2026-12-05T06:13:35Z · commit `2ff388f`_

## Đã nâng thành
none
