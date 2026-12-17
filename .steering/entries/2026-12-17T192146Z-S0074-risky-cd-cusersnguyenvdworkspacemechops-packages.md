---
id: S0074
date: 2026-12-17T19:21:46Z
kind: risky
outcome: kept
title: "cd /c/Users/NguyenVD/workspace/mechops-packages; cp packages/slam-mapp"
decision: ""
reversible: yes
deciders: hook
revisit: 
area: infra
plan: slam-e2e-headless
milestone: M3
test_ids: []
supersedes: []
branch: "feat/slam-e2e"
commit: 3e98d20
evidence: "docs/evidence/ci/2026-12-17T152100Z-548671a"
promoted_to: "SLM-31"
source: hook
---

# S0074 · cd /c/Users/NguyenVD/workspace/mechops-packages; cp packages/slam-mapp

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
cd /c/Users/NguyenVD/workspace/mechops-packages; cp packages/slam-mapping/components/mapper/Dockerfile /mapper.Dockerfile; sed -i '/^RUN mkdir -p \/data && chown 10001:10001 \/data$/d' packages/slam-mapping/components/mapper/Dockerfile; F=packages/slam-mapping/test/compose.yml; MSYS_NO_PATHCONV=1 timeout 590 docker compose -f  run --rm --build -T contract-5-data </dev/null 2>&1 | grep -E "^test |PermissionError" | head -3; MSYS_NO_PATHCONV=1 docker compose -f  down -v --remove-orphans >/dev/null 2>&1; cp /mapper.Dockerfile packages/slam-mapping/components/mapper/Dockerfile; git diff --stat packages/slam-mapping/components/mapper/Dockerfile; MSYS_NO_PATHCONV=1 docker compose -f  build data-mapper-first >/dev/null 2>&1; echo rebuilt
```

## Kết luận
**kept** — Thử đột biến SLM-31: tạm bỏ chown /data ở Dockerfile mapper, test vẫn xanh (bản sửa ở image slam đủ cho cả hai thứ tự); đã khôi phục bằng bản sao rồi bỏ hẳn thay đổi đó cho bản sửa tối thiểu

_Đóng 2026-12-17T19:22:08Z · commit `3e98d20`_

## Đã nâng thành
SLM-31
