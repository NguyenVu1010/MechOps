---
id: S0034
date: 2026-12-05T10:31:03Z
kind: risky
outcome: kept
title: "source /tmp/dxa.sh; dxa 'rm -rf /tmp/mut && mkdir /tmp/mut && cp -r /w"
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
commit: 8300805
evidence: "docs/evidence/ci/2026-07-14T193011Z-544e2a4"
promoted_to: "none"
source: hook
---

# S0034 · source /tmp/dxa.sh; dxa 'rm -rf /tmp/mut && mkdir /tmp/mut && cp -r /w

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
source /tmp/dxa.sh; dxa 'rm -rf /tmp/mut && mkdir /tmp/mut && cp -r /w/Cargo.toml /w/Cargo.lock /w/agent /w/protocol /w/specs /tmp/mut/ 2>/dev/null; ls /w; grep -n "members" -A8 /w/Cargo.toml'
```

## Kết luận
**kept** — bản sao tạm trong container cho kiểm đột biến của test-auditor

_Đóng 2026-12-05T10:37:12Z · commit `8300805`_

## Đã nâng thành
none
