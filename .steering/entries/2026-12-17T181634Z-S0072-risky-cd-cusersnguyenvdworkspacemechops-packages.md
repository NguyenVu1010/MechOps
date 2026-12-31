---
id: S0072
date: 2026-12-17T18:16:34Z
kind: risky
outcome: kept
title: "cd /c/Users/NguyenVD/workspace/mechops-packages; sed -i '/Keep retryin"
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
commit: e2e1d18
evidence: "docs/evidence/ci/2026-12-17T152100Z-548671a"
promoted_to: "SLM-29"
source: hook
---

# S0072 · cd /c/Users/NguyenVD/workspace/mechops-packages; sed -i '/Keep retryin

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
cd /c/Users/NguyenVD/workspace/mechops-packages; sed -i '/Keep retrying: the edge may start later/d' packages/slam-mapping/config/robot-bridge.json5; sed -i 's|^# The base is pinned per architecture|# The robot config retries the edge forever (connect.timeout_ms -1, exit_on_failure false): the\n# edge may start later or the link may drop (SLM-05), the bridge must not exit.\n# The base is pinned per architecture|' packages/slam-mapping/components/bridge/Dockerfile; F=packages/slam-mapping/test/compose.yml; MSYS_NO_PATHCONV=1 docker compose -f  down -v --remove-orphans >/dev/null 2>&1; MSYS_NO_PATHCONV=1 timeout 590 docker compose -f  run --rm --build -T contract-4-bridge </dev/null > /b29.txt 2>&1; echo rc=0; grep -E "^test |pyunit:|Error|Assert" /b29.txt | head; MSYS_NO_PATHCONV=1 docker compose -f  logs --no-color bridge-edge bridge-robot bridge-rogue 2>&1 | grep -E "WARN|ERROR" | cut -c1-250 | tail -8
```

## Kết luận
**kept** — docker compose down -v chỉ gỡ container và volume tạm của service test slam-mapping (bridge-certs, bridge-out, contract-out) — dữ liệu test sinh lại mỗi lần chạy

_Đóng 2026-12-17T18:18:50Z · commit `e2e1d18`_

## Đã nâng thành
SLM-29
