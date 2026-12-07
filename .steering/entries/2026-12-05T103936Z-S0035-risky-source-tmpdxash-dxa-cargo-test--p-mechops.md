---
id: S0035
date: 2026-12-05T10:39:36Z
kind: risky
outcome: kept
title: "source /tmp/dxa.sh; dxa cargo test -p mechops-agent --test crd_coord"
decision: ""
reversible: yes
deciders: hook
revisit: 
area: infra
plan: 
milestone: M1
test_ids: []
supersedes: []
branch: "docs/ban-giao-coord-agent-truoc"
commit: 8fb9f3f
evidence: "docs/evidence/ci/2026-07-14T193011Z-544e2a4"
promoted_to: "none"
source: hook
---

# S0035 · source /tmp/dxa.sh; dxa cargo test -p mechops-agent --test crd_coord 

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
source /tmp/dxa.sh; dxa "cargo test -p mechops-agent --test crd_coord 2>&1 | tail -20; rm -rf /tmp/audit && mkdir -p /tmp/audit && cp -r /w/. /tmp/audit/ 2>/dev/null; cd /tmp/audit && sed -i 's/        if self.recent_set.contains(id) {/        if false \&\& self.recent_set.contains(id) {/' agent/src/coord.rs && grep -n 'if false' agent/src/coord.rs && cargo test -p mechops-agent --test crd_coord 2>&1 | grep -E '^test |panicked|result'" 
```

## Kết luận
**kept** — bản sao tạm trong container /tmp cho kiểm đột biến của test-auditor

_Đóng 2026-12-05T10:53:32Z · commit `8fb9f3f`_

## Đã nâng thành
none
