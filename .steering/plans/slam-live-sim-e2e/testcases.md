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

# slam-live-sim-e2e · testcases — LÀM SAO BIẾT XONG

> Đây là **thiết kế test**, không phải danh sách ID. Danh sách ID là
> `docs/product/05-test-catalog.md` — nguồn sự thật duy nhất, đừng chép lại.
> Mỗi mục dưới đây là một ID trong `covers:` của spec.md.

## <TEST-ID> · [tầng] · <mô tả ngắn từ catalog>

- **Tiền đề:** <trạng thái ban đầu, fixture, dữ liệu cần có>
- **Thao tác:** <làm gì để kích hoạt>
- **Mong đợi:** <quan sát được từ bên ngoài, không phải 'không lỗi'>
- **Bằng chứng:** <dòng log nào, hàng nào trong DB, event nào>
- **Tên test:** `Test<ID bỏ gạch>_<MôTả>`

## ID đề xuất thêm vào catalog

> Hành vi feature này cần canh mà catalog chưa có ID. Thêm vào
> `05-test-catalog.md` + `CATALOG` của `track.py` CÙNG một commit
> (quy tắc catalog #3) TRƯỚC khi dùng — `./mo trace` sẽ chặn nếu quên.

- <chưa có / hoặc: OTA-13 — [I] — mô tả hành vi>
