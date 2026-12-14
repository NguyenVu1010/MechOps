---
id: S0057
date: 2026-12-14T09:52:59Z
kind: risky
outcome: kept
title: "grep -n pub async fn clean -A20 crates/rbe-service/tests/common/pkg."
decision: ""
reversible: yes
deciders: hook
revisit: 
area: infra
plan: 
milestone: M1
test_ids: []
supersedes: []
branch: "docs/architecture-v2-task-handler"
commit: 5e430fa
evidence: "docs/evidence/ci/2026-07-14T193011Z-544e2a4"
promoted_to: "none"
source: hook
---

# S0057 · grep -n pub async fn clean -A20 crates/rbe-service/tests/common/pkg.

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
grep -n "pub async fn clean" -A20 crates/rbe-service/tests/common/pkg.rs | grep -n "DELETE\|TRUNCATE\|robot_plan\|coord_" ; grep -n "pub async fn setup_graph" -A25 crates/rbe-service/tests/common/agent.rs | grep "DELETE\|robot_plan\|reserv\|hold"
```

## Kết luận
**kept** — Báo động nhầm: lệnh chỉ grep tìm chuỗi DELETE/robot_plan trong file test để đọc, không xoá gì

_Đóng 2026-12-14T09:53:08Z · commit `5e430fa`_

## Đã nâng thành
none
