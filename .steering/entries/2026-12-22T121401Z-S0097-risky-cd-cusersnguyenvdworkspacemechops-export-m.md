---
id: S0097
date: 2026-12-22T12:14:01Z
kind: risky
outcome: kept
title: "cd /c/Users/NguyenVD/workspace/MechOps; export MSYS_NO_PATHCONV=1; doc"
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
commit: f860568
evidence: "docs/evidence/ci/2026-12-22T121239Z-f860568"
promoted_to: "none"
source: hook
---

# S0097 · cd /c/Users/NguyenVD/workspace/MechOps; export MSYS_NO_PATHCONV=1; doc

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
cd /c/Users/NguyenVD/workspace/MechOps; export MSYS_NO_PATHCONV=1; docker rm -f expsim >/dev/null; docker volume rm expsim-truth >/dev/null; rm -f e2e/out/amcl_exp.sh; git status --short | head; grep -o '"evidence": "docs/evidence/ci/[^/]*' docs/test-status.json | sort | uniq -c | sort -rn | head -3; grep -n "AMP-05\|EXP-01\|EXP-02" docs/test-status.md | head -5
```

## Kết luận
**kept** — Xoá container/volume thí nghiệm AMCL tự dựng (expsim), không chạm dữ liệu dự án

_Đóng 2026-12-22T12:14:13Z · commit `f860568`_

## Đã nâng thành
none
