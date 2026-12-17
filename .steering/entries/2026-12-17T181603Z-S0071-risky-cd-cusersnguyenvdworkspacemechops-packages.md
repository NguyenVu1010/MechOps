---
id: S0071
date: 2026-12-17T18:16:03Z
kind: risky
outcome: kept
title: "cd /c/Users/NguyenVD/workspace/mechops-packages; perl -0pi -e 's/( ech"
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
commit: e2e1d18
evidence: "docs/evidence/ci/2026-12-17T152100Z-548671a"
promoted_to: "SLM-29"
source: hook
---

# S0071 · cd /c/Users/NguyenVD/workspace/mechops-packages; perl -0pi -e 's/( ech

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
cd /c/Users/NguyenVD/workspace/mechops-packages; perl -0pi -e 's/(        echo "PKG-TEST-FAILED \ \" >>"\"\n      fi\n    done\n)/    # helpers started through depends_on (SLM-29 bridge pair) must not outlive the run\n    docker compose -f "\" down -v --remove-orphans <\/dev\/null >\/dev\/null 2>&1 || true\n/' mo; grep -n "down -v" mo; wsl -d Ubuntu-24.04 -u root -e bash -c "sync; echo 3 > /proc/sys/vm/drop_caches"; F=packages/slam-mapping/test/compose.yml; MSYS_NO_PATHCONV=1 timeout 590 docker compose -f  run --rm --build -T contract-4-bridge </dev/null > /b29.txt 2>&1; echo rc=0; grep -E "^test |pyunit:|Error|assert" /b29.txt | head; MSYS_NO_PATHCONV=1 docker compose -f  logs --no-color bridge-edge bridge-robot bridge-rogue 2>&1 | grep -viE "info" | tail -15
```

## Kết luận
**kept** — docker compose down -v chỉ gỡ container và volume tạm của service test slam-mapping (bridge-certs, bridge-out, contract-out) — dữ liệu test sinh lại mỗi lần chạy

_Đóng 2026-12-17T18:18:48Z · commit `e2e1d18`_

## Đã nâng thành
SLM-29
