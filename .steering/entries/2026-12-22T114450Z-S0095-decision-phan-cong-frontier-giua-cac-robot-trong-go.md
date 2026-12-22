---
id: S0095
date: 2026-12-22T11:44:50Z
kind: decision
outcome: kept
title: "Phân công frontier giữa các robot trong gói explore-maps (ADR-0041)"
decision: "Phương án C: gói giao cụm frontier cho từng robot, che frontier của robot khác trong /<ns>/explore_map; explore_lite vẫn dẫn đường"
reversible: yes
deciders: agent
revisit: 
area: infra
plan: 
milestone: M1
test_ids: [EXP-13, EXP-01, EXP-02, AMP-05]
supersedes: []
branch: "feat/slam-e2e"
commit: d26501c
evidence: "docs/evidence/ci/2026-12-22T112950Z-a25a366"
promoted_to: "ADR-0041"
source: agent
---

# S0095 · Phân công frontier giữa các robot trong gói explore-maps (ADR-0041)

## Vì sao đụng tới
E2E explore lượt 18–19: hai robot cùng nhắm một frontier, sát nhau 50–93 s, SLAM trôi 0,34–0,45 m; founder chọn phân công frontier

## Tin rằng
Chặn đúng lỗi đã đo, giữ explore_lite/Nav2 và vai trò probe; không thư viện mới

## Đã cân nhắc
- A rrt_exploration: ROS 1, port ROS 2 bỏ dở
- B che vùng quanh robot khác: robot dồn cục vẫn chọn trùng
- D gói tự gửi đích Nav2: viết lại explore_lite, để dành

## Đã làm
- <file / lệnh cụ thể>

## Bằng chứng
<quan sát đã kết luận: file:dòng, output lệnh, dòng log — không phải cảm nhận>

## Kết luận
**kept** — ADR-0041 đã làm (packages frontier-assign); bổ sung ADR-0042..0045; E2E lượt 31 cả ba xanh

_Đóng 2026-12-22T15:24:52Z · commit `17380d8`_

## Đã nâng thành
ADR-0041
