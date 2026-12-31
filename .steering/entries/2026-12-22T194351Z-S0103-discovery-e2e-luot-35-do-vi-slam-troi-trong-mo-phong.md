---
id: S0103
date: 2026-12-22T19:43:51Z
kind: discovery
outcome: kept
title: "E2E lượt 35 đỏ vì SLAM trôi trong mô phỏng, không phải probe S0038"
decision: "Chạy lại cùng mã: lượt 36 xanh cả ba. Lượt 35 tường dày p90 0,16 m (kho-1) và 0,29 m (kho-2), lượt 36 chỉ 0,05 m; lệch xuất phát kho-2 bằng vị trí SLAM cuối kho-1 vì AMCL mồi tại đó và robot đứng yên. Ghi nhận E2E nhạy với SLAM trôi (như lượt 30); chưa đổi ngưỡng"
reversible: yes
deciders: agent
revisit: 
area: infra
plan: 
milestone: M1
test_ids: [EXP-02, AMP-05]
supersedes: []
branch: "feat/slam-e2e"
commit: b009bcc
evidence: "docs/evidence/ci/2026-12-22T194318Z-fde2dbf"
promoted_to: "none"
source: agent
---

# S0103 · E2E lượt 35 đỏ vì SLAM trôi trong mô phỏng, không phải probe S0038

## Vì sao đụng tới
Sau sửa probe S0038, lượt 35 đỏ EXP-02 (tb3-1 lệch 0,308 m) và AMP-05 (tb3-1 lệch 0,54 m)

## Tin rằng
Phải tách lỗi mã khỏi độ trôi SLAM trước khi đổ cho thay đổi vừa làm

## Đã cân nhắc
- <phương án khác đã nghĩ tới — và vì sao không chọn. Không có thì ghi rõ: 'không có phương án nào khác'>

## Đã làm
- e2e/out/explore lượt 35 và 36; so scenario.txt

## Bằng chứng
<quan sát đã kết luận: file:dòng, output lệnh, dòng log — không phải cảm nhận>

## Kết luận
**kept** — Lượt 36 cùng mã xanh; nguyên nhân là SLAM trôi trong mô phỏng

_Đóng 2026-12-22T19:44:01Z · commit `b009bcc`_

## Đã nâng thành
none
