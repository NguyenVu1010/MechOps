---
id: S0112
date: 2026-12-30T09:46:16Z
kind: discovery
outcome: open
title: "E2E lượt 49: SLAM của tb3-1, tb3-3 trôi 2 m trong phiên quét thứ hai, AMP-05 đỏ"
decision: "Chưa sửa vì chưa tái hiện được (troubleshoot). Chạy lại một lượt để xem có lặp; nếu lặp thì giữ lại vị trí thật khi đỏ và mở ID bug theo bug-to-test. EXP-01 chỉ kiểm chất lượng bản đầu nên không bắt được SLAM hỏng ở phiên thứ hai: ghi nhận, đề xuất founder thêm ID kiểm phiên thứ hai."
reversible: yes
deciders: agent
revisit: 
area: flow
plan: 
milestone: M1
test_ids: [AMP-05, EXP-01]
supersedes: []
branch: "feat/slam-e2e"
commit: 6a1c1cf
evidence: "docs/evidence/ci/2026-12-30T094500Z-6a1c1cf"
promoted_to: ""
source: agent
---

# S0112 · E2E lượt 49: SLAM của tb3-1, tb3-3 trôi 2 m trong phiên quét thứ hai, AMP-05 đỏ

## Vì sao đụng tới
Lượt 49 (mã 6440050 + assert active.mapId): EXT-46, SLM-30, EXP-01, EXP-02 xanh; AMP-05 đỏ vì tb3-1 dịch 0,34 m khi quay. Nguyên nhân sâu hơn: phiên kho-2 xuất phát đúng (lệch ≤ 0,07 m) nhưng trong phiên tb3-1 trôi tới 2,49 m, tb3-3 1,93 m (tb3-2 0,15 m); bản kho-2 có 1606 ô tường so với 780 của kho-1 (tường chồng đôi); bật lại kho-1 thì AMCL được mồi ở vị trí đã trôi nên lệch 3,4 m và 2,9 m. Phần giao diện AMP-05 chạy đúng (kho-2 trước, kho-1 sau, đổi qua SSE). Log slam_toolbox không có cảnh báo; dữ liệu vị trí thật bị xoá cùng volume khi dọn. Lượt 43–48 phiên kho-2 lệch ≤ 0,14 m: lỗi lúc có lúc không. Log lưu ở scratchpad e2e49-out.

## Tin rằng
<điền ở thì tin-là-đúng: 'tưởng rằng ...'>

## Đã cân nhắc
- Nới ngưỡng AMP-05: loại, che lỗi thật; chạy lại tới khi xanh mà không ghi: loại.

## Đã làm
- <file / lệnh cụ thể>

## Bằng chứng
<quan sát đã kết luận: file:dòng, output lệnh, dòng log — không phải cảm nhận>

## Kết luận
<điền khi đóng>

## Đã nâng thành
<điền khi đóng: test ID / ADR-00NN / dòng trong skill nào / none>
