---
plan: v2-e2e
milestone: M3
status: frozen
created: 2026-12-15T18:30:27Z
contract: []
supersedes: []
branch: feat/v2-e2e
reviewed:
reviewed_why:
closed: 2026-12-15T18:58:29Z
closed_as: frozen
why_closed: "bước 1 ADR-0030 xong: khung E2E + EXT-46 xanh"
covers: [EXT-46]
adr: [0030]
requirements:
  - <điền nguồn yêu cầu>
locked: 2026-12-15T18:30:58Z
---

# v2-e2e · spec — CÁI GÌ

Bước 1 của E2E bản 2 (ADR-0030): bộ khung E2E đầu tiên của hệ, ở `e2e/`, và bài EXT-46.

## Hành vi mong đợi
1. `./mo e2e` dựng Postgres + EMQX (mTLS, cấu hình `it` của robotics-backend), build `rbe-service`,
   `it-certs`, `e2e-certs`, `sim-robot` (robotics-backend) và `goi-mau` (mechops-packages) từ bản clone
   cạnh repo chính (`E2E_RB_DIR`, `E2E_PK_DIR`; mặc định `../mechops-*`), rồi chạy test Rust trong
   `e2e/` và đưa kết quả vào tracker repo chính (`track.py --cargo`).
2. Bài `ext46_*` (kernel chạy liên tục, không khởi động lại):
   - nạp đồ thị đường thẳng `s0..s29`, sổ robot hai robot, file gói chỉ có bốn gói mặc định (traffic là
     `coord-traffic`; binary chạy được cả `coord-traffic-b`);
   - chạy `goi-mau` và hai `sim-robot`; trước khi bật, `goi.di-toi` không có trong `GET /task-types`;
   - ghi file gói thêm `goi-mau` → loại `goi-mau.di-toi` hiện kèm `paramsSchema` (form);
   - platform tạo hai task (robot-000 từ s0 tới n20, robot-001 từ s4 tới n26: hai tuyến chồng nhau);
   - khi cả hai robot đã đi được ít nhất hai đoạn, ghi file đổi `traffic@1` sang `coord-traffic-b`;
     chờ chủ mới (epoch tăng);
   - cả hai task tới `done`; robot dừng ở đúng node đích;
   - người quan sát (MQTT) nghe mọi lease: không lúc nào hai robot cùng giữ lease còn hạn trên một đoạn;
     theo dõi vị trí từ stdout `sim-robot`: không lúc nào hai robot đứng cùng đoạn;
   - ghi file gỡ `goi-mau` → `goi-mau.di-toi` biến mất khỏi `GET /task-types`;
   - pid `rbe-service` không đổi suốt bài.
3. Thiếu biến môi trường/binary → test đỏ với thông báo rõ (không bỏ qua).

## Ngoài scope
- Platform, dashboard, trình duyệt, agent thật (bước 2, EXT-44).
- Chạy trên CI (Actions đang tắt; luật dev local 2026-12-14). Workflow thêm khi Actions trở lại.

## Nguồn yêu cầu
ADR-0030; catalog EXT-46; ADR-0019 (E2E ở repo chính).
