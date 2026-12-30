---
id: S0109
date: 2026-12-30T06:21:17Z
kind: decision
outcome: open
title: "Giữ AMCL; AMP-05 đo sau khi robot quay tại chỗ một vòng"
decision: "Founder (2026-12-30): giữ AMCL, bỏ nomotion ở agent (AMP-08 còn phần chặn pose khi nạp); E2E AMP-05 cho mỗi robot quay tại chỗ một vòng (action spin của Nav2) trước khi đo, catalog ghi rõ. Thay AMCL bằng slam_toolbox localization (lưu pose graph từng robot) là ADR sau."
reversible: yes
deciders: agent+founder
revisit: 
area: infra
plan: 
milestone: M1
test_ids: [AMP-05, AMP-08]
supersedes: [S0107]
branch: "feat/slam-e2e"
commit: c228176
evidence: "docs/evidence/ci/2026-12-29T180949Z-c228176"
promoted_to: ""
source: agent
---

# S0109 · Giữ AMCL; AMP-05 đo sau khi robot quay tại chỗ một vòng

## Vì sao đụng tới
E2E lượt 40: AMP-08 (nomotion) kéo AMCL tb3-2 từ 0,125 m lệch sang 0,748 m (kho-2), 1,08 m (kho-1). Founder hỏi đổi sang graph SLAM; đính chính: SLAM lúc quét đã là graph (slam_toolbox), bộ lọc hạt là AMCL dùng khi bật lại bản đồ.

## Tin rằng
<điền ở thì tin-là-đúng: 'tưởng rằng ...'>

## Đã cân nhắc
- Thu hẹp σ initialpose rồi giữ nomotion: phải đo nhiều lượt E2E, vẫn đỏ khi SLAM trôi quá σ. graph_slam định vị lại: chưa hỗ trợ (backlog L25).

## Đã làm
- <file / lệnh cụ thể>

## Bằng chứng
<quan sát đã kết luận: file:dòng, output lệnh, dòng log — không phải cảm nhận>

## Kết luận
<điền khi đóng>

## Đã nâng thành
<điền khi đóng: test ID / ADR-00NN / dòng trong skill nào / none>
