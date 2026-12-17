---
id: S0067
date: 2026-12-17T12:55:26Z
kind: risky
outcome: kept
title: "S=C /Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f69"
decision: ""
reversible: yes
deciders: hook
revisit: 
area: infra
plan: 
milestone: M1
test_ids: []
supersedes: []
branch: "feat/ban-do-slam"
commit: 2e51b8f
evidence: "docs/evidence/ci/2026-12-15T185722Z-2f7b39f"
promoted_to: "none"
source: hook
---

# S0067 · S=C /Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f69

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
S="C:/Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f6916-13db-489e-84a2-5e5a974fce72/scratchpad"; mkdir -p "/red"; cd /c/Users/NguyenVD/workspace/mechops-packages && cp .claude/cache/pkg-tests.txt .claude/cache/tools-tests.txt "/red/" && cp -r docs/evidence/ci/2026-12-17T125451Z-459175c "/red/" && rm -rf docs/evidence/ci/2026-12-17T125451Z-459175c && git checkout -- docs/test-status.json docs/test-status.md && echo saved
```

## Kết luận
**kept** — Xoá thư mục evidence của lượt verify đỏ có chủ đích (bằng chứng ĐỎ của SLM-14..22) ở mechops-packages sau khi chép sang scratchpad; tracker hoàn lại bằng git checkout. Không mất gì đã commit

_Đóng 2026-12-17T12:59:47Z · commit `2e51b8f`_

## Đã nâng thành
none
