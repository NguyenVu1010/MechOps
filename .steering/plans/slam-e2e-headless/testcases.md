---
plan: slam-e2e-headless
milestone: M3
status: locked
created: 2026-12-17T19:08:37Z
covers: [SLM-30]
adr: [0032, 0030]
requirements:
  - docs/adr/0032-pipeline-ban-do-slam-tap-trung.md
  - docs/adr/0030-e2e-repo-chinh.md
locked: 2026-12-17T19:09:18Z
---

# slam-e2e-headless · testcases — LÀM SAO BIẾT XONG

## SLM-30 · [I] · Bag → bridge → phiên quét → mapper → robotics-backend thật
- **Tiền đề:** Postgres, EMQX của E2E; kernel tenant `acme-map` bật gói `slam-mapping` với
  `maps-source@1`, cert gói `pkg-slam-mapping` (`O=acme-map`). Cặp bridge (robot `amr-01` miền 11, edge
  miền 12) với cert do CA gói của lượt ký.
- **Thao tác:** chờ `/amr_01/imu/data` tới edge; mở phiên `mapId` = `e2e-room-<epoch>`, robots
  `["amr-01"]`; ra hiệu cho robot phát 60 s bag; chờ phát xong; đóng phiên; chờ phiên kết thúc.
- **Mong đợi:** phiên `done`; `GET /v1/tenants/acme-map/maps` có `{mapId}` format `ros-occupancy` và
  `{mapId}-3d` format `glb`, cùng version 1; tải file: zip có `map.yaml` + `map.pgm` với ô chiếm, `glb`
  bắt đầu bằng magic `glTF`.
- **Bằng chứng:** output test trong `e2e/out/last.txt`; trạng thái phiên in khi đỏ.
- **Tên test:** `slm30_bag_to_backend_map_versions`

## ID đề xuất thêm vào catalog
- SLM-30 — đã thêm (2026-12-18).
