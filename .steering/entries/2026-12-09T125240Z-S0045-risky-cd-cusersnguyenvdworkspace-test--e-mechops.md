---
id: S0045
date: 2026-12-09T12:52:40Z
kind: risky
outcome: kept
title: "cd /c/Users/NguyenVD/workspace && test ! -e mechops-packages && mkdir"
decision: ""
reversible: yes
deciders: hook
revisit: 
area: infra
plan: 
milestone: M1
test_ids: []
supersedes: []
branch: "docs/adr-0028-repo-goi"
commit: 57cd93d
evidence: "docs/evidence/ci/2026-07-14T193011Z-544e2a4"
promoted_to: "none"
source: hook
---

# S0045 · cd /c/Users/NguyenVD/workspace && test ! -e mechops-packages && mkdir 

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
cd /c/Users/NguyenVD/workspace && test ! -e mechops-packages && mkdir mechops-packages && cd mechops-robotics-backend && git archive origin/develop | tar -x -C ../mechops-packages && cd ../mechops-packages && rm -rf .steering/plans/m* .steering/entries/* docs/evidence/ci/* docs/adr/RBE-* api pinned/platform-api docs/product/lo-trinh-tinh-nang.md .golangci.yml .golangci-version .claude/hooks/mark-dirty-go.sh && touch .steering/entries/.gitkeep docs/evidence/ci/.gitkeep && ls -a; grep -rl -i -E 'robotics-backend|RBE' --exclude-dir=.git . | grep -v -E '^./docs/adr/0' | head -40
```

## Kết luận
**kept** — rm -rf chỉ trong thư mục mới mechops-packages vừa giải nén từ git archive (bỏ plan, entry, evidence, ADR RBE, api của robotics-backend); không chạm repo nào khác

_Đóng 2026-12-09T12:54:59Z · commit `57cd93d`_

## Đã nâng thành
none
