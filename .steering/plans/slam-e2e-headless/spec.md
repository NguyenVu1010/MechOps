---
plan: slam-e2e-headless
milestone: M3
status: frozen
created: 2026-12-17T19:08:37Z
contract: []
supersedes: []
branch: feat/slam-e2e
reviewed:
reviewed_why:
closed: 2026-12-17T19:30:45Z
closed_as: frozen
why_closed: "SLM-30 xanh trên 93970ba; spec-guardian PASS vòng 2, test-auditor PASS phần code, evidence đã ghi"
covers: [SLM-30]
adr: [0032, 0030]
requirements:
  - docs/adr/0032-pipeline-ban-do-slam-tap-trung.md
  - docs/adr/0030-e2e-repo-chinh.md
locked: 2026-12-17T19:09:11Z
---

# slam-e2e-headless · spec — CÁI GÌ

## Hành vi mong đợi
Bag ghi sẵn (ROOM-01 của graph_slam) phát trên "robot" `amr-01` (miền ROS 11). Image thật của gói
`slam-mapping` (bridge robot, bridge edge, `slam` có API phiên quét, `mapper`) cùng robotics-backend thật
(`rbe-service`) chở dữ liệu tới bản đồ:

- topic cảm biến tới edge dưới `/amr_01/…` qua zenoh mTLS;
- mở phiên trên `mapId` mới với robot `amr-01`, phát bag, đóng phiên → phiên `done`;
- robotics-backend có `{mapId}` (`ros-occupancy`) và `{mapId}-3d` (`glb`) version 1, tải về được, đúng
  định dạng, lưới có ô chiếm.

Chạy bằng `./mo e2e` (mặc định chạy mọi bài; `E2E_SUITES=map` chỉ chạy bài này).

## Ngoài scope
- Agent, platform, dashboard, Gazebo: SLM-01 (cần E2E bước 2, ADR-0030).
- Cách ly tenant trên zenoh (SLM-06) và địa chỉ edge thật cho robot (S0005 của mechops-packages).
- Nhiều robot (SLM-02), đo băng thông (SLM-11).

## Nguồn yêu cầu
ADR-0032 (pipeline bản đồ), ADR-0030 (E2E ở repo chính). Founder đồng ý hướng "bài tích hợp đường dữ
liệu không qua giao diện" ngày 2026-12-18.
