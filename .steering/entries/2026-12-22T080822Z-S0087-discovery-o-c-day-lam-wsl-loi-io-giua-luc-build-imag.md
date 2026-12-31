---
id: S0087
date: 2026-12-22T08:08:22Z
kind: discovery
outcome: kept
title: "Ổ C đầy làm WSL lỗi I/O giữa lúc build image ROS"
decision: ""
reversible: yes
deciders: agent
revisit: 
area: infra
plan: explore-e2e
milestone: M3
test_ids: [EXP-01]
supersedes: []
branch: "feat/slam-e2e"
commit: e180af2
evidence: "docs/evidence/ci/2026-12-20T070018Z-fb5456e"
promoted_to: "none"
source: agent
---

# S0087 · Ổ C đầy làm WSL lỗi I/O giữa lúc build image ROS

## Vì sao đụng tới
build explore-sim hỏng: read-only file system trong containerd; lệnh WSL báo Input/output error

## Tin rằng
ổ C còn ~4,5 GB, ổ ảo WSL không nới được

## Đã cân nhắc
- Founder tự dọn ổ C
- dừng E2E — founder chọn để tôi dọn Docker

## Đã làm
- wsl --shutdown
- xoá image slam-mapping-*, mechops-dev-dev, mechops-mobile-dev-dev (founder đồng ý)
- docker builder prune 12,9 GB
- build lại xanh

## Bằng chứng
ổ C 12,1 GB trống sau dọn; build explore-sim exit 0

## Kết luận
**kept** — Đã dọn Docker, cấu hình .wslconfig; các lượt E2E 12–31 không còn lỗi IO

_Đóng 2026-12-22T15:24:06Z · commit `17380d8`_

## Đã nâng thành
none
