---
id: S0041
date: 2026-12-07T20:49:58Z
kind: risky
outcome: kept
title: "git status --short; mkdir -p /tmp/apicopy && git archive contract/coor"
decision: ""
reversible: yes
deciders: hook
revisit: 
area: infra
plan: 
milestone: M1
test_ids: []
supersedes: []
branch: "chore/steering-s0037-s0040"
commit: 3e9d6c0
evidence: "docs/evidence/ci/2026-07-14T193011Z-544e2a4"
promoted_to: "none"
source: hook
---

# S0041 · git status --short; mkdir -p /tmp/apicopy && git archive contract/coor

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
git status --short; mkdir -p /tmp/apicopy && git archive contract/coord-v0.1.0-nhap api | tar -x -C /tmp/apicopy && cp -r /tmp/apicopy/api/schemas /tmp/apicopy/api/testvectors api/ && docker compose -f docker-compose.dev.yml run --rm -T dev bash -c "cargo test -p rbe-contract 2>&1 | grep -E 'panicked|message:|svc01|^error' ; cargo clippy -p rbe-contract --all-targets -- -D warnings 2>&1 | tail -1; cargo fmt --check -p rbe-contract && echo fmt-ok" </dev/null 2>&1 | grep -v Container; rm -rf api/schemas api/testvectors /tmp/apicopy; git status --short
```

## Kết luận
**kept** — Chép tạm api/ của nhánh hợp đồng vào nhánh plan 0 để chạy SVC-01 (xanh, 28 vector), rồi xoá; cây sạch, không commit

_Đóng 2026-12-07T20:50:12Z · commit `3e9d6c0`_

## Đã nâng thành
none
