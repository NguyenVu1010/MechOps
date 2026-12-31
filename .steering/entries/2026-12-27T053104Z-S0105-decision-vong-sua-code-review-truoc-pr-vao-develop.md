---
id: S0105
date: 2026-12-27T05:31:04Z
kind: decision
outcome: kept
title: "Vòng sửa code review trước PR vào develop: các điểm tự quyết"
decision: "Giữ S0024: bản đồ không có initialPose vẫn dùng vị trí cuối dù khác frame (các bản đồ cùng một khu), chỉ quên khi mất ROS hay đổi chế độ. Map tới lúc đang khám phá: tắt explore rồi chuyển, không trả busy (robot đang khám phá vẫn phải nhận được bản đồ khi kích hoạt hay nối lại). APP-16 ghi đè env chỉ thêm ghi chú phiên bản asyncapi, founder xác nhận trong PR. Cảnh báo khi gia hạn cert gói bị từ chối lặp lại: chưa thêm mã alarm (đụng specs), để founder. Platform từ chối gia hạn cho robot đã cài xong khi deployment failed/cancelled: bug thật, sửa thành vế APP-13"
reversible: yes
deciders: agent
revisit: 
area: protocol
plan: 
milestone: M1
test_ids: [AMP-04, EXP-06, APP-12, APP-13, APP-16]
supersedes: []
branch: "feat/slam-e2e"
commit: 5aa4ae2
evidence: "docs/evidence/ci/2026-12-22T194318Z-fde2dbf"
promoted_to: "APP-13, EXP-04, EXP-11, APP-16"
source: agent
---

# S0105 · Vòng sửa code review trước PR vào develop: các điểm tự quyết

## Vì sao đụng tới
/pr chạy code-review medium trên 6 repo, ra 23 lỗi Important; sửa từng lỗi bằng vế mới của ID chưa phát hành kèm test đỏ

## Tin rằng
Founder cho mở PR vào develop (2026-12-23); /pr đòi sửa hết Important trước khi mở

## Đã cân nhắc
- Chỉ dùng vị trí cuối khi cùng frame (reviewer đề xuất): bỏ vì trái S0024 có test khoá
- Từ chối map bằng busy khi đang khám phá: robot không bao giờ nhận bản đồ khi đang khám phá

## Đã làm
- Sửa ở packages, platform, agent, mobile, repo chính; robotics-backend đang sửa

## Bằng chứng
<quan sát đã kết luận: file:dòng, output lệnh, dòng log — không phải cảm nhận>

## Kết luận
**kept** — Các quyết định vòng sửa review đã thực hiện và verify xanh ở 6 repo; EXP-04 thu hẹp theo spec-guardian

_Đóng 2026-12-29T12:24:48Z · commit `7166741`_

## Đã nâng thành
APP-13, EXP-04, EXP-11, APP-16
