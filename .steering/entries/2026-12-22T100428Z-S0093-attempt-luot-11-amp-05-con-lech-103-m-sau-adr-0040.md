---
id: S0093
date: 2026-12-22T10:04:28Z
kind: attempt
outcome: superseded
title: "Lượt 11: AMP-05 còn lệch 1,03 m sau ADR-0040; test ghi log kịch bản ra file và đo lệch theo từng chặng"
decision: ""
reversible: yes
deciders: agent
revisit: 
area: infra
plan: explore-e2e
milestone: M3
test_ids: [AMP-05]
supersedes: []
branch: "feat/slam-e2e"
commit: a7d5621
evidence: "docs/evidence/ci/2026-12-22T100321Z-5af033d"
promoted_to: "ADR-0040"
source: agent
---

# S0093 · Lượt 11: AMP-05 còn lệch 1,03 m sau ADR-0040; test ghi log kịch bản ra file và đo lệch theo từng chặng

## Vì sao đụng tới
lượt 11: EXP-01, EXP-02 xanh; gói nhận ra robot không ở gốc bản đồ SLAM (tb3_1 ở (3.30, -0.91, -2.65)); AMP-05 tb3-1 lệch 1,03 m (lượt 10: 4 m)

## Tin rằng
log kịch bản chỉ in khi test chạy kịch bản đỏ: không thấy số đo kho-2, không biết lệch có từ vị trí khai, từ kho-2 hay từ lúc nạp lại kho-1

## Đã cân nhắc
- <phương án khác đã nghĩ tới — và vì sao không chọn. Không có thì ghi rõ: 'không có phương án nào khác'>

## Đã làm
- log() ghi thêm e2e/out/explore/scenario.txt
- log lệch của vị trí khai xuất phát kho-2 và vị trí trên kho-2 so với vị trí thật

## Bằng chứng
<quan sát đã kết luận: file:dòng, output lệnh, dòng log — không phải cảm nhận>

## Kết luận
**superseded** — AMP-05 lệch được sửa bởi ADR-0040 (agent S0031) và phân công frontier ADR-0041..0045; xanh lượt 31

_Đóng 2026-12-22T15:24:46Z · commit `17380d8`_

## Đã nâng thành
ADR-0040
