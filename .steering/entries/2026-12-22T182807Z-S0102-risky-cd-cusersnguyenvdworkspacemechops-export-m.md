---
id: S0102
date: 2026-12-22T18:28:07Z
kind: risky
outcome: kept
title: "cd /c/Users/NguyenVD/workspace/MechOps; export MSYS_NO_PATHCONV=1; X="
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
commit: cf9328e
evidence: "docs/evidence/ci/2026-12-22T181630Z-f3ab68f"
promoted_to: "none"
source: hook
---

# S0102 · cd /c/Users/NguyenVD/workspace/MechOps; export MSYS_NO_PATHCONV=1; X=

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
cd /c/Users/NguyenVD/workspace/MechOps; export MSYS_NO_PATHCONV=1; X="docker compose -f e2e/compose.yml --profile explore";  rm -sfv x-test x-agent x-sim x-maps x-net x-rbe x-platform x-emqx x-init x-pg >/dev/null 2>&1; docker volume rm mechops-e2e_x-state mechops-e2e_x-truth >/dev/null 2>&1; wsl -d Ubuntu-24.04 -u root -e bash -c "sync; echo 3 > /proc/sys/vm/drop_caches";  up -d --wait x-pg 2>&1 | tail -1;  run --rm -T x-init 2>&1 | tail -1;  up -d x-emqx x-platform x-rbe x-net x-maps x-sim x-agent 2>&1 | tail -1; docker rm -f demo-dash >/dev/null 2>&1; docker run -d --name demo-dash --network mechops-e2e_default -p 3000:3000 -e MECHOPS_API_URL=https://x-platform:8443 -e NODE_EXTRA_CA_CERTS=/x/ca/ca.pem -v mechops-e2e_x-state:/x:ro mechops/dashboard:demo >/dev/null && echo dash-up; sleep 20; docker logs demo-dash 2>&1 | tail -3; docker ps --format '{{.Names}} {{.Status}}' | grep -E "x-|demo"
```

## Kết luận
**kept** — Lệnh dọn stack E2E (rm service, volume x-state/x-truth) cho demo dashboard; chỉ dữ liệu E2E, dựng lại mỗi lượt

_Đóng 2026-12-22T18:50:55Z · commit `cf9328e`_

## Đã nâng thành
none
