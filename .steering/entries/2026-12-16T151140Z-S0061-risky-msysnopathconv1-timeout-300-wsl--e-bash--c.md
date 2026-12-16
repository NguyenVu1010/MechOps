---
id: S0061
date: 2026-12-16T15:11:40Z
kind: risky
outcome: kept
title: "MSYS_NO_PATHCONV=1 timeout 300 wsl -e bash -c 'docker rm 02a5e9e3c8ae"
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
commit: bb3aaad
evidence: "docs/evidence/ci/2026-12-15T185722Z-2f7b39f"
promoted_to: "none"
source: hook
---

# S0061 · MSYS_NO_PATHCONV=1 timeout 300 wsl -e bash -c 'docker rm 02a5e9e3c8ae 

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
MSYS_NO_PATHCONV=1 timeout 300 wsl -e bash -c 'docker rm 02a5e9e3c8ae && docker volume rm mechops-robotics-backend-dev_cargo-target && docker builder prune -af | tail -1 && docker image prune -f | tail -1 && df -h / | tail -1'
```

## Kết luận
**kept** — Ổ C: đầy (0 MB) vì ext4.vhdx của WSL 222 GB; founder cho dọn: xoá volume cache mechops-robotics-backend-dev_cargo-target (84 GB, tự build lại), builder prune 4 GB; fstrim + sparse VHD → C: trống 52 GB. Không đụng volume dữ liệu, video-factory.

_Đóng 2026-12-16T15:12:23Z · commit `bb3aaad`_

## Đã nâng thành
none
