---
plan: explore-e2e
milestone: M3
status: locked
created: 2026-12-22T07:13:25Z
covers: [EXP-01, EXP-02, AMP-05]
adr: [0037, 0038]
requirements:
  - "ADR-0037, ADR-0038; mục tiêu founder 2026-12-22"
locked: 2026-12-22T07:15:10Z
---

# explore-e2e · tasks — THỨ TỰ

> Task ≤ nửa ngày, mỗi task ≥1 test ID. Task không có ID = task không hợp lệ.
> **Dấu tích do máy điền** (`./mo steer plan sync`): task xanh khi MỌI test ID
> của nó đã pass trong tracker. Tick tay sẽ bị `./mo trace` chặn — đó là
> cách tasks.md biến thành nguồn 'đã xong' thứ hai và nói dối.

- [x] T1 — image `e2e/explore-sim`: 3 TB3, Nav2 nhẹ, slam_toolbox, amcl, explore_lite tạm dừng lúc lên, ghi vị trí thật · `EXP-01`
- [x] T2 — compose profile `explore` + script: Postgres timescale 2 DB, EMQX của platform, platform, rbe, agent + ros2-probe, gói explore-maps · `EXP-01`
- [x] T3 — test: đăng nhập, mở/đóng phiên, đo phủ và lệch tường so với `tb3_sandbox.pgm` · `EXP-01`
- [x] T4 — test: SSE ảnh xem trước và pose so với vị trí thật · `EXP-02`
- [ ] T5 — test: quét bản hai, chọn lại bản đầu, robot định vị, khởi động lại platform · `AMP-05`
- [ ] T6 — `tools/e2e.sh` suite `explore`, README e2e, tracker · `EXP-01`, `EXP-02`, `AMP-05`
