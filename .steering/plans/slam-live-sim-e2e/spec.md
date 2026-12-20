---
plan: slam-live-sim-e2e
milestone: M3
status: locked
created: 2026-12-20T05:45:43Z
contract: []
supersedes: []
branch: feat/slam-e2e
reviewed:
reviewed_why:
closed:
closed_as:
why_closed:
covers: [SLM-01]
adr: [0031, 0032, 0034]
requirements:
  - ADR-0032 Môi trường ảo
  - ADR-0031 bước 5g
  - docs/product/05-test-catalog.md SLM-01
locked: 2026-12-20T05:45:47Z
---

# slam-live-sim-e2e · spec — CÁI GÌ

## Hành vi mong đợi
1. Admin nạp gói `slam-mapping` (đã ký) vào Kho và bật nó cho nhóm robot **trên trang Kho gói**, nhập
   `edgeEndpoint` ở form cấu hình (APP-23).
2. Platform đẩy gói: `robot-bridge` xuống agent robot, `edge-bridge` + `slam` + `mapper` xuống agent máy
   edge. Container chạy với cert gói do agent xin, không chép cert bằng tay.
3. Robot Gazebo chạy một vòng thế giới kho; cảm biến đi trực tiếp (không phải bag) qua cặp bridge tới SLAM.
4. Đóng phiên → robotics-backend có `{mapId}` (lưới 2D) và `{mapId}-3d` (`glb`), version 1.
5. Platform tự kéo hai bản đồ; trang bản đồ đang mở trên trình duyệt hiện bản đồ mới, không tải lại trang.
6. Lưới 2D khớp tường và kệ thật của thế giới Gazebo, IoU ≥ ngưỡng.

## Ngoài scope
- Mở/đóng phiên quét từ giao diện: đường lệnh chưa có, chờ founder chọn. Ở đây bài test gọi API phiên
  ngay trên máy edge.
- Nhiều robot (SLM-02), đứt mạng (SLM-05), băng thông (SLM-11), pose thời gian thực (SLM-10).
- Robot tự khám phá: robot đi theo lộ trình có sẵn của `graph_slam`.
- Sửa repo `graph_slam` (chỉ đọc).

## Nguồn yêu cầu
ADR-0031 (E2E bước 2), ADR-0032 (môi trường ảo), ADR-0034 (cert, cấu hình theo tenant), catalog SLM-01.
