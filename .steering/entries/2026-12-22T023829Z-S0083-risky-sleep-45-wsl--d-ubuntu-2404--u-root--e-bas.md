---
id: S0083
date: 2026-12-22T02:38:29Z
kind: risky
outcome: kept
title: "sleep 45; wsl -d Ubuntu-24.04 -u root -e bash -c sync; echo 3 > /proc"
decision: ""
reversible: yes
deciders: hook
revisit: 
area: infra
plan: slam-live-sim-e2e
milestone: M3
test_ids: []
supersedes: []
branch: "feat/slam-e2e"
commit: 256e87d
evidence: "docs/evidence/ci/2026-12-20T070018Z-fb5456e"
promoted_to: "none"
source: hook
---

# S0083 · sleep 45; wsl -d Ubuntu-24.04 -u root -e bash -c sync; echo 3 > /proc

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
sleep 45; wsl -d Ubuntu-24.04 -u root -e bash -c "sync; echo 3 > /proc/sys/vm/drop_caches; cat /proc/loadavg"; wsl -d Ubuntu-24.04 -e bash -c "rm -rf ~/mo-eval/mix3d-b; mkdir -p ~/mo-eval/mix3d-b; MO_LIDAR3D=r3 ~/mo-eval/run_explore.sh mix3d-b 300 explore_3d_launch.py; echo DONE"
```

## Kết luận
**kept** — Xoá thư mục kết quả đo cũ ~/mo-eval/mix3d-b (thư mục nháp trong WSL, không thuộc repo) trước lượt đo 3D sạch; không đụng dữ liệu người dùng.

_Đóng 2026-12-22T02:47:42Z · commit `256e87d`_

## Đã nâng thành
none
