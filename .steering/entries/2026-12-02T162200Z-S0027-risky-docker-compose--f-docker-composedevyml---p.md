---
id: S0027
date: 2026-12-02T16:22:00Z
kind: risky
outcome: kept
title: "docker compose -f docker-compose.dev.yml --profile it rm -sfv postgres"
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
commit: 2913a02
evidence: "docs/evidence/ci/2026-07-14T193011Z-544e2a4"
promoted_to: "PRV-01"
source: hook
---

# S0027 · docker compose -f docker-compose.dev.yml --profile it rm -sfv postgres

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
docker compose -f docker-compose.dev.yml --profile it rm -sfv postgres emqx >/dev/null 2>&1; ./mo test-integration 2>&1 | grep -E "PRV-01" ; git checkout -q docs/; git clean -fdq docs/evidence 2>/dev/null; true
```

## Kết luận
**kept** — git checkout docs/ + git clean docs/evidence trong mechops-platform: bỏ tracker/evidence của lần chạy đỏ có chủ đích (chứng minh PRV-01 đỏ) trước khi sửa

_Đóng 2026-12-02T16:23:35Z · commit `2913a02`_

## Đã nâng thành
PRV-01
