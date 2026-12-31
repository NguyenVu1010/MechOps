---
id: S0076
date: 2026-12-17T19:27:43Z
kind: risky
outcome: kept
title: "cd /c/Users/NguyenVD/workspace/MechOps; M=(docker compose -f e2e/compo"
decision: ""
reversible: yes
deciders: hook
revisit: 
area: infra
plan: slam-e2e-headless
milestone: M3
test_ids: []
supersedes: []
branch: "feat/slam-e2e"
commit: cc02cf9
evidence: "docs/evidence/ci/2026-12-17T152100Z-548671a"
promoted_to: "SLM-30"
source: hook
---

# S0076 · cd /c/Users/NguyenVD/workspace/MechOps; M=(docker compose -f e2e/compo

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
cd /c/Users/NguyenVD/workspace/MechOps; M=(docker compose -f e2e/compose.yml --profile map); MSYS_NO_PATHCONV=1 "" rm -sfv map-test map-robot-ros map-robot map-mapper map-slam map-kernel map-edge map-certs >/dev/null 2>&1; docker ps -a --format '{{.Names}}' | grep -E "map-" ; docker volume rm mechops-e2e_map-signal mechops-e2e_map-data mechops-e2e_map-work mechops-e2e_map-certs >/dev/null 2>&1; git checkout -- e2e/out 2>/dev/null; sed -i 's|<span data-check="catalog-count">278</span>|<span data-check="catalog-count">279</span>|g' docs/product/html/dev-flow.html; git add tools/e2e.sh docs/product/html/dev-flow.html; git commit -q -m "e2e.sh: báo rõ khi bỏ qua suite map (ADR-0035); dev-flow: 279 test ID (SLM-31)" -m "Implements: none" 2>&1 | tail -1; git status --short | grep -v "^??"
```

## Kết luận
**kept** — Dọn container và volume tạm của suite map sau khi dừng lượt chạy dở (map-signal/data/work/certs sinh lại mỗi lượt)

_Đóng 2026-12-17T19:28:23Z · commit `93970ba`_

## Đã nâng thành
SLM-30
