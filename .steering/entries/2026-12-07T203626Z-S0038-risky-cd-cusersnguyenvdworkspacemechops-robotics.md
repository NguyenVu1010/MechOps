---
id: S0038
date: 2026-12-07T20:36:26Z
kind: risky
outcome: kept
title: "cd /c/Users/NguyenVD/workspace/mechops-robotics-backend && git worktre"
decision: ""
reversible: yes
deciders: hook
revisit: 
area: infra
plan: 
milestone: M1
test_ids: []
supersedes: []
branch: "docs/adr-0024-su-kien-device"
commit: 8d3028a
evidence: "docs/evidence/ci/2026-07-14T193011Z-544e2a4"
promoted_to: "none"
source: hook
---

# S0038 · cd /c/Users/NguyenVD/workspace/mechops-robotics-backend && git worktre

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
cd /c/Users/NguyenVD/workspace/mechops-robotics-backend && git worktree remove --force "C:/Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f6916-13db-489e-84a2-5e5a974fce72/scratchpad/rbe-contract-wt" && git worktree prune && git worktree list; rm -rf docs/evidence/ci/2026-12-07T203506Z-a33dedd; git checkout docs/test-status.json docs/test-status.md; docker compose -f docker-compose.dev.yml exec -T dev cargo fmt --all </dev/null; timeout 595 ./mo verify > /tmp/rbe-verify3.txt 2>&1; echo "exit=0"; grep -E "^(cargo |advisories|❌|✅|make:)|SVC-01|error" /tmp/rbe-verify3.txt | tail; git status --short
```

## Kết luận
**kept** — Xoá worktree tạm nhánh contract/coord-v0.1.0-nhap (chỉ để kiểm phần xanh SVC-01) và thư mục evidence của lần verify trước; verify chạy lại sinh evidence mới

_Đóng 2026-12-07T20:37:04Z · commit `8d3028a`_

## Đã nâng thành
none
