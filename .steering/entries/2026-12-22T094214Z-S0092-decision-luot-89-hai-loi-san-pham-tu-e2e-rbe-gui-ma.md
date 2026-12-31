---
id: S0092
date: 2026-12-22T09:42:14Z
kind: decision
outcome: kept
title: "Lượt 8–9: hai lỗi sản phẩm từ E2E (rbe gửi map giữa phiên quét; probe coi lifecycle quá hạn là lỗi); e2e.sh giữ log cả lượt"
decision: "Sửa ở repo đội rồi chạy lại E2E; giữ tiêu chí ảnh xem trước 10 s, đo thêm trước khi bàn nới"
reversible: yes
deciders: agent
revisit: 
area: infra
plan: explore-e2e
milestone: M3
test_ids: [AMP-05, AMP-03, AMP-04]
supersedes: []
branch: "feat/slam-e2e"
commit: 59f246f
evidence: "docs/evidence/ci/2026-12-22T093744Z-bf5f70f"
promoted_to: "EXP-01"
source: agent
---

# S0092 · Lượt 8–9: hai lỗi sản phẩm từ E2E (rbe gửi map giữa phiên quét; probe coi lifecycle quá hạn là lỗi); e2e.sh giữ log cả lượt

## Vì sao đụng tới
lượt 8: phiên kho-2 failed busy; lượt 9: EXP-01, EXP-02 xanh, AMP-05 tb3-1 lệch 4,3 m; khoảng trống ảnh xem trước 34 s ở lượt 8 trùng lúc robot kẹt (0,8–1,4 m trong 34 s)

## Tin rằng
log sim chỉ giữ 300 dòng cuối nên không dựng lại được thời gian tắt slam_toolbox ở lượt 9

## Đã cân nhắc
- Nới EXP-02 cho khoảng robot đứng yên: chưa đủ số đo

## Đã làm
- robotics-backend d03a41d (AMP-03, rbe S0068)
- agent 7b7d8d9 (AMP-04, agent S0030)
- catalog chính AMP-03, AMP-04 thêm câu như bản của repo đội
- e2e.sh: log thành phần và sim cả lượt, bỏ dòng rustdds

## Bằng chứng
lượt 7 và 9 EXP-02 xanh với cùng sim; lượt 8 khoảng 34 s khi robot gần như đứng yên

## Kết luận
**kept** — Hai lỗi sản phẩm đã sửa ở rbe và probe; E2E xanh lượt 31

_Đóng 2026-12-22T15:24:37Z · commit `17380d8`_

## Đã nâng thành
EXP-01
