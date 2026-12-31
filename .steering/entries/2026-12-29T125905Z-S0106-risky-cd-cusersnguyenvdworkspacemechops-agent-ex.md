---
id: S0106
date: 2026-12-29T12:59:05Z
kind: risky
outcome: kept
title: "cd /c/Users/NguyenVD/workspace/mechops-agent && export MSYS_NO_PATHCON"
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
commit: c37d146
evidence: "docs/evidence/ci/2026-12-22T194318Z-fde2dbf"
promoted_to: "none"
source: hook
---

# S0106 · cd /c/Users/NguyenVD/workspace/mechops-agent && export MSYS_NO_PATHCON

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
cd /c/Users/NguyenVD/workspace/mechops-agent && export MSYS_NO_PATHCONV=1 && docker compose -f docker-compose.dev.yml exec -T dev rm -rf /cache/target-mut; docker compose -f docker-compose.dev.yml --profile ros --profile ota down 2>&1 | tail -4; kill 1605 2>/dev/null; ps | grep -c "system32/wsl"; docker ps --format '{{.Names}}' 2>/dev/null | grep mechops-agent || echo "stack dừng"; git status --short | grep -v "^?? docs/evidence/ci/2026-12-[12][0-8]\|^?? docs/evidence/ci/2026-12-1"
```

## Kết luận
**kept** — Xoá /cache/target-mut trong container dev của mechops-agent: thư mục target riêng chỉ dùng cho lượt phá thử mutant, đã chạy xong, mã nguồn đã khôi phục bằng cp

_Đóng 2026-12-29T12:59:18Z · commit `c37d146`_

## Đã nâng thành
none
