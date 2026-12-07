---
id: S0037
date: 2026-12-07T20:32:22Z
kind: risky
outcome: kept
title: "cd /c/Users/NguyenVD/workspace/mechops-robotics-backend && rm -rf .car"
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

# S0037 · cd /c/Users/NguyenVD/workspace/mechops-robotics-backend && rm -rf .car

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
cd /c/Users/NguyenVD/workspace/mechops-robotics-backend && rm -rf .cargo && python - <<'EOF'\np="docker-compose.dev.yml"\ns=open(p,encoding="utf-8").read()\nold="    working_dir: /w\n"\nnew='''    working_dir: /w\n    environment:\n      # Máy dev còn ít RAM trống: cargo mặc định chạy một rustc mỗi lõi, mà typify/serde\n      # sinh nhiều mã nên mỗi rustc ăn vài trăm MB, song song dễ OOM. Hai job chậm hơn\n      # nhưng không chết. Chỉ đặt ở container dev; CI (mo — entrypoint DUY NHẤT của MechOps. Thay cho `make` trên máy không có toolchain.

  ./mo verify              chạy trong container dev (mặc định)
  ./mo --native verify     chạy thẳng trên host (CI dùng cái này)

Vì sao không gọi make trực tiếp: máy dev Windows không có go/python/make (ADR 0010).
Makefile vẫn là nơi định nghĩa việc — mo chỉ quyết định việc đó chạy Ở ĐÂU.
set -euo pipefail


Lệnh: up down shell doctor hooks-install
      gen lint verify test-integration trace check-merge
      next status progress digest steer hw-test fmt-dirty
      check-commit check-contract

Steering: ./mo steer plan triage        plan/quyết định đang treo
          ./mo steer plan keep <x>      trả lời: vẫn làm tiếp
          ./mo steer plan abandon <x>   bỏ, KHÔNG xoá thư mục
          ./mo steer renumber <mốc>     gỡ trùng id sau merge) giữ mặc định.\n      CARGO_BUILD_JOBS: "2"\n'''\nassert s.count(old)==1; s=s.replace(old,new)\nopen(p,"w",encoding="utf-8",newline="\n").write(s)\np="mo"\ns=open(p,encoding="utf-8").read()\nfor a,b in [("máy dev Windows không có go/python/make","máy dev Windows không có cargo/python/make"),\n ("""      printf 'go trong container : '; "" exec -T "" go version 2>/dev/null || printf 'THIẾU\\n'""",\n  """      printf 'cargo trong container: '; "" exec -T "" cargo --version 2>/dev/null || printf 'THIẾU\\n'"""),\n ("""      printf 'golangci-lint     : '; "" exec -T "" golangci-lint --version 2>/dev/null || printf 'THIẾU\\n'""",\n  """      printf 'cargo-deny        : '; "" exec -T "" cargo-deny --version 2>/dev/null || printf 'THIẾU\\n'"""),\n ("    for t in go python3 make; do","    for t in cargo python3 make; do")]:\n    assert s.count(a)==1, a\n    s=s.replace(a,b)\nopen(p,"w",encoding="utf-8",newline="\n").write(s)\nprint("AP XONG")\nEOF\ndiff ../mechops-agent/mo mo; grep -n "Go+Python" mo
```

## Kết luận
**kept** — rm -rf .cargo trong repo robotics-backend: bỏ .cargo/config.toml vừa tạo, chuyển CARGO_BUILD_JOBS=2 sang environment của docker-compose.dev.yml (chỉ máy dev)

_Đóng 2026-12-07T20:37:01Z · commit `8d3028a`_

## Đã nâng thành
none
