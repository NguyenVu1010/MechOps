---
id: S0047
date: 2026-12-09T15:30:37Z
kind: risky
outcome: kept
title: "sed -i 's/cargo test --workspace --locked --features integration 2>&1/"
decision: ""
reversible: yes
deciders: hook
revisit: 
area: infra
plan: 
milestone: M1
test_ids: []
supersedes: []
branch: "docs/architecture-2026-12-09b"
commit: 84077a2
evidence: "docs/evidence/ci/2026-07-14T193011Z-544e2a4"
promoted_to: "none"
source: hook
---

# S0047 · sed -i 's/cargo test --workspace --locked --features integration 2>&1/

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
sed -i 's/cargo test --workspace --locked --features integration 2>&1/cargo test --workspace --locked --features integration --no-fail-fast 2>\&1/' Makefile && grep -n "no-fail-fast" Makefile && rm -rf docs/evidence/ci/2026-12-09T153021Z-99b2920 docs/evidence/ci/2026-12-09T152747Z-99b2920 && git checkout -q docs/test-status.json docs/test-status.md && ./mo verify 2>&1 | grep -E "❌|^error" | head -3; ./mo test-integration 2>&1 | grep -E "OTA-|❌" | head
```

## Kết luận
**kept** — xoá hai thư mục evidence của lần chạy test-integration dừng sớm (thiếu --no-fail-fast) ở mechops-agent, chưa commit; chạy lại để tracker ghi đủ OTA-06/07/13

_Đóng 2026-12-09T15:30:44Z · commit `84077a2`_

## Đã nâng thành
none
