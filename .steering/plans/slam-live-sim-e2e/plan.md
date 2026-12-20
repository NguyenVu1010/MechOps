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

# slam-live-sim-e2e · plan — LÀM THẾ NÀO

## 1. Delta hợp đồng `specs/`
<field/topic/message nào đổi; field mới phải optional>

## 2. State machine
<state → sự kiện → state; ghi SQLite lúc nào>

## 3. Ma trận thất bại

| Hỏng ở đâu | Lúc nào | Hành vi mong đợi | Test ID |
|---|---|---|---|
| mất điện |  |  |  |
| mất mạng |  |  |  |
| disk đầy |  |  |  |
| lệch giờ |  |  |  |

## 4. Chia tầng test
<ID nào [U] / [I] / [H]>

## 5. Đường ranh module
<code mới nằm đâu, vì sao không nằm chỗ khác>

## 6. Quyết định cần ADR
<liệt kê, hoặc ghi rõ 'không có'>
