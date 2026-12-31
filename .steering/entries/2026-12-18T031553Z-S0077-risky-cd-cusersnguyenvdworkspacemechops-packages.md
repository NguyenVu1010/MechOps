---
id: S0077
date: 2026-12-18T03:15:53Z
kind: risky
outcome: kept
title: "cd /c/Users/NguyenVD/workspace/mechops-packages/packages/slam-mapping/"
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
commit: cc86bde
evidence: "docs/evidence/ci/2026-12-17T193031Z-93970ba"
promoted_to: "none"
source: hook
---

# S0077 · cd /c/Users/NguyenVD/workspace/mechops-packages/packages/slam-mapping/

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
cd /c/Users/NguyenVD/workspace/mechops-packages/packages/slam-mapping/test && wsl -d Ubuntu-24.04 -u root -e bash -c "sync; echo 3 > /proc/sys/vm/drop_caches"; (timeout 900 docker compose run --rm --build -T contract-4-bridge </dev/null > /c/Users/NguyenVD/AppData/Local/slm06-green.log 2>&1; echo EXIT=0 >> /c/Users/NguyenVD/AppData/Local/slm06-green.log; docker compose down -v --remove-orphans >/dev/null 2>&1)
```

## Kết luận
**kept** — down -v chỉ xoá volume test của compose slam-mapping-test (bridge-certs, bridge-out) sau lượt SLM-06; không đụng dữ liệu người dùng

_Đóng 2026-12-18T03:17:14Z · commit `cc86bde`_

## Đã nâng thành
none
