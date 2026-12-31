---
id: S0064
date: 2026-12-16T15:35:56Z
kind: risky
outcome: kept
title: "cd /c/Users/NguyenVD/workspace/mechops-platform && docker compose -f d"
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

# S0064 · cd /c/Users/NguyenVD/workspace/mechops-platform && docker compose -f d

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
cd /c/Users/NguyenVD/workspace/mechops-platform && docker compose -f docker-compose.dev.yml exec -T dev bash -c 'cargo clean -p mechops-protocol 2>&1 | tail -1; cargo clean -p mechops-server 2>&1 | tail -1; rm -rf /cache/target/debug/incremental'
```

## Kết luận
**kept** — Lệnh cũ trong repo platform, đã xong

_Đóng 2026-12-22T15:23:54Z · commit `17380d8`_

## Đã nâng thành
none
