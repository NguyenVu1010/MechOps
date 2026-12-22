---
id: S0054
date: 2026-12-13T07:12:55Z
kind: risky
outcome: kept
title: "MSYS_NO_PATHCONV=1 wsl -e bash -lc cd /mnt/c/Users/NguyenVD/workspace"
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
commit: 59e417b
evidence: "docs/evidence/ci/2026-07-14T193011Z-544e2a4"
promoted_to: "none"
source: hook
---

# S0054 · MSYS_NO_PATHCONV=1 wsl -e bash -lc cd /mnt/c/Users/NguyenVD/workspace

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
MSYS_NO_PATHCONV=1 wsl -e bash -lc "cd /mnt/c/Users/NguyenVD/workspace/mechops-robotics-backend && docker compose -f docker-compose.dev.yml --profile it exec -T postgres psql -U \ -d \ -c \\"DROP TABLE IF EXISTS coord_package_type, coord_package, coord_package_type_schema; DELETE FROM _sqlx_migrations WHERE version = 20261220120000;\\"" 2>&1 | tail -3
```

## Kết luận
**kept** — Lệnh WSL cũ, đã chạy xong, không để lại thay đổi

_Đóng 2026-12-22T15:23:38Z · commit `17380d8`_

## Đã nâng thành
none
