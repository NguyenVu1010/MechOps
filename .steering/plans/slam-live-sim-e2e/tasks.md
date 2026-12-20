---
plan: slam-live-sim-e2e
milestone: M3
status: draft
created: 2026-12-20T05:45:43Z
covers: [SLM-01]
adr: [0031, 0032, 0034]
requirements:
  - ADR-0032 Môi trường ảo
  - ADR-0031 bước 5g
  - docs/product/05-test-catalog.md SLM-01
---

# slam-live-sim-e2e · tasks — THỨ TỰ

> Task ≤ nửa ngày, mỗi task ≥1 test ID. Task không có ID = task không hợp lệ.
> **Dấu tích do máy điền** (`./mo steer plan sync`): task xanh khi MỌI test ID
> của nó đã pass trong tracker. Tick tay sẽ bị `./mo trace` chặn — đó là
> cách tasks.md biến thành nguồn 'đã xong' thứ hai và nói dối.

- [ ] T1 — Image Gazebo chạy `warehouse`, phát đủ lidar, IMU, odom; đo tốc độ và RAM · `SLM-01`
- [ ] T2 — Gazebo trực tiếp qua cặp bridge vào `slam` (chưa có agent): đóng phiên ra được lưới; chốt cách xử lý dấu giờ · `SLM-01`
- [ ] T3 — Hai máy dind với agent thật, enroll, kéo image từ registry nội bộ · `SLM-01`
- [ ] T4 — Nạp gói ký khoá tạm, bật gói từ trình duyệt, bốn thành phần chạy khoẻ · `SLM-01`
- [ ] T5 — Hàm IoU với `warehouse.sdf`, đo ba lượt, chốt ngưỡng rồi khoá testcases · `SLM-01`
- [ ] T6 — Nối toàn chuỗi tới trang bản đồ đang mở; bài xanh và đỏ đúng khâu khi cố ý làm hỏng · `SLM-01`
