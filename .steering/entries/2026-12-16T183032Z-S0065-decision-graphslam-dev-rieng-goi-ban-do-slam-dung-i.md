---
id: S0065
date: 2026-12-16T18:30:32Z
kind: decision
outcome: kept
title: "graph_slam dev riêng; gói ban-do-slam dùng image ghim digest, giao diện theo semver của graph_slam"
decision: "graph_slam (../graph_slam) không chứa mã hay khái niệm MechOps. MechOps dùng image runtime của nó ghim theo digest trong manifest gói ban-do-slam (mechops-packages). Giao diện: vào /lidar/points, /imu/data, /wheel/odom (/gnss/fix), namespace theo robot, overlay YAML; ra /mss/save → .pcd + quỹ đạo keyframe, frame map; đổi giao diện là major. Contract test ở mechops-packages chạy image đã ghim trên bag ghi sẵn. Ghép nhiều robot và quét thêm bản đồ cũ làm ở bộ xuất Open3D của gói tới khi graph_slam có multi-session (backlog L25). License graph_slam phải có trước khi phát hành gói"
reversible: yes
deciders: founder
revisit: 
area: flow
plan: 
milestone: M1
test_ids: [SLM-01, SLM-02, SLM-03, SLM-04]
supersedes: []
branch: "feat/ban-do-slam"
commit: 1ee6cd4
evidence: "docs/evidence/ci/2026-12-15T185722Z-2f7b39f"
promoted_to: "ADR-0032"
source: agent
---

# S0065 · graph_slam dev riêng; gói ban-do-slam dùng image ghim digest, giao diện theo semver của graph_slam

## Vì sao đụng tới
Sau ADR-0032, founder: 'tôi muốn dev graph slam riêng, sau đó build thành gói cho mechops sử dụng'

## Tin rằng
Founder làm chủ thuật toán và nhịp phát hành của graph_slam; MechOps chỉ cần một image chạy được và một giao diện ổn định

## Đã cân nhắc
- Nhúng mã graph_slam vào mechops-packages: hai nơi sửa một thuật toán, founder mất nhịp phát hành riêng
- Submodule graph_slam trong mechops-packages: build gói kéo cả cây C++/GTSAM, chậm; image ghim digest đã đủ và đúng luật OTA
- Ghép đa phiên trong graph_slam ngay: việc lớn trong repo của founder, chặn pipeline MechOps

## Đã làm
- Đọc graph_slam: tag v1.0.0, docker/Dockerfile build image runtime (build chạy cả test), service /mss/save và /mss/pause, license TODO

## Bằng chứng
graph_slam docker/Dockerfile:26-28, ros2_node/package.xml <license>TODO</license>, docs/backlog.md:140 (L25)

## Kết luận
**kept** — Founder chốt trong hội thoại 2026-12-17; ranh giới bổ sung cho ADR-0032, không đổi quyết định của nó

_Đóng 2026-12-16T18:30:38Z · commit `1ee6cd4`_

## Đã nâng thành
ADR-0032
