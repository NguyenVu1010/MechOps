---
plan: v2-e2e
milestone: M3
status: answered
created: 2026-12-15T18:30:27Z
covers: [EXT-46]
adr: [0030]
requirements:
  - <điền nguồn yêu cầu>
answered: 2026-12-15T18:30:58Z
questions: 3
---

# v2-e2e · clarify — CHƯA RÕ CÁI GÌ

> Founder đã chốt bốn câu lớn ở ADR-0030 (2026-12-16). Câu còn lại tự điền theo uỷ quyền.

### 1. Harness chạy ở đâu?
**Đáp:** container dựng từ `docker/dev.Dockerfile` của robotics-backend (cùng toolchain Rust), compose
riêng `e2e/compose.yml` (project `mechops-e2e`). Máy dev được trỏ volume cargo sang volume của
robotics-backend (`E2E_CARGO_TARGET`, `E2E_CARGO_HOME`) để khỏi build lại kernel. Loại thêm toolchain
Rust vào container dev repo chính: repo chính chỉ có Python/Go và không có mã sản phẩm.

### 2. Kiểm "không đâm" bằng gì?
**Đáp:** hai nguồn độc lập: lease trên MQTT (hai lease còn hạn chồng đoạn) và vị trí thật do robot giả
báo (hai robot cùng đoạn). Loại chỉ đọc DB: DB là thứ kernel tự ghi, không phải thứ robot nhận.

### 3. Thời gian chạy?
**Đáp:** ≤ 3 phút cho bài (lease ttl 1 s, bước 300 ms). Build lần đầu có thể lâu hơn; không tính.
