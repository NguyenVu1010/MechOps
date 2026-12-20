---
id: S0082
date: 2026-12-20T06:51:40Z
kind: discovery
outcome: open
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
promoted_to: ""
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
<điền khi đóng>

## Đã nâng thành
<điền khi đóng: test ID / ADR-00NN / dòng trong skill nào / none>
