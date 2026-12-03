---
id: S0026
date: 2026-12-01T14:45:42Z
kind: risky
outcome: kept
title: "git checkout -q docs/test-status.json docs/test-status.md 2>/dev/null;"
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
commit: 2913a02
evidence: "docs/evidence/ci/2026-07-14T193011Z-544e2a4"
promoted_to: "none"
source: hook
---

# S0026 · git checkout -q docs/test-status.json docs/test-status.md 2>/dev/null;

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
git checkout -q docs/test-status.json docs/test-status.md 2>/dev/null; git clean -fdq docs/evidence; ./mo steer index >/dev/null 2>&1; git add -A && git status -s | head -40 && git commit -q -F - <<'EOF'\nDanh tính agent và cách ly broker: CA, enroll, renew mTLS, ACL EMQX\n\nPlan m1-danh-tinh. Server Rust có CA của instance (khoá PKCS#8 mã hoá, WEB-0001),\ntoken enroll một lần, POST /v1/enroll, POST /v1/agents/me/renew qua listener mTLS\ntuỳ chọn, GET /v1/agents. EMQX chỉ mở mTLS, username = CN, ACL đọc bảng mqtt_acl;\ningest ghi ACL theo inventory. Test [I] chạy với Postgres + EMQX thật, ./mo\ntest-integration tự dựng hạ tầng. Sửa theo audit: topic chỉ dựng trong\nprotocol::topic, khoá devices theo (tenant, device_id), lỗi CSR không lộ nội bộ.\n\nImplements: PRV-01, PRV-02, PRV-03, ACL-01, ACL-02, ACL-03\nEOF\ngit log --oneline -1
```

## Kết luận
**kept** — Lệnh chạy trong mechops-platform: git checkout tracker + git clean docs/evidence để evidence mới trỏ đúng commit code 8908997; không mất dữ liệu

_Đóng 2026-12-01T14:51:16Z · commit `2913a02`_

## Đã nâng thành
none
