---
id: S0111
date: 2026-12-30T09:08:01Z
kind: risky
outcome: kept
title: "cd /c/Users/NguyenVD/workspace/MechOps; export MSYS_NO_PATHCONV=1; doc"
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
commit: 0cd412a
evidence: "docs/evidence/ci/2026-12-30T085748Z-37a35cc"
promoted_to: "none"
source: hook
---

# S0111 · cd /c/Users/NguyenVD/workspace/MechOps; export MSYS_NO_PATHCONV=1; doc

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
cd /c/Users/NguyenVD/workspace/MechOps; export MSYS_NO_PATHCONV=1; docker rm -f mechops-e2e-x-test-run-cdd0f14fd8c5 >/dev/null 2>&1; docker compose -f e2e/compose.yml --profile explore rm -sfv x-test x-browser x-dash x-agent x-sim x-maps x-net x-rbe x-platform x-emqx x-init x-pg >/dev/null 2>&1; docker volume rm mechops-e2e_x-state mechops-e2e_x-truth >/dev/null 2>&1; docker ps -q | wc -l; wsl -d Ubuntu-24.04 -e free -m | head -2
```

## Kết luận
**kept** — Dọn stack E2E explore sót lại sau khi hệ thống dừng lượt 48 vì thiếu RAM (shell điều khiển chết, container trong WSL vẫn chạy). Chỉ xoá container và hai volume tạm của lượt (x-state, x-truth), tools/e2e.sh tự xoá chúng đầu mỗi lượt; không đụng dữ liệu người dùng. Không chạy lại E2E.

_Đóng 2026-12-30T09:08:23Z · commit `0cd412a`_

## Đã nâng thành
none
