---
id: S0049
date: 2026-12-10T09:30:57Z
kind: risky
outcome: kept
title: "cd C /Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f69"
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
commit: 6df010b
evidence: "docs/evidence/ci/2026-07-14T193011Z-544e2a4"
promoted_to: "none"
source: hook
---

# S0049 · cd C /Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f69

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
cd C:/Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f6916-13db-489e-84a2-5e5a974fce72/scratchpad && rm -rf pr8 && mkdir pr8 && cd pr8 && git -C C:/Users/NguyenVD/workspace/mechops-robotics-backend archive origin/contract/coord-v0.1.0-nhap api tools/checks | tar -x && python -I tools/checks/api_vectors.py 2>&1 | tail -5
```

## Kết luận
**kept** — agent rà PR #8 dọn thư mục tạm trong scratchpad, không đụng repo

_Đóng 2026-12-10T09:31:53Z · commit `6df010b`_

## Đã nâng thành
none
