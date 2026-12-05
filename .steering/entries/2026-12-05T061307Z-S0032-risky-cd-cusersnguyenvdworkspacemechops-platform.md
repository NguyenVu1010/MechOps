---
id: S0032
date: 2026-12-05T06:13:07Z
kind: risky
outcome: kept
title: "cd /c/Users/NguyenVD/workspace/mechops-platform; source /tmp/dxp.sh; d"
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

# S0032 · cd /c/Users/NguyenVD/workspace/mechops-platform; source /tmp/dxp.sh; d

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
cd /c/Users/NguyenVD/workspace/mechops-platform; source /tmp/dxp.sh; dxp /w "make lint > .claude/cache/lint.log 2>&1; echo lint=\0; grep -E '^error' -A5 .claude/cache/lint.log | head"; git checkout -q -- docs/test-status.json docs/test-status.md; rm -rf docs/evidence/ci/2026-12-05T060545Z-b9c5372; git status --short
```

## Kết luận
**kept** — Bỏ tracker/evidence sinh trên cây chưa commit của platform; chạy lại trên commit sạch

_Đóng 2026-12-05T06:13:38Z · commit `2ff388f`_

## Đã nâng thành
none
