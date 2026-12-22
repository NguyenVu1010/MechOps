---
id: S0099
date: 2026-12-22T14:55:54Z
kind: decision
outcome: kept
title: "EXP-02 đo độ trễ ảnh xem trước sau khi bản đồ đổi, không đo khoảng giữa hai ảnh"
decision: "Founder chọn (AskUserQuestion): bản đồ đổi (robot đi xa ≥ 0,3 m khỏi chỗ đứng lúc có ảnh trước) → ảnh mới ≤ 10 s; mọi robot cùng đứng thì không bắt có ảnh"
reversible: yes
deciders: agent
revisit: 
area: infra
plan: 
milestone: M1
test_ids: [EXP-02]
supersedes: []
branch: "feat/slam-e2e"
commit: 0f57237
evidence: "docs/evidence/ci/2026-12-22T132115Z-74892f5"
promoted_to: "EXP-02"
source: agent
---

# S0099 · EXP-02 đo độ trễ ảnh xem trước sau khi bản đồ đổi, không đo khoảng giữa hai ảnh

## Vì sao đụng tới
E2E explore lượt 23–28: EXP-01, AMP-05 luôn xanh; EXP-02 đỏ 14,3/19,6/12,1/16,3/10,9 s khi cả ba robot tạm đứng, bản đồ không đổi nên không có ảnh (EXP-07, EXP-08)

## Tin rằng
Đúng điều người xem cần: thấy thay đổi nhanh. Loại: giữ 10 s và chỉnh tiếp (không chắc hội tụ), nới 15 s (lượt 25 vẫn đỏ), gửi ảnh định kỳ (chạm hợp đồng EXP-07/EXP-08)

## Đã cân nhắc
- <phương án khác đã nghĩ tới — và vì sao không chọn. Không có thì ghi rõ: 'không có phương án nào khác'>

## Đã làm
- <file / lệnh cụ thể>

## Bằng chứng
<quan sát đã kết luận: file:dòng, output lệnh, dòng log — không phải cảm nhận>

## Kết luận
**kept** — EXP-02 đo độ trễ; lượt 29–31 phần ảnh xem trước đạt (8,5 / 9,6 / xanh)

_Đóng 2026-12-22T15:25:13Z · commit `17380d8`_

## Đã nâng thành
EXP-02
