---
id: S0063
date: 2026-12-16T15:30:24Z
kind: risky
outcome: kept
title: "cd /c/Users/NguyenVD/workspace/mechops-platform && docker compose -f d"
decision: ""
reversible: yes
deciders: hook
revisit: 
area: infra
plan: 
milestone: M1
test_ids: []
supersedes: []
branch: "feat/v2-e2e-buoc2"
commit: c076130
evidence: "docs/evidence/ci/2026-12-15T185722Z-2f7b39f"
promoted_to: "none"
source: hook
---

# S0063 · cd /c/Users/NguyenVD/workspace/mechops-platform && docker compose -f d

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
cd /c/Users/NguyenVD/workspace/mechops-platform && docker compose -f docker-compose.dev.yml exec -T dev bash -c 'rm -f /cache/cargo/registry/cache/index.crates.io-1949cf8c6b5b557f/fiat-crypto-0.3.0.crate && rm -rf /cache/cargo/registry/src/index.crates.io-1949cf8c6b5b557f/fiat-crypto-0.3.0 /cache/cargo/advisory-dbs/advisory-db-3157b0e258782691 && cargo fetch --locked 2>&1 | tail -3 && cargo deny --locked check 2>&1 | tail -3'
```

## Kết luận
**kept** — Agent platform xoá bản cache crate fiat-crypto 0.3.0 hỏng (ghi dở khi ổ C: đầy, S0061) trong volume cargo của container dev để cargo tải lại; chỉ là cache

_Đóng 2026-12-16T15:52:11Z · commit `428d9c5`_

## Đã nâng thành
none
