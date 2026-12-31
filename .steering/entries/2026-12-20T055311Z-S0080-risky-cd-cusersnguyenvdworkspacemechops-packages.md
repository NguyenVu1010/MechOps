---
id: S0080
date: 2026-12-20T05:53:11Z
kind: risky
outcome: kept
title: "cd /c/Users/NguyenVD/workspace/mechops-packages; F=packages/slam-mappi"
decision: ""
reversible: yes
deciders: hook
revisit: 
area: infra
plan: slam-live-sim-e2e
milestone: M3
test_ids: []
supersedes: []
branch: "feat/slam-e2e"
commit: c910d38
evidence: "docs/evidence/ci/2026-12-18T192936Z-8ab4547"
promoted_to: "none"
source: hook
---

# S0080 · cd /c/Users/NguyenVD/workspace/mechops-packages; F=packages/slam-mappi

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
cd /c/Users/NguyenVD/workspace/mechops-packages; F=packages/slam-mapping/test/compose.yml\ndocker compose -f  down -v --remove-orphans >/dev/null 2>&1\ndocker compose -f  run --rm --build -T contract-4-bridge </dev/null > /tmp/b1.log 2>&1; echo "rc=0"; grep -E "ok$|FAIL|ERROR|AssertionError|^test |^Ran" /tmp/b1.log | cut -c1-400\ndocker compose -f  down -v --remove-orphans >/dev/null 2>&1\ncat "C:/Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f6916-13db-489e-84a2-5e5a974fce72/tasks/bkbz76e9q.output"
```

## Kết luận
**kept** — Chỉ xoá thư mục tạm và container, volume của bộ test; không đụng dữ liệu dự án

_Đóng 2026-12-20T06:16:35Z · commit `704fd20`_

## Đã nâng thành
none
