---
plan: explore-e2e
milestone: M3
status: locked
created: 2026-12-22T07:13:25Z
covers: [EXP-01, EXP-02, AMP-05]
adr: [0037, 0038]
requirements:
  - "ADR-0037, ADR-0038; mục tiêu founder 2026-12-22"
locked: 2026-12-22T07:15:07Z
---

# explore-e2e · testcases — LÀM SAO BIẾT XONG

> Đây là **thiết kế test**, không phải danh sách ID. Danh sách ID là
> `docs/product/05-test-catalog.md` — nguồn sự thật duy nhất, đừng chép lại.
> Mỗi mục dưới đây là một ID trong `covers:` của spec.md.

## EXP-01 · [I] · 3 robot mô phỏng tự quét bản đồ mới từ dashboard

- **Tiền đề:** hạ tầng profile `explore` lên; agent enroll; 3 robot ở toạ độ spawn, explore tạm dừng; chưa có
  bản đồ `kho-1`.
- **Thao tác:** đăng nhập admin, `POST /v1/scans {mapId: kho-1, robots: [3 × {deviceId, start}]}`; chờ khám phá
  (≤ 6 phút, hoặc ảnh xem trước không đổi 30 s); `POST /v1/scans/{id}/stop`.
- **Mong đợi:** SSE `scan` có `state=done`; robotics-backend có `kho-1` version 1 `ros-occupancy`; platform
  `/v1/maps` có `kho-1` (`source=coord`); phủ ≥ 85 %, lệch tường (trung vị) ≤ 0,15 m so với `tb3_sandbox.pgm`.
- **Bằng chứng:** log test in phủ, trung vị và p90 lệch, số ô; file bản đồ tải về lưu `e2e/out/explore/`.
- **Tên test:** `exp01_three_robots_scan_new_map`

## EXP-02 · [I] · trong lúc quét: ảnh xem trước và vị trí

- **Tiền đề:** phiên `kho-1` đang mở (cùng lượt với EXP-01).
- **Thao tác:** đọc SSE suốt lúc quét; đọc file vị trí thật của sim.
- **Mong đợi:** ≥ 2 sự kiện `scan` loại `preview`, mọi khoảng cách liên tiếp ≤ 10 s; mỗi robot có `pose` với
  khoảng cách liên tiếp ≤ 2 s, `frame = kho-1`, lệch ≤ 0,3 m so với vị trí thật cùng thời điểm (nội suy); số
  version của `kho-1` trên robotics-backend vẫn 0 trước khi kết thúc quét.
- **Bằng chứng:** log test in khoảng cách lớn nhất giữa hai ảnh, giữa hai pose mỗi robot, lệch lớn nhất.
- **Tên test:** `exp02_preview_and_poses_while_scanning`

## AMP-05 · [I] · chọn lại bản đầu trong Settings

- **Tiền đề:** EXP-01 xong (`kho-1` đang dùng vì phiên `done` tự thành bản đang dùng).
- **Thao tác:** quét `kho-2` như EXP-01 (vị trí xuất phát là vị trí hiện tại của robot); `PUT /v1/active-map
  {mapId: kho-1}`; chờ; dừng và chạy lại `mechops-server`; `GET /v1/active-map`.
- **Mong đợi:** SSE `active-map` = `kho-1`; `active-map-robot` `result=done` cho cả 3 robot; robotics-backend
  `GET /v1/tenants/{t}/active-map` = `kho-1`; `pose` của 3 robot `frame = kho-1`, lệch ≤ 0,3 m so với vị trí
  thật; sau khi khởi động lại platform `GET /v1/active-map` vẫn `kho-1`.
- **Bằng chứng:** log test in lệch vị trí từng robot sau khi định vị.
- **Tên test:** `amp05_reactivate_first_map`

## ID đề xuất thêm vào catalog

- chưa có
