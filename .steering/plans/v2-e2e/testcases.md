---
plan: v2-e2e
milestone: M3
status: frozen
created: 2026-12-15T18:30:27Z
covers: [EXT-46]
adr: [0030]
requirements:
  - <điền nguồn yêu cầu>
locked: 2026-12-15T18:31:03Z
---

# v2-e2e · testcases — LÀM SAO BIẾT XONG

## EXT-46 · [I] · E2E bật/đổi/gỡ gói qua API

- **Tiền đề:** hạ tầng `mechops-e2e`, binary đã build, tenant `e2e`, đồ thị `s0..s29`.
- **Thao tác:** như spec §2.
- **Mong đợi:** loại task hiện/mất theo file gói; hai task `done`; robot ở node đích; chủ traffic đổi
  (epoch tăng); không vi phạm "hai robot một đoạn" từ cả lease lẫn vị trí; pid kernel không đổi.
- **Bằng chứng:** `GET /task-types`, `GET /tasks/{id}` (Coord API), `GET /packages` (chủ traffic),
  dòng vị trí `sim-robot`, lease MQTT; log các tiến trình in ra khi đỏ.
- **Tên test:** `ext46_bat_doi_go_goi_qua_api`

## ID đề xuất thêm vào catalog

- chưa có (EXT-46 đã thêm cùng ADR-0030).
