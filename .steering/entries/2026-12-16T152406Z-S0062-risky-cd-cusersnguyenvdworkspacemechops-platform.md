---
id: S0062
date: 2026-12-16T15:24:06Z
kind: risky
outcome: kept
title: "cd /c/Users/NguyenVD/workspace/mechops-platform && t=/tmp/tmp.qHIgpvzJrC && g"
decision: ""
reversible: yes
deciders: hook
revisit: 
area: infra
plan: 
milestone: M1
test_ids: []
supersedes: []
branch: "feat/v2-e2e-buoc2"
commit: c076130
evidence: "docs/evidence/ci/2026-12-15T185722Z-2f7b39f"
promoted_to: "none"
source: hook
---

# S0062 · cd /c/Users/NguyenVD/workspace/mechops-platform && t=/tmp/tmp.qHIgpvzJrC && g

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
cd /c/Users/NguyenVD/workspace/mechops-platform && t=/tmp/tmp.aQYCxG2XCL && git -C ../mechops-agent archive spec-v0.5.0 specs | tar -x -C  && diff -r /specs specs | head; rm -rf ; for f in server/src/*.rs server/tests/*.rs; do tail -c1 "" | od -c | grep -q '\\n' || echo "no-newline "; done; git diff --stat .steering/
```

## Kết luận
**kept** — Agent platform xoá thư mục tạm /tmp/tmp.* sau khi so specs/ với spec-v0.5.0; không đụng dữ liệu repo

_Đóng 2026-12-16T15:52:08Z · commit `428d9c5`_

## Đã nâng thành
none
