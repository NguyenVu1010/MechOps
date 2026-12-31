---
id: S0060
date: 2026-12-16T06:23:03Z
kind: risky
outcome: kept
title: "rm -rf target/tmp/plan && git add agent/ docker-compose.dev.yml docs/p"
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
commit: e0871e0
evidence: "docs/evidence/ci/2026-12-15T185722Z-2f7b39f"
promoted_to: "none"
source: hook
---

# S0060 · rm -rf target/tmp/plan && git add agent/ docker-compose.dev.yml docs/p

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
rm -rf target/tmp/plan && git add agent/ docker-compose.dev.yml docs/product/05-test-catalog.md docs/protocol-notes.md docs/adr/0031-e2e-buoc-2-tron-chuoi.md mechops.repo.toml specs/ tools/testtrack/track.py .steering/ && git status --short && git commit -q -F - <<'EOF'\nAPP-12: agent xin hộ cert gói, gắn chỉ đọc vào container (ADR-0031 Q2)\n\n- Hợp đồng (chỉ thêm): Container.packageIdentity (mặc định false); mã lỗi\n  package_identity_denied, package_identity_failed; vector hợp lệ/không hợp lệ.\n- ota::pkg_identity: sinh khoá P-256 trên máy, POST /v1/package-certs bằng mTLS\n  cert agent, kiểm cert khớp khoá, ghi atomic (rename) vào <pkg-identity-dir>/<pkg>/.\n- VERIFYING xin cert trước khi đụng bản cũ: 403 → FAILED sạch.\n- Container có cờ: bind mount chỉ đọc /run/mechops/package + env MECHOPS_PACKAGE_*.\n- Nhịp vòng dọn: gia hạn khi còn < 1/3 hạn, xoá thư mục khi gói không còn container.\n- run: --pkg-identity-dir (MECHOPS_PKG_IDENTITY_DIR); compose: volume pkg-identity\n  chung dev/dind cho test [I].\n- Catalog + track.py + owned_tests: APP-12; plan app12-cert-goi; bản sao ADR-0031.\n\nImplements: APP-12\nEOF\ngit log --oneline -1
```

## Kết luận
**kept** — Hook ghi nhầm repo: lệnh rm -rf của agent phụ dọn target/tmp/plan trong repo mechops-agent (thư mục tạm của chính nó), không chạm repo chính

_Đóng 2026-12-16T06:26:04Z · commit `e0871e0`_

## Đã nâng thành
none
