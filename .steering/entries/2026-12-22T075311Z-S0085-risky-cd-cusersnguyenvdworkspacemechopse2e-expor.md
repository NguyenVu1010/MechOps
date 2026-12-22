---
id: S0085
date: 2026-12-22T07:53:11Z
kind: risky
outcome: kept
title: "cd /c/Users/NguyenVD/workspace/MechOps/e2e; export MSYS_NO_PATHCONV=1;"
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
commit: e180af2
evidence: "docs/evidence/ci/2026-12-20T070018Z-fb5456e"
promoted_to: "none"
source: hook
---

# S0085 · cd /c/Users/NguyenVD/workspace/MechOps/e2e; export MSYS_NO_PATHCONV=1;

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
cd /c/Users/NguyenVD/workspace/MechOps/e2e; export MSYS_NO_PATHCONV=1; docker compose --profile explore rm -sf x-sim x-net >/dev/null 2>&1; docker volume rm mechops-e2e_x-truth >/dev/null 2>&1; docker build -q -t mechops-e2e/explore-sim:dev explore-sim 2>&1 | tail -1; docker compose --profile explore up -d x-net x-sim 2>&1 | tail -1; sleep 75; docker compose --profile explore exec -T x-sim bash -c 'wc -l /truth/poses.jsonl; tail -1 /truth/poses.jsonl'; docker compose --profile explore logs --no-color x-sim 2>&1 | grep -E "\[truth|ERROR|died" | head -5
```

## Kết luận
**kept** — docker volume rm mechops-e2e_x-truth: volume vị trí thật tạm của lượt thử sim, dựng lại mỗi lần chạy; không có dữ liệu người dùng

_Đóng 2026-12-22T08:07:51Z · commit `e180af2`_

## Đã nâng thành
none
