---
id: S0082
date: 2026-12-20T06:51:40Z
kind: discovery
outcome: kept
title: "Goi slam-mapping khong nhan vi tri gan lidar cua tung robot"
decision: ""
reversible: yes
deciders: agent
revisit: 
area: infra
plan: slam-live-sim-e2e
milestone: M3
test_ids: [SLM-01]
supersedes: []
branch: "feat/slam-e2e"
commit: fb5456e
evidence: "docs/evidence/ci/2026-12-18T192936Z-8ab4547"
promoted_to: "ADR-0046, SLM-34"
source: agent
---

# S0082 · Goi slam-mapping khong nhan vi tri gan lidar cua tung robot

## Vì sao đụng tới
Chuẩn bị robot mô phỏng cho SLM-01

## Tin rằng
Đã nghĩ robot phát /tf_static là SLAM biết lidar gắn ở đâu. mss_node không đọc topic đó; nó lấy T_b_l từ file cấu hình, mặc định là trùng gốc IMU. Gói không đặt OVERLAY, và cấu hình gói theo tenant chứ không theo robot

## Đã cân nhắc
- Đặt OVERLAY tay trong bài E2E: bài xanh mà robot thật vẫn sai

## Đã làm
- Bài SLM-01 dùng robot đúng cấu hình mặc định. Còn thiếu: cách khai thông số cảm biến theo từng robot, hoặc cho slam lấy từ /tf_static mà bridge đã chở. Cần test ID và quyết định riêng trước khi chạy robot thật

## Bằng chứng
grep tf_static trong graph_slam/ros2_node/src: không có; config/default.yaml dòng 17, 253

## Kết luận
**kept** — Founder chọn đọc /tf_static (2026-12-23). ADR-0046; gói slam-mapping tính T_b_l từ /<ns>/tf_static cho từng robot, overlay admin có T_b_l thì giữ nguyên, thiếu TF thì start_failed. SLM-34 xanh (verify 4d2b94f, test-integration 09dcdf6); spec-guardian và test-auditor PASS sau hai vòng sửa.

_Đóng 2026-12-23T06:37:04Z · commit `356270a`_

## Đã nâng thành
ADR-0046, SLM-34
