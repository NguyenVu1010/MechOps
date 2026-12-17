---
plan: slam-e2e-headless
milestone: M3
status: frozen
created: 2026-12-17T19:08:37Z
covers: [SLM-30]
adr: [0032, 0030]
requirements:
  - docs/adr/0032-pipeline-ban-do-slam-tap-trung.md
  - docs/adr/0030-e2e-repo-chinh.md
locked: 2026-12-17T19:09:15Z
---

# slam-e2e-headless · plan — LÀM THẾ NÀO

## 1. Delta hợp đồng `specs/`
Không có.

## 2. State machine
Không có state mới; dùng phiên quét của gói (`open → closing → done|failed`).

## 3. Ma trận thất bại
| Hỏng ở đâu | Lúc nào | Hành vi mong đợi | Test ID |
|---|---|---|---|
| bridge không nối | trước phiên | test đỏ, nói topic không tới edge | SLM-30 |
| SLAM/mapper lỗi | khi đóng phiên | phiên `failed` → test đỏ kèm `error` của phiên | SLM-30 |
| kernel từ chối nạp | khi đóng phiên | phiên `failed` mã của bộ nạp | SLM-30 |
| mất điện, disk đầy, lệch giờ | — | ngoài scope (SLM-05, SLM-13) | — |

## 4. Chia tầng test
SLM-30 [I] (E2E repo chính).

## 5. Đường ranh module
- `e2e/compose.yml`: service profile `map` (`map-certs`, `map-edge`, `map-robot`, `map-robot-ros`,
  `map-slam`, `map-mapper`, `map-kernel`, `map-test`). Image gói build từ `E2E_PK_DIR`; kernel chạy binary
  đã build trong volume cargo của runner.
- `e2e/map/`: `kernel.sh` (cert Coord API, file gói, chạy `rbe-service`), `robot_play.sh` (phát bag khi
  test ra hiệu), `clock.py`, `test_map_pipeline.py`.
- `tools/e2e.sh`: thêm phần `map`, ghi chung `e2e/out/last.txt`, dọn service sau khi chạy.
- Không sửa repo đội.

## 6. Quyết định cần ADR
Không có (giàn test trong khuôn ADR-0030; không thư viện mới).
