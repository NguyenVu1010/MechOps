---
id: S0090
date: 2026-12-22T09:01:15Z
kind: wrong
outcome: kept
title: "Sim E2E: slam_toolbox của một robot đứng ở inactive, explore_lite không có TF world→base_link"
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
commit: d0d2a2e
evidence: "docs/evidence/ci/2026-12-22T085918Z-d0d2a2e"
promoted_to: "EXP-01"
source: agent
---

# S0090 · Sim E2E: slam_toolbox của một robot đứng ở inactive, explore_lite không có TF world→base_link

## Vì sao đụng tới
lượt 6: tb3-2 bị từ chối explore_unavailable sau 15 s, phiên kho-1 thành failed; lifecycle get tb3_2/slam_toolbox = inactive, hai robot kia active

## Tin rằng
launch slam_toolbox bật node bằng chuỗi sự kiện configure→activate; máy tải nặng lỡ sự kiện activate, không có map→odom nên cây TF tách đôi

## Đã cân nhắc
- Tăng khoảng cách khởi động giữa robot: không chắc chắn, chỉ giảm xác suất

## Đã làm
- slam_watch.sh: mỗi robot hỏi trạng thái lifecycle tối đa 60 s, configure/activate nếu thiếu; launch gọi lúc 12 s, trước explore_lite (20 s); Dockerfile copy script

## Bằng chứng
log x-sim: tb3_2.slam_toolbox Configuring rồi không có Activating; explore tb3_2 Timed out waiting for transform base_link→world

## Kết luận
**kept** — Sim khởi động lại slam_toolbox đúng; lượt 31 cả ba xanh

_Đóng 2026-12-22T15:24:23Z · commit `17380d8`_

## Đã nâng thành
EXP-01
