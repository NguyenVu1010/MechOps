---
id: S0066
date: 2026-12-17T12:39:37Z
kind: decision
outcome: kept
title: "Quy ước tên tiếng Anh cho mọi thành phần ứng dụng; gói ban-do-slam đổi id thành slam-mapping"
decision: "Mọi định danh trong ứng dụng dùng tiếng Anh: id gói, thành phần manifest, thư mục, module, file, hàm, biến, khoá cấu hình, mã lỗi, tên container/image, chuỗi log và thông báo lỗi người dùng thấy; tên test slmNN_<english>. Giữ tiếng Việt: tài liệu, plan/spec/clarify trong .steering, mục steering, commit message, mô tả test ID trong catalog; comment trong mã nên tiếng Anh. Gói của ADR-0032 (ban-do-slam) có id slam-mapping; ADR-0032 bất biến nên giữ tên cũ trong văn bản, catalog nhóm U ghi chú đổi tên. Nhánh mechops-packages feat/ban-do-slam đổi thành feat/slam-mapping; tên plan .steering ban-do-slam giữ (tài liệu, không xoá thư mục plan)"
reversible: yes
deciders: founder
revisit: 
area: flow
plan: 
milestone: M1
test_ids: [SLM-14, SLM-22]
supersedes: []
branch: "feat/ban-do-slam"
commit: a74778b
evidence: "docs/evidence/ci/2026-12-15T185722Z-2f7b39f"
promoted_to: "none"
source: agent
---

# S0066 · Quy ước tên tiếng Anh cho mọi thành phần ứng dụng; gói ban-do-slam đổi id thành slam-mapping

## Vì sao đụng tới
Founder yêu cầu 2026-12-17 giữa đợt dựng gói bản đồ SLAM ở mechops-packages

## Tin rằng
Tên định danh tiếng Anh dễ đọc cho người ngoài và công cụ; tài liệu vẫn viết tiếng Việt

## Đã cân nhắc
- Giữ tên tiếng Việt tới khi phát hành: đổi muộn tốn hơn, tên đã vào manifest/registry thì khó đổi

## Đã làm
- Catalog repo chính và mechops-packages: SLM-07, SLM-20, SLM-22, tiêu đề nhóm U dùng slam-mapping
- mechops-packages: packages/slam-mapping, thành phần mapper/slam, script run_slam.sh, run_graph_slam.sh

## Bằng chứng
Tin nhắn founder qua điều phối viên, 2026-12-17

## Kết luận
**kept** — Founder chốt 2026-12-17; catalog nhóm U và mechops-packages đã đổi theo, trace OK

_Đóng 2026-12-17T12:39:50Z · commit `a74778b`_

## Đã nâng thành
none
