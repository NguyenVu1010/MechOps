---
id: S0110
date: 2026-12-30T08:28:42Z
kind: decision
outcome: kept
title: "AMP-05 bật lại bản đồ bằng giao diện Settings, trình duyệt fantoccini theo ADR-0031"
decision: "Không viết ADR mới: ADR-0031 (accepted) đã chọn fantoccini + Chromium headless + chromedriver cho E2E, chỉ trong e2e/. Bài AMP-05 đăng nhập dashboard thật (build từ bản clone platform, docker/dashboard.Dockerfile), vào Settings, bấm 'Dùng bản đồ này' ở dòng kho-1, chờ dấu 'Đang dùng', rồi /map phải chọn sẵn kho-1. Chromium + chromedriver chạy trong service riêng x-browser (Debian bookworm ghim digest) thay vì nhét vào image runner (image runner là dev.Dockerfile của robotics-backend); vẫn đúng công cụ ADR-0031 chọn."
reversible: yes
deciders: agent+founder
revisit: 
area: flow
plan: 
milestone: M1
test_ids: [AMP-05]
supersedes: []
branch: "feat/slam-e2e"
commit: f78798c
evidence: "docs/evidence/ci/2026-12-30T073140Z-64291d3"
promoted_to: "AMP-05"
source: agent
---

# S0110 · AMP-05 bật lại bản đồ bằng giao diện Settings, trình duyệt fantoccini theo ADR-0031

## Vì sao đụng tới
Catalog AMP-05 ghi 'trong Settings bật lại bản đồ đầu' nhưng E2E gọi thẳng PUT /v1/active-map; phần giao diện chỉ được chạy tay bằng Playwright trong demo 2026-12-23. Founder chọn thêm E2E giao diện (2026-12-30), đề xuất ban đầu là ADR mới cho Playwright.

## Tin rằng
<điền ở thì tin-là-đúng: 'tưởng rằng ...'>

## Đã cân nhắc
- Playwright: loại vì ADR-0031 đã loại (thêm toolchain thứ hai vào e2e/); cài chromium vào image runner: loại vì image đó thuộc repo robotics-backend; giữ API: loại vì yếu hơn catalog.

## Đã làm
- <file / lệnh cụ thể>

## Bằng chứng
<quan sát đã kết luận: file:dòng, output lệnh, dòng log — không phải cảm nhận>

## Kết luận
**kept** — E2E lượt 46 xanh: trình duyệt thật bấm 'Dùng bản đồ này' trong Settings, kho-1 mang dấu 'Đang dùng', /map chọn sẵn kho-1 v1; robot định vị lại lệch ≤ 0,06 m

_Đóng 2026-12-30T08:43:32Z · commit `ec36e95`_

## Đã nâng thành
AMP-05
