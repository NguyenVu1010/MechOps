---
id: S0107
date: 2026-12-29T14:27:08Z
kind: discovery
outcome: kept
title: "E2E lượt 37 đỏ AMP-05 vì SLAM trôi ở kho-2, lần thứ ba"
decision: "Giống S0103: AMCL mồi tại vị trí SLAM cuối đã trôi, robot đứng yên nên AMCL không sửa. Không phải hồi quy. Chạy lại cùng mã một lần. Lần thứ ba (lượt 30, 35, 37) nên đề xuất founder sửa tận gốc: sau khi đổi bản đồ, probe gọi AMCL request_nomotion_update để định vị lại khi robot đứng yên, kèm test ID mới."
reversible: yes
deciders: agent
revisit: 
area: infra
plan: 
milestone: M1
test_ids: [AMP-05]
supersedes: []
branch: "feat/slam-e2e"
commit: a9fc5d8
evidence: "docs/evidence/ci/2026-12-29T142604Z-a9fc5d8"
promoted_to: "AMP-08"
source: agent
---

# S0107 · E2E lượt 37 đỏ AMP-05 vì SLAM trôi ở kho-2, lần thứ ba

## Vì sao đụng tới
Lượt 37 (sau vòng sửa review, trước PR đổi tag): EXP-01, EXP-02 xanh; AMP-05 tb3-2 lệch 0,367 m > 0,3.

## Tin rằng
<điền ở thì tin-là-đúng: 'tưởng rằng ...'>

## Đã cân nhắc
- <phương án khác đã nghĩ tới — và vì sao không chọn. Không có thì ghi rõ: 'không có phương án nào khác'>

## Đã làm
- So scenario.txt: trong phiên kho-2 tb3-2 lệch từ 0,103 lên 0,404 m; trên kho-2 0,368 m; sau khi chọn lại kho-1 0,367 m. tb3-1, tb3-3 lệch 0,09 m; frame đúng, 10 pose so được mỗi robot. Cách đo không đổi so với 35b6a4b (vẫn lấy lệch lớn nhất).

## Bằng chứng
<quan sát đã kết luận: file:dòng, output lệnh, dòng log — không phải cảm nhận>

## Kết luận
**kept** — Sửa tận gốc ở agent AMP-08 (probe gọi AMCL request_nomotion_update sau initialpose, S0039 agent); E2E lượt 39 xanh cả năm bài, AMP-05 lệch ≤ 0,09 m

_Đóng 2026-12-29T17:55:29Z · commit `d1f3492`_

## Đã nâng thành
AMP-08
