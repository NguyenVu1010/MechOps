# MechOps — Test Status

> ⚙️ File này do `tools/testtrack/track.py` sinh — **không sửa tay**.
> Cập nhật: 2026-12-05T10:06:32Z · commit `dcb1edb` · **0/77 ✅** (0%)

> **Milestone đang mở: M1** — 0/16 ✅ · Việc tiếp theo: `PRV-01` [I] Enroll token hợp lệ

## A · Provisioning · M1 — 0/5 `░░░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ⬜ | PRV-01 | [I] | Enroll token hợp lệ | — | — |
| ⬜ | PRV-02 | [I] | Token đã dùng/hết hạn | — | — |
| ⬜ | PRV-03 | [I] | Cert tự gia hạn <30 ngày | — | — |
| ⬜ | PRV-04 | [I] | Cert hết hạn hoàn toàn | — | — |
| ⬜ | PRV-05 | [H] | Enroll Jetson+Pi <5 phút | — | — |

## B · ACL cách ly · M1 — 0/4 `░░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ⬜ | ACL-01 | [I] | Agent A publish topic B → từ chối | — | — |
| ⬜ | ACL-02 | [I] | Subscribe wildcard bị giới hạn | — | — |
| ⬜ | ACL-03 | [I] | Không cert → chặn tầng TLS | — | — |
| ⬜ | ACL-04 | [I] | Payload >64KB bị từ chối | — | — |

## C · Telemetry/offline · M1–M2 — 0/7 `░░░░░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ⬜ | TEL-01 | [U] | Test vectors validate đúng | — | — |
| ⬜ | TEL-02 | [I] | 24h không leak, seq liền | — | — |
| ⬜ | TEL-03 | [I] | LWT khi rút mạng | — | — |
| ⬜ | TEL-04 | [I] | Replay đúng seq/ts sau reconnect | — | — |
| ⬜ | TEL-05 | [I] | Buffer 24h+ downsample | — | — |
| ⬜ | TEL-06 | [I] | Clock skew >30s có event | — | — |
| ⬜ | TEL-07 | [H] | Field lạ không gây lỗi | — | — |

## D · Probe API · M2 — 0/6 `░░░░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ⬜ | PRB-01 | [U] | apiVersion sai → từ chối sạch | — | — |
| ⬜ | PRB-02 | [I] | AMR profile lên dashboard | — | — |
| ⬜ | PRB-03 | [I] | Probe chết → degraded, agent sống | — | — |
| ⬜ | PRB-04 | [I] | Probe restart không nhân đôi | — | — |
| ⬜ | PRB-05 | [I] | 2 probe Mode B hợp nhất inventory | — | — |
| ⬜ | PRB-06 | [H] | Kill node ROS thật → alarm ≤10s | — | — |

## J · Dashboard · M2 — 0/4 `░░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ⬜ | DSH-01 | [I] | Đăng nhập + RBAC admin/viewer | — | — |
| ⬜ | DSH-02 | [I] | Trạng thái realtime qua SSE | — | — |
| ⬜ | DSH-03 | [I] | Telemetry theo khoảng cho biểu đồ | — | — |
| ⬜ | DSH-04 | [I] | Dashboard cùng origin, cookie + SSE proxy | — | — |

## K · Quản lý robot · M2 — 0/5 `░░░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ⬜ | RBT-01 | [I] | Enroll token gắn nhóm/model mặc định | — | — |
| ⬜ | RBT-02 | [I] | Sửa robot + RBAC + audit | — | — |
| ⬜ | RBT-03 | [I] | Gỡ robot → thu hồi cert | — | — |
| ⬜ | RBT-04 | [I] | Bỏ qua device của gateway | — | — |
| ⬜ | RBT-05 | [I] | Gỡ đồng thời → agent vẫn bị thu hồi | — | — |

## L · Bản đồ 3D · M2 — 0/5 `░░░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ⬜ | MAP-01 | [I] | Tải bản đồ ROS pgm+yaml | — | — |
| ⬜ | MAP-02 | [I] | Pose realtime qua SSE theo tenant | — | — |
| ⬜ | MAP-03 | [I] | Tải model URDF zip an toàn | — | — |
| ⬜ | MAP-04 | [I] | Sai frame → không vẽ, cảnh báo | — | — |
| ⬜ | MAP-05 | [H] | 200 robot 3D ≥30 fps | — | — |

## E · OTA ⭐ · M3 — 0/12 `░░░░░░░░░░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ⬜ | OTA-01 | [I] | Deploy pass toàn state machine | — | — |
| ⬜ | OTA-02 | [I] | Health fail → tự rollback | — | — |
| ⬜ | OTA-03 | [I] | Crash-loop → tự rollback | — | — |
| ⬜ | OTA-04 | [H] | Rút điện giữa DOWNLOADING | — | — |
| ⬜ | OTA-05 | [H] | Rút điện giữa SWITCHING | — | — |
| ⬜ | OTA-06 | [I] | Rút mạng giữa download | — | — |
| ⬜ | OTA-07 | [I] | Digest sai → không start | — | — |
| ⬜ | OTA-08 | [I] | Lệnh quá hạn → rejected | — | — |
| ⬜ | OTA-09 | [I] | Staged rollout dừng khi wave fail | — | — |
| ⬜ | OTA-10 | [I] | Deploy chồng → từ chối | — | — |
| ⬜ | OTA-11 | [H] | Disk đầy → fail sạch | — | — |
| ⬜ | OTA-12 | [H] | Ma trận Jetson+Pi đủ OTA-01→05 | — | — |

## M · Cấu hình robot · M3 — 0/4 `░░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ⬜ | CFG-01 | [I] | Desired → reported cùng version | — | — |
| ⬜ | CFG-02 | [I] | Offline chỉ nhận bản mới nhất | — | — |
| ⬜ | CFG-03 | [I] | Sai schema → 400, không publish | — | — |
| ⬜ | CFG-04 | [I] | Áp lỗi → hiện lệch + lỗi | — | — |

## N · Cài gói ngoài · M3 — 0/4 `░░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ⬜ | PKG-01 | [I] | Webhook provider ký HMAC | — | — |
| ⬜ | PKG-02 | [I] | Provider timeout → wave dừng | — | — |
| ⬜ | PKG-03 | [I] | Secret provider không lộ | — | — |
| ⬜ | PKG-04 | [I] | Chặn URL provider nội bộ | — | — |

## O · Điều phối (agent) · M3 — 0/6 `░░░░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ⬜ | CRD-01 | [I] | Lease hết hạn → hold, không cần mạng | — | — |
| ⬜ | CRD-02 | [I] | Epoch cũ bị từ chối, bền qua restart | — | — |
| ⬜ | CRD-03 | [I] | Lease trùng id/seq cũ xử lý một lần | — | — |
| ⬜ | CRD-04 | [I] | Không năng lực coord/probe chết → từ chối | — | — |
| ⬜ | CRD-05 | [I] | Có mạng lại không tự chạy tiếp | — | — |
| ⬜ | CRD-06 | [I] | Tiến độ coord từ probe lên MQTT | — | — |

## F · Alert · M4 — 0/4 `░░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ⬜ | ALT-01 | [I] | Offline → notify ≤60s | — | — |
| ⬜ | ALT-02 | [I] | Raised/cleared không spam | — | — |
| ⬜ | ALT-03 | [I] | 50 robot offline → gộp tin | — | — |
| ⬜ | ALT-04 | [I] | Webhook chết → retry giới hạn | — | — |

## G · Terminal/log · M4–M5 — 0/4 `░░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ⬜ | TRM-01 | [I] | PTY + audit log đầy đủ | — | — |
| ⬜ | TRM-02 | [I] | Viewer bị chặn terminal | — | — |
| ⬜ | TRM-03 | [I] | Rớt mạng → phiên đóng sạch | — | — |
| ⬜ | TRM-04 | [I] | Log tail tự tắt theo TTL | — | — |

## H · White-label/Installer · M5 — 0/4 `░░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ⬜ | WLB-01 | [I] | Theming không cần rebuild | — | — |
| ⬜ | INS-01 | [H] | Người ngoài cài <30 phút | — | — |
| ⬜ | INS-02 | [I] | install.sh idempotent | — | — |
| ⬜ | INS-03 | [I] | Backup/restore Postgres | — | — |

## I · Tải & bền bỉ · M6 — 0/3 `░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ⬜ | LOD-01 | [I] | 50 agent 72h không mất QoS1 | — | — |
| ⬜ | LOD-02 | [I] | Bão reconnect có backpressure | — | — |
| ⬜ | LOD-03 | [H] | 30 ngày fleet thật, 0 brick | — | — |
