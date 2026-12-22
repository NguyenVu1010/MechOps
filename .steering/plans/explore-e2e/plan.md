---
plan: explore-e2e
milestone: M3
status: locked
created: 2026-12-22T07:13:25Z
covers: [EXP-01, EXP-02, AMP-05]
adr: [0037, 0038]
requirements:
  - "ADR-0037, ADR-0038; mục tiêu founder 2026-12-22"
locked: 2026-12-22T07:15:03Z
---

# explore-e2e · plan — LÀM THẾ NÀO

## 1. Hợp đồng

Không đổi `specs/` hay `api/` của repo nào. E2E dùng hợp đồng đã có: platform `/v1/scans`, `/v1/active-map`,
`/v1/stream` (sự kiện `scan`, `pose`, `map`, `active-map`, `active-map-robot`); kênh C `coord/scan`, `coord/map`;
Package API `explore-session@1`, `maps-source@1`; ROS topic theo ADR-0037/0038.

## 2. State machine

Không có state machine mới. Lượt chạy đi tuần tự:
dựng hạ tầng → enroll agent → robot lên (explore tạm dừng) → quét `kho-1` (EXP-01, EXP-02 đo trong lúc quét)
→ quét `kho-2` → chọn lại `kho-1` (AMP-05) → khởi động lại platform → dọn.

## 3. Ma trận thất bại

| Hỏng ở đâu | Lúc nào | Hành vi mong đợi | Test ID |
|---|---|---|---|
| máy tải nặng, slam_toolbox kẹt `inactive` | robot lên | probe kích hoạt bù (S0023 agent); test chờ đủ 3 `map→odom` trước khi mở phiên | EXP-01 |
| robot không tới hết biên | khám phá | hết 6 phút thì kết thúc và đo; phủ thiếu → đỏ, in số đo | EXP-01 |
| map_merge sót từ lượt trước | mở phiên | sim và gói dựng mới mỗi lượt (`--force-recreate`, volume dọn) | EXP-01 |
| platform khởi động lại | sau AMP-05 | bản đang dùng đọc lại từ database | AMP-05 |
| mất điện, disk đầy, lệch giờ | — | không thuộc ba ID này (có ID riêng ở agent và backend) | — |

## 4. Chia tầng test

Cả ba [I] E2E trong một tệp `e2e/tests/explore_e2e.rs`. AMP-05 cần bản đồ của EXP-01, và EXP-02 đo trong
chính lượt quét của EXP-01, nên cả lượt chạy **một lần**: một bước dựng chung (`OnceCell` trên runtime riêng)
chạy trọn kịch bản và ghi lại mọi quan sát (sự kiện SSE có mốc giờ, vị trí thật, số đo bản đồ, trạng thái sau
khởi động lại). Ba hàm test `exp01_*`, `exp02_*`, `amp05_*` chờ bước đó rồi chỉ assert phần của ID mình, để
tracker tick từng ID và một ID đỏ không che hai ID kia.

## 5. Đường ranh module

- `MechOps/e2e/explore-sim/` — image robot mô phỏng (Dockerfile, launch, tham số Nav2 nhẹ, nút ghi vị trí thật).
  Ở repo chính vì là thế giới thử, không thuộc đội nào (ADR-0019).
- `MechOps/e2e/compose.yml` — profile `explore`: `x-postgres` (timescale), `x-emqx` (cấu hình platform),
  `x-platform`, `x-rbe`, `x-agent` (agent + ros2-probe), `x-maps` (gói), `x-sim`.
- `MechOps/e2e/explore/` — script khởi động từng thành phần (cert, enroll, fleet file, packages file).
- `MechOps/e2e/tests/explore_e2e.rs` + `tests/common/explore.rs` — client HTTP đăng nhập, đọc SSE, đo bản đồ.
- `tools/e2e.sh` — suite `explore` (bật bằng `E2E_SUITES`).
- Không sửa mã sản phẩm. Thấy bug ở repo đội → ID mới ở repo đó trước khi sửa (bug-to-test).

## 6. Quyết định cần ADR

Không có. Thư viện chỉ chạy trong image robot giả (Nav2, slam_toolbox, m-explore-ros2) đã có ở ADR-0037 mục 8.
Phía test dùng crate đã có trong `e2e/Cargo.toml` (tokio, reqwest, serde_json); đo bản đồ viết tay (đọc PGM,
flood fill, biến đổi khoảng cách hai lượt) — không thêm crate ảnh.
