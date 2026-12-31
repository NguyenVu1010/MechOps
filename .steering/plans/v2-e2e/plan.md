---
plan: v2-e2e
milestone: M3
status: frozen
created: 2026-12-15T18:30:27Z
covers: [EXT-46]
adr: [0030]
requirements:
  - <điền nguồn yêu cầu>
locked: 2026-12-15T18:31:00Z
---

# v2-e2e · plan — LÀM THẾ NÀO

## 1. Delta hợp đồng `specs/`, `api/`
Không có.

## 2. State machine
Không có (harness).

## 3. Ma trận thất bại

| Hỏng ở đâu | Lúc nào | Hành vi mong đợi | Test ID |
|---|---|---|---|
| đổi chủ `traffic@1` | robot đang chạy | không đâm, chạy tiếp tới đích | EXT-46 |
| gói bị gỡ | sau khi task xong | loại task mất khỏi danh mục | EXT-46 |
| thiếu binary/biến môi trường | khởi động | test đỏ, thông báo thiếu gì | EXT-46 |
| mất điện / disk đầy / lệch giờ | — | ngoài bước 1 | — |

## 4. Chia tầng test
EXT-46 [I], Rust, `e2e/tests/ext46_goi_qua_api.rs`.

## 5. Đường ranh module
`e2e/Cargo.toml` (crate riêng, không workspace chung), `e2e/src/lib.rs` (tiến trình con, client mTLS,
người quan sát), `e2e/tests/`, `e2e/compose.yml`, `e2e/build.sh`, `e2e/run.sh`; `./mo e2e` gọi
`tools/e2e.sh` trên host. Tracker: `track.py --cargo`.

## 6. Quyết định cần ADR
Không có (ADR-0030).
