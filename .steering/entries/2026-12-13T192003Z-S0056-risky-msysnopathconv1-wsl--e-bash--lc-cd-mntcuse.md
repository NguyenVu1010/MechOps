---
id: S0056
date: 2026-12-13T19:20:03Z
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
branch: "fix/commit-msg-tien-to-tu-catalog"
commit: 1ba2155
evidence: "docs/evidence/ci/2026-07-14T193011Z-544e2a4"
promoted_to: "none"
source: hook
---

# S0056 · MSYS_NO_PATHCONV=1 wsl -e bash -lc cd /mnt/c/Users/NguyenVD/workspace

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
MSYS_NO_PATHCONV=1 wsl -e bash -lc "cd /mnt/c/Users/NguyenVD/workspace/mechops-robotics-backend && docker compose -f docker-compose.dev.yml --profile it up -d --wait postgres emqx >/dev/null 2>&1; docker compose -f docker-compose.dev.yml exec -T postgres psql -U rbe -d rbe -c 'DROP TABLE IF EXISTS coord_slot; DELETE FROM _sqlx_migrations WHERE version = 20261221120000;'" 2>&1 | tail -3; MSYS_NO_PATHCONV=1 timeout 595 wsl -e bash /mnt/c/Users/NguyenVD/workspace/mechops-robotics-backend/.claude/cache/w.sh .claude/cache/two.sh ext12_slot_da_co_chu ext17_thieu_allocation ext18_thieu_traffic ext43_nhom_p_tren_goi | grep -E "^test |panicked|assert|left|right|^error|error\[|\.rs:[0-9]+" | head -30
```

## Kết luận
**kept** — Lệnh WSL cũ, đã chạy xong, không để lại thay đổi

_Đóng 2026-12-22T15:23:48Z · commit `17380d8`_

## Đã nâng thành
none
