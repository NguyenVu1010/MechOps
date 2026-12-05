---
id: S0033
date: 2026-12-05T06:13:23Z
kind: risky
outcome: kept
title: "cd /c/Users/NguyenVD/workspace/mechops-platform; rm -rf docs/evidence/"
decision: ""
reversible: yes
deciders: hook
revisit: 
area: infra
plan: 
milestone: M1
test_ids: []
supersedes: []
branch: "catalog/m2b-m3-rbt-map-cfg-pkg"
commit: 2ff388f
evidence: "docs/evidence/ci/2026-07-14T193011Z-544e2a4"
promoted_to: "none"
source: hook
---

# S0033 · cd /c/Users/NguyenVD/workspace/mechops-platform; rm -rf docs/evidence/

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
cd /c/Users/NguyenVD/workspace/mechops-platform; rm -rf docs/evidence/ci/2026-12-05T060744Z-b9c5372 docs/evidence/ci/2026-12-05T061005Z-b9c5372; ./mo steer close S0032 --outcome kept --why "Bỏ tracker/evidence sinh từ các lần chạy trên cây chưa commit (test-deploy lúc đổi nhánh, RBT trước khi commit sửa H1); sẽ chạy lại trên commit sạch" --promoted none 2>&1 | tail -1; ./mo steer close S0031 --outcome kept --why "Huỷ merge trong worktree tạm (hook commit-msg chạy trong Docker không thấy worktree), stash bản sửa H1 để merge develop vào ci/nightly-giai-phong-dia rồi pop lại đủ" --promoted none 2>&1 | tail -1
```

## Kết luận
**kept** — Xoá hai evidence INS-02 đỏ chạy trên cây bẩn của platform (đổi nhánh giữa lúc chạy, mạng _default cũ)

_Đóng 2026-12-05T06:13:40Z · commit `2ff388f`_

## Đã nâng thành
none
