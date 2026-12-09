---
id: S0043
date: 2026-12-09T03:44:16Z
kind: risky
outcome: kept
title: "W=../agent-steer-try && git worktree add -q --detach  HEAD && cp too"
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
commit: 04228a6
evidence: "docs/evidence/ci/2026-07-14T193011Z-544e2a4"
promoted_to: "none"
source: hook
---

# S0043 · W=../agent-steer-try && git worktree add -q --detach  HEAD && cp too

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
W=../agent-steer-try && git worktree add -q --detach  HEAD && cp tools/steering/steer.py /tools/steering/steer.py && cd  && python tools/steering/steer.py new --kind decision --area flow --title "thu" --decision "x" --outcome kept 2>&1 | tail -1; python tools/steering/steer.py new --kind decision --area flow --title "thu" --decision "x" --outcome kept --conclusion "ok" --promoted none 2>&1 | tail -1; f=.steering/entries/2026-08-25T191339Z-S0009-decision-contract-noi-plan-vao-specs-bang-thu-may-k.md; grep -n "outcome\|promoted_to\|điền khi đóng\|Kết luận" -A1  | head; python tools/trace/trace.py 2>&1 | grep -i "thu\|^trace:"; cd .. && git -C mechops-agent worktree remove --force agent-steer-try && echo removed
```

## Kết luận
**kept** — chỉ gỡ worktree tạm agent-steer-try dùng để thử bản sửa steer.py; repo agent không đổi

_Đóng 2026-12-09T03:44:26Z · commit `04228a6`_

## Đã nâng thành
none
