---
id: S0108
date: 2026-12-29T18:01:10Z
kind: decision
outcome: kept
title: "E2E siết theo spec-guardian trước PR repo chính"
decision: "AMP-05: chờ SSE active-map coordMapId kho-1 version 1; GET /v1/active-map trước và sau khởi động lại so đúng trường. EXP-01: bản sao source coord, coordVersion 1; catalog ghi rõ trung vị (đúng clarify 8 của plan explore-e2e, không siết p90 vì p90 0,16 m với bản gộp đúng theo ADR-0037). EXP-02: POST /v1/scans phải trả frame, tin scan state mang đúng frame đó; vị trí đo từ pose đầu theo frame phiên, pose đó ≤ 20 s sau khi mở phiên (thêm vào catalog), thay cho bỏ mù 20 s."
reversible: yes
deciders: agent
revisit: 
area: infra
plan: 
milestone: M1
test_ids: [EXP-01, EXP-02, AMP-05]
supersedes: []
branch: "feat/slam-e2e"
commit: eb08eec
evidence: "docs/evidence/ci/2026-12-29T175513Z-d1f3492"
promoted_to: "EXP-01, EXP-02, AMP-05"
source: agent
---

# S0108 · E2E siết theo spec-guardian trước PR repo chính

## Vì sao đụng tới
spec-guardian FAIL trên feat/slam-e2e: AMP-05 không kiểm dashboard đổi bản (SSE active-map) và kiểm platform bằng contains; EXP-01 bản sao chỉ kiểm tồn tại, tường chỉ kiểm trung vị mà catalog không ghi; EXP-02 bỏ mù 20 s đầu, frame ảnh xem trước không kiểm.

## Tin rằng
<điền ở thì tin-là-đúng: 'tưởng rằng ...'>

## Đã cân nhắc
- Siết tường theo p90 ≤ 0,15: lượt 35 p90 0,29 m với SLAM trôi, E2E thêm nhạy mà không thêm ý nghĩa ngoài clarify đã chốt. Bỏ hẳn mốc 20 s: lúc mở phiên robot còn báo theo frame cũ là đúng (S0038), không đo được.

## Đã làm
- <file / lệnh cụ thể>

## Bằng chứng
<quan sát đã kết luận: file:dòng, output lệnh, dòng log — không phải cảm nhận>

## Kết luận
**kept** — E2E lượt 43 xanh với assert siết: SSE active-map, platform đúng trường trước/sau khởi động lại, bản sao v1 source coord, pose theo frame phiên ≤ 20 s

_Đóng 2026-12-30T06:56:29Z · commit `f00d215`_

## Đã nâng thành
EXP-01, EXP-02, AMP-05
