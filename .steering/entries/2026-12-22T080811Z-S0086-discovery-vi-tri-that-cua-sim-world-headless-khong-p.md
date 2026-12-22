---
id: S0086
date: 2026-12-22T08:08:11Z
kind: discovery
outcome: kept
title: "Vị trí thật của sim: world headless không phát vị trí, cầu ros_gz mất tên model"
decision: ""
reversible: yes
deciders: agent
revisit: 
area: infra
plan: explore-e2e
milestone: M3
test_ids: [EXP-01, EXP-02, AMP-05]
supersedes: []
branch: "feat/slam-e2e"
commit: e180af2
evidence: "docs/evidence/ci/2026-12-20T070018Z-fb5456e"
promoted_to: "none"
source: agent
---

# S0086 · Vị trí thật của sim: world headless không phát vị trí, cầu ros_gz mất tên model

## Vì sao đụng tới
plan explore-e2e clarify 7 lấy vị trí thật từ cầu pose của gz; poses.jsonl trống khi chạy x-sim

## Tin rằng
tb3_sandbox.sdf.xacro chỉ nạp SceneBroadcaster khi không headless; khi nạp thì cầu Pose_V→TFMessage để child_frame_id rỗng, không biết pose nào của robot nào

## Đã cân nhắc
- PosePublisher gắn vào model (phải sửa urdf/sdf robot)
- odom của DiffDrive (không phải vị trí thật, trôi) — loại

## Đã làm
- sim_patch.py nạp SceneBroadcaster cả khi headless (dynamic_pose 10 Hz, state 1 Hz)
- truth.py đọc thẳng /world/default/dynamic_pose/info bằng gz-transport Python (gói vendor ROS), không qua cầu
- robot.sh thêm PYTHONPATH binding gz

## Bằng chứng
x-sim: 887 dòng poses.jsonl sau 75 s, tb3_1..3 đúng vị trí spawn (-2,-0.5) (-2,0.5) (0.55,0.55)

## Kết luận
**kept** — Vị trí thật lấy qua truth.py ghi poses.jsonl; E2E explore dùng tới lượt 31

_Đóng 2026-12-22T15:24:00Z · commit `17380d8`_

## Đã nâng thành
none
