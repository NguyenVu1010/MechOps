# MechOps — Test Status

> ⚙️ File này do `tools/testtrack/track.py` sinh — **không sửa tay**.
> Cập nhật: 2026-12-30T10:24:07Z · commit `c04087a` · **6/330 ✅** (1%)

> **Milestone đang mở: M1** — 0/17 ✅ · Việc tiếp theo: `PRV-01` [I] Enroll token hợp lệ

## A · Provisioning · M1 — 0/6 `░░░░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ⬜ | PRV-01 | [I] | Enroll token hợp lệ | — | — |
| ⬜ | PRV-02 | [I] | Token đã dùng/hết hạn | — | — |
| ⬜ | PRV-03 | [I] | Cert tự gia hạn <30 ngày | — | — |
| ⬜ | PRV-04 | [I] | Cert hết hạn hoàn toàn | — | — |
| ⬜ | PRV-05 | [H] | Enroll Jetson+Pi <5 phút | — | — |
| ⬜ | PRV-06 | [I] | Enroll lại sau hết hạn → lấy lại device | — | — |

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

## D · Probe API · M2 — 0/19 `░░░░░░░░░░░░░░░░░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ⬜ | PRB-01 | [U] | apiVersion sai → từ chối sạch | — | — |
| ⬜ | PRB-02 | [I] | AMR profile lên dashboard | — | — |
| ⬜ | PRB-03 | [I] | Probe chết → degraded, agent sống | — | — |
| ⬜ | PRB-04 | [I] | Probe restart không nhân đôi | — | — |
| ⬜ | PRB-05 | [I] | 2 probe Mode B hợp nhất inventory | — | — |
| ⬜ | PRB-06 | [H] | Kill node ROS thật → alarm ≤10s | — | — |
| ⬜ | PRB-07 | [I] | mir-probe: pin, vị trí, frame đúng | — | — |
| ⬜ | PRB-08 | [I] | MiR mất kết nối → không phát số cũ | — | — |
| ⬜ | PRB-09 | [I] | MiR đổi trạng thái → một event | — | — |
| ⬜ | PRB-10 | [I] | mir-probe chỉ GET, không lộ mật khẩu | — | — |
| ⬜ | PRB-11 | [I] | Một mir-probe, hai MiR không lẫn | — | — |
| ⬜ | PRB-12 | [H] | MiR100 thật khớp dashboard | — | — |
| ⬜ | PRB-13 | [U] | mir-maps: bản đồ MiR → ros-occupancy | — | — |
| ⬜ | PRB-14 | [U] | mir-maps: bản đồ hỏng → lỗi, không nạp | — | — |
| ⬜ | PRB-15 | [U] | mir-maps: đồng bộ, chỉ GET, không nạp lặp | — | — |
| ⬜ | PRB-16 | [H] | Bản đồ MiR100 thật khớp vị trí robot | — | — |
| ⬜ | PRB-17 | [I] | mir-probe: map_id lạ → pose không frame, một cảnh báo | — | — |
| ⬜ | PRB-18 | [U] | mir-maps: cấu hình màu điểm ảnh, góc gốc, đơn vị góc | — | — |
| ⬜ | PRB-19 | [U] | mir-maps: lệnh kiểm tra vẽ chấm robot lên bản đồ | — | — |

## J · Dashboard · M2 — 0/4 `░░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ⬜ | DSH-01 | [I] | Đăng nhập + RBAC admin/viewer | — | — |
| ⬜ | DSH-02 | [I] | Trạng thái realtime qua SSE | — | — |
| ⬜ | DSH-03 | [I] | Telemetry theo khoảng cho biểu đồ | — | — |
| ⬜ | DSH-04 | [I] | Dashboard cùng origin, cookie + SSE proxy | — | — |

## K · Quản lý robot · M2 — 0/6 `░░░░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ⬜ | RBT-01 | [I] | Enroll token gắn nhóm/model mặc định | — | — |
| ⬜ | RBT-02 | [I] | Sửa robot + RBAC + audit | — | — |
| ⬜ | RBT-03 | [I] | Gỡ robot → thu hồi cert | — | — |
| ⬜ | RBT-04 | [I] | Bỏ qua device của gateway | — | — |
| ⬜ | RBT-05 | [I] | Gỡ đồng thời → agent vẫn bị thu hồi | — | — |
| ⬜ | RBT-06 | [I] | Robot đã gỡ enroll lại → device hiện lại | — | — |

## L · Bản đồ 3D · M2 — 0/12 `░░░░░░░░░░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ⬜ | MAP-01 | [I] | Tải bản đồ ROS pgm+yaml | — | — |
| ⬜ | MAP-02 | [I] | Pose realtime qua SSE theo tenant | — | — |
| ⬜ | MAP-03 | [I] | Tải model URDF zip an toàn | — | — |
| ⬜ | MAP-04 | [I] | Sai frame → không vẽ, cảnh báo | — | — |
| ⬜ | MAP-05 | [H] | 200 robot 3D ≥30 fps | — | — |
| ⬜ | MAP-11 | [I] | map.published → platform kéo theo digest | — | — |
| ⬜ | MAP-12 | [I] | Hụt seq luồng coord → tải lại ảnh bản đồ | — | — |
| ⬜ | MAP-13 | [I] | Mesh glb căn frame với lưới 2D | — | — |
| ⬜ | MAP-14 | [I] | Đã khai maps → khoá tải bản đồ tay | — | — |
| ⬜ | MAP-15 | [I] | Bản đồ cách ly tenant | — | — |
| ⬜ | MAP-16 | [U] | dashboard: số đo bản đồ hiển thị gọn | — | — |
| ⬜ | MAP-17 | [U] | dashboard: tường 3D gộp khối liền nhau | — | — |

## E · OTA ⭐ · M3 — 0/21 `░░░░░░░░░░░░░░░░░░░░░`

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
| ⬜ | OTA-13 | [I] | Thiếu/sai chữ ký cosign → không start | — | — |
| ⬜ | OTA-14 | [I] | kill -9 giữa các pha → bản cũ chạy | — | — |
| ⬜ | OTA-15 | [I] | Docker daemon chết giữa health → rollback khi lên | — | — |
| ⬜ | OTA-16 | [I] | Đĩa đầy giả lập → fail sạch | — | — |
| ⬜ | OTA-17 | [I] | Rollback thủ công một lệnh | — | — |
| ⬜ | OTA-18 | [I] | Rollback thủ công sau replaces → gói bị thay chạy lại | — | — |
| ⬜ | OTA-19 | [U] | Bản build mặc định không có công tắc hw-fault | — | — |
| ⬜ | OTA-20 | [I] | Deployment kẹt không chặn deployment mới | — | — |
| ⬜ | OTA-21 | [I] | Dashboard hiện trạng thái wave của deployment | — | — |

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

## P · Điều phối (robotics-backend) · M2–M3 — 0/74 `░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ⬜ | SVC-01 | [U] | Test vector api/ qua kiểu typify | — | — |
| ⬜ | SVC-02 | [I] | Thiếu cert/sai CN → từ chối | — | — |
| ⬜ | SVC-03 | [I] | status retained online + LWT offline | — | — |
| ⬜ | SVC-04 | [U] | ttl ngoài 500–5000 → không khởi động | — | — |
| ⬜ | SVC-07 | [I] | --client-ca gộp CA gói gốc → nhận cert gói 3 tầng | — | — |
| ⬜ | LDR-01 | [I] | Hai instance → một chỉ huy, epoch +1 | — | — |
| ⬜ | LDR-02 | [I] | Mất PG → ngừng lease ≤ ttl/2 | — | — |
| ⬜ | LDR-03 | [I] | Instance dự phòng không phát lease | — | — |
| ⬜ | EVB-01 | [I] | seq liên tục qua đổi chỉ huy | — | — |
| ⬜ | EVB-02 | [I] | Broker mất 10 s → phát lại đúng thứ tự | — | — |
| ⬜ | EVB-03 | [I] | Snapshot trả seq watermark khớp outbox | — | — |
| ⬜ | EVB-04 | [I] | Sự kiện quá cỡ → append từ chối, rollback | — | — |
| ⬜ | TAK-01 | [I] | Idempotency-Key trùng → kết quả cũ/409 | — | — |
| ⬜ | TAK-02 | [I] | Thiếu Idempotency-Key/If-Match → 428 | — | — |
| ⬜ | TAK-03 | [I] | Cancel version cũ/task xong → 412/409 | — | — |
| ⬜ | TAK-04 | [U] | Chuyển trạng thái task sai bị từ chối | — | — |
| ⬜ | TAK-05 | [I] | params sai schema → 400 chỉ rõ field | — | — |
| ⬜ | TAK-06 | [I] | Thêm task-type chỉ bằng cấu hình | — | — |
| ⬜ | TAK-07 | [I] | Tenant lạ/khác → 404 không lộ tồn tại | — | — |
| ⬜ | TAK-08 | [I] | Body > 64 KB → 413 | — | — |
| ⬜ | CMP-01 | [I] | Bản đồ trùng nội dung → cùng digest | — | — |
| ⬜ | CMP-02 | [I] | Tải theo uri khớp sha256 | — | — |
| ⬜ | CMP-03 | [I] | Version mới có sự kiện, bản cũ không đổi | — | — |
| ⬜ | CMP-04 | [I] | Bản đồ tenant khác / không có → cùng 404 | — | — |
| ⬜ | CMP-05 | [I] | Nạp bản đồ sai → từ chối, không ghi gì | — | — |
| ⬜ | CMP-06 | [I] | Bản đồ kèm graph.json, tải theo graph.uri | — | — |
| ⬜ | CMP-07 | [I] | Gói mapping nạp bản đồ qua Package API | — | — |
| ⬜ | CMP-08 | [I] | Nạp đồng thời cùng mapId → version liên tiếp | — | — |
| ⬜ | FLT-01 | [I] | Không coord → vật cản, không lease | — | — |
| ⬜ | FLT-02 | [I] | Device gỡ/thu hồi → nhả lease, giữ đoạn | — | — |
| ⬜ | FLT-03 | [I] | File sổ robot hỏng → giữ sổ cũ | — | — |
| ⬜ | FLT-04 | [I] | Device lạ → bỏ qua | — | — |
| ⬜ | FLT-05 | [I] | Fencing khi ghi sổ robot | — | — |
| ⬜ | FLT-06 | [I] | File thiếu tenant giữ sổ cũ | — | — |
| ⬜ | TRF-01 | [U] | Cùng đoạn đồng thời → một được cấp | — | — |
| ⬜ | TRF-02 | [I] | Ngã tư 100 ms + tin trùng → một grant | — | — |
| ⬜ | TRF-03 | [U] | Robot unreachable vẫn chặn đoạn | — | — |
| ⬜ | TRF-04 | [U] | graph.json sai ngữ nghĩa → từ chối, chỉ rõ phần tử | — | — |
| ⬜ | TRF-05 | [I] | File vật cản tĩnh áp theo digest, hỏng giữ bản cũ | — | — |
| ⬜ | TRF-06 | [I] | traffic clear gỡ đặt chỗ, chỉ huy đọc lại | — | — |
| ⬜ | TRF-07 | [I] | requestId quá hạn giữ → dọn | — | — |
| ⬜ | TRF-08 | [I] | traffic clear kiểm tham số | — | — |
| ⬜ | LSE-01 | [I] | Grant: expiry, không retained, epoch/seq/id | — | — |
| ⬜ | LSE-02 | [I] | Gia hạn trước ttl/2 | — | — |
| ⬜ | LSE-03 | [I] | Ack rejected → không gửi lại mù quáng | — | — |
| ⬜ | LSE-04 | [I] | Mất progress → unreachable, ngừng gia hạn | — | — |
| ⬜ | LSE-05 | [I] | Có mạng lại → chỉ grant mới | — | — |
| ⬜ | LSE-06 | [I] | Unreachable gỡ tuyến → plan không giữ lease cũ | — | — |
| ⬜ | LSE-07 | [I] | Holding không thử đặt chỗ mỗi progress; nhả → cấp ngay | — | — |
| ⬜ | LSE-08 | [I] | Robot báo lại thì nhả chỗ bị chặn | — | — |
| ⬜ | LSE-09 | [I] | Robot chờ đặt chỗ đầu có kế hoạch holding | — | — |
| ⬜ | LSE-10 | [I] | Nhả từ ngoài đánh thức robot chờ | — | — |
| ⬜ | LSE-11 | [I] | Robot có lại giữ đoạn đang đứng | — | — |
| ⬜ | LSE-12 | [I] | Robot đỗ ở đích giữ đoạn đang đứng | — | — |
| ⬜ | LSE-13 | [I] | Đoạn đang đứng giữ tới khi sang cửa sổ mới | — | — |
| ⬜ | LSE-14 | [I] | Robot holding giữ đoạn đang đứng | — | — |
| ⬜ | LSE-15 | [I] | Gỡ kẹt hai robot chờ nhau bằng đường vòng | — | — |
| ⬜ | LSE-16 | [I] | Robot rảnh chưa từng có tuyến giữ đoạn đang đứng | — | — |
| ⬜ | LSE-17 | [I] | Huỷ task → đoạn đang đứng không lúc nào trống | — | — |
| ⬜ | LSE-18 | [I] | Kho lỗi lúc hết tuyến → không nhả đoạn có xe | — | — |
| ⬜ | ALC-01 | [I] | Task mới → robot rảnh gần nhất | — | — |
| ⬜ | ALC-02 | [I] | Không robot rảnh → task pending | — | — |
| ⬜ | ALC-03 | [I] | Robot được giao rớt mạng → failed/giao lại | — | — |
| ⬜ | ALC-04 | [I] | Đi hết tuyến → running → done, nhận task kế | — | — |
| ⬜ | ALC-05 | [I] | Huỷ task đang chạy → release lease | — | — |
| ⬜ | ALC-06 | [I] | Kill -9 sau assigned → không phân công lần hai | — | — |
| ⬜ | ALC-07 | [I] | Điểm lạ / không đường → từ chối lúc tạo | — | — |
| ⬜ | ALC-08 | [I] | Bản đồ chưa nạp → tạo task, thử nạp lại có nhịp | — | — |
| ⬜ | ALC-09 | [I] | Kho lỗi lúc ghi done → không kẹt running | — | — |
| ⬜ | ALC-10 | [I] | Kho lỗi lúc ghi failed → không thành done | — | — |
| ⬜ | PLN-01 | [I] | Gia hạn không phát sự kiện plan | — | — |
| ⬜ | PLN-02 | [I] | Kế hoạch robot hiện đoạn bị chặn | — | — |
| ⬜ | PLN-03 | [I] | Kế hoạch hiện đoạn giữ thêm khi leased | — | — |
| ⬜ | PRF-01 | [I] | 200 robot × 10 Hz p99 < 200 ms | — | — |

## Q · Điều phối E2E · M3 — 0/10 `░░░░░░░░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ⬜ | COE-01 | [I] | Backend chết → robot dừng ≤ ttl | — | — |
| ⬜ | COE-02 | [I] | Hai instance → chỉ theo epoch cao nhất | — | — |
| ⬜ | COE-03 | [I] | Ngã tư: đúng một robot được cấp | — | — |
| ⬜ | COE-04 | [I] | Rớt mạng 30 s → dừng, không tự chạy lại | — | — |
| ⬜ | COE-05 | [I] | Hủy lúc đang giao → cancelled | — | — |
| ⬜ | COE-06 | [I] | Agent N-1 bị coi là vật cản | — | — |
| ⬜ | COE-07 | [I] | Thêm loại task, không commit platform | — | — |
| ⬜ | COE-08 | [I] | Platform restart → bắt hụt seq, tải lại | — | — |
| ⬜ | COE-09 | [I] | E-stop ≤ 1 s không qua backend | — | — |
| ⬜ | COE-10 | [I] | Tải 200 robot × 10 Hz p99 < 200 ms | — | — |

## S · Sự kiện device · M2–M3 — 0/9 `░░░░░░░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ⬜ | PEV-01 | [I] | 1000 thay đổi + restart → seq liền | — | — |
| ⬜ | PEV-02 | [I] | Broker mất 10s → phát lại đủ, đúng thứ tự | — | — |
| ⬜ | PEV-03 | [I] | Ảnh + sự kiện sau watermark = trạng thái thật | — | — |
| ⬜ | PEV-04 | [I] | Cert service ngoài quyền → bị ngắt | — | — |
| ⬜ | PEV-05 | [I] | Ảnh chỉ của tenant mình; CN lạ/thu hồi → 403 | — | — |
| ⬜ | PEV-06 | [I] | Hai instance service cùng nhận một dãy seq | — | — |
| ⬜ | PEV-07 | [I] | Thu hồi service đang nối → ngắt, renew 403 | — | — |
| ⬜ | PEV-08 | [I] | Sự kiện >65KB → từ chối, không tốn seq | — | — |
| ⬜ | PEV-09 | [I] | capabilities từ inventory → lưu, ảnh, sự kiện khi đổi | — | — |

## T · Kernel + gói (bản 2) · M3 — 1/47 `█░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ⬜ | EXT-01 | [I] | Gói đăng ký → interface, loại task hiện ngay | — | — |
| ⬜ | EXT-02 | [I] | Cert không phải pkg-* → 403 | — | — |
| ⬜ | EXT-03 | [I] | pkg-a đăng ký cho b → 403 | — | — |
| ⬜ | EXT-04 | [I] | Gói chưa bật → 403 package_not_enabled | — | — |
| ⬜ | EXT-05 | [I] | Interface ngoài provides → 403 | — | — |
| ⬜ | EXT-06 | [I] | Interface sai major → 409, không đăng ký gì | — | — |
| ⬜ | EXT-07 | [I] | Tên loại task sai tiền tố/trùng → 400/409 | — | — |
| ⬜ | EXT-08 | [I] | Đăng ký nguyên khối: một lỗi → không gì | — | — |
| ⬜ | EXT-09 | [I] | Đăng ký lại y hệt idempotent | — | — |
| ⬜ | EXT-10 | [I] | Đổi schema: task cũ giữ phiên bản cũ | — | — |
| ⬜ | EXT-11 | [I] | Bỏ loại task: pending → failed type_removed | — | — |
| ⬜ | EXT-12 | [I] | Slot traffic đã có chủ → 409 slot_taken | — | — |
| ⬜ | EXT-13 | [I] | Đổi gói giao thông khi robot chạy, không cấp trùng | — | — |
| ⬜ | EXT-14 | [I] | Chủ traffic epoch cũ bị bỏ qua | — | — |
| ⬜ | EXT-15 | [I] | Chủ traffic chết → robot dừng ở cuối đoạn đã cấp | — | — |
| ⬜ | EXT-16 | [I] | Chủ traffic lên lại → đọc trạng thái, không đâm | — | — |
| ⬜ | EXT-17 | [I] | Thiếu allocation → task pending capability_missing | — | — |
| ⬜ | EXT-18 | [I] | Thiếu traffic → 503, kernel vẫn phục vụ | — | — |
| ⬜ | EXT-19 | [I] | Mất heartbeat → available false, 503 | — | — |
| ⬜ | EXT-20 | [I] | Handler chết quá ân hạn → failed handler_gone | — | — |
| ⬜ | EXT-21 | [I] | Gói sống lại trong ân hạn giữ claim | — | — |
| ⬜ | EXT-22 | [I] | Gỡ gói → như chết, ngay lập tức | — | — |
| ⬜ | EXT-23 | [I] | Ranh giới TTL không nhấp nháy | — | — |
| ⬜ | EXT-24 | [I] | Hai bản sao claim → một thắng | — | — |
| ⬜ | EXT-25 | [I] | Claim loại không phải của mình → 403 | — | — |
| ⬜ | EXT-26 | [I] | Chuyển trạng thái sai → 409 | — | — |
| ⬜ | EXT-27 | [I] | Huỷ khi handler chạy → task_cancelled | — | — |
| ⬜ | EXT-28 | [I] | Transition idempotencyKey | — | — |
| ⬜ | EXT-29 | [I] | Đổi lãnh đạo kernel giữa claim, epoch cũ bị từ chối | — | — |
| ⬜ | EXT-30 | [I] | Giữ robot của handler khác → 409 | — | — |
| ⬜ | EXT-31 | [I] | Chặng cho robot không giữ → 403 | — | — |
| ⬜ | EXT-32 | [I] | Chặng không có đường → 422 | — | — |
| ⬜ | EXT-33 | [I] | Robot rớt giữa chặng → leg.failed | — | — |
| ⬜ | EXT-34 | [I] | Thay gói tính tuyến, kernel giữ digest | — | — |
| ⬜ | EXT-35 | [I] | Thay gói phân công, kernel giữ digest | — | — |
| ⬜ | EXT-36 | [I] | Giữ đoạn trống → granted, không lease | — | — |
| ⬜ | EXT-37 | [I] | Giữ đoạn có robot → pending | — | — |
| ⬜ | EXT-38 | [I] | Giữ tài nguyên chưa khai → 403 | — | — |
| ⬜ | EXT-39 | [I] | Hold hết TTL tự nhả | — | — |
| ⬜ | EXT-40 | [I] | Giữ bộ đoạn nguyên khối, không vòng chờ | — | — |
| ⬜ | EXT-41 | [I] | Giữ segment không có traffic → 503 | — | — |
| ⬜ | EXT-42 | [I] | Kernel không phụ thuộc crate điều phối | — | — |
| ⬜ | EXT-43 | [I] | Nhóm P xanh trên kernel + gói mặc định | — | — |
| ⬜ | EXT-44 | [I] | E2E bật/đổi/gỡ gói từ giao diện | — | — |
| ⬜ | EXT-45 | [I] | Cách ly tenant giữa các gói | — | — |
| ✅ | EXT-46 | [I] | E2E bật/đổi/gỡ gói qua API | 2026-12-30 `c04087a` | [log](docs/evidence/ci/2026-12-30T102406Z-c04087a/raw.txt) |
| ⬜ | EXT-47 | [I] | Kernel nhận danh sách gói từ kênh B platform | — | — |

## U · Bản đồ SLAM · M3 — 1/34 `█░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ⬜ | SLM-01 | [I] | Một robot quét → 2D + glb lên giao diện | — | — |
| ⬜ | SLM-02 | [I] | Ba robot một môi trường → một bản đồ ghép | — | — |
| ⬜ | SLM-03 | [I] | Quét thêm vào bản đồ cũ → version mới | — | — |
| ⬜ | SLM-04 | [I] | Không vùng chồng → no_overlap, giữ bản cũ | — | — |
| ⬜ | SLM-05 | [I] | Đứt mạng robot-edge giữa phiên | — | — |
| ⬜ | SLM-06 | [I] | Zenoh từ chối tenant khác, cert sai | — | — |
| ⬜ | SLM-07 | [I] | Tắt gói giữa phiên → huỷ, bridge dừng | — | — |
| ⬜ | SLM-08 | [I] | Phiên thứ hai cùng mapId → session_busy | — | — |
| ⬜ | SLM-09 | [I] | Dữ liệu suy biến → insufficient_data | — | — |
| ⬜ | SLM-10 | [I] | Pose realtime ≤3s, lệch ≤0,5 m | — | — |
| ⬜ | SLM-11 | [I] | Băng thông, ba robot theo kịp thời gian thực | — | — |
| ⬜ | SLM-12 | [I] | Mesh quá cỡ → giảm hoặc chỉ nạp 2D | — | — |
| ⬜ | SLM-13 | [I] | Edge chết giữa phiên → lỗi sạch, mở lại được | — | — |
| ⬜ | SLM-14 | [U] | Bộ xuất: lưới 2D ros-occupancy, cùng digest | — | — |
| ⬜ | SLM-15 | [U] | Bộ xuất: mesh glb Poisson ≤ trần tam giác | — | — |
| ⬜ | SLM-16 | [U] | Mesh quá trần cỡ → chỉ 2D, mesh_too_large | — | — |
| ⬜ | SLM-17 | [U] | Ghép FGR+ICP hai đám mây chồng nhau | — | — |
| ⬜ | SLM-18 | [U] | Không chồng lấn → no_overlap, không ghi file | — | — |
| ⬜ | SLM-19 | [U] | Quá ít dữ liệu → insufficient_data | — | — |
| ⬜ | SLM-20 | [U] | Bộ nạp maps-source@1 qua mTLS cert gói | — | — |
| ⬜ | SLM-21 | [U] | Bộ nạp: 4xx không thử lại, 5xx thử có hạn, log sạch | — | — |
| ⬜ | SLM-22 | [U] | Manifest slam-mapping + kiểm giấy phép chặn phát hành | — | — |
| ⬜ | SLM-23 | [I] | Contract test image graph_slam trên bag | — | — |
| ⬜ | SLM-24 | [U] | Đóng phiên: lưu, xuất, nạp; lỗi thì failed | — | — |
| ⬜ | SLM-25 | [U] | Khởi động lại khi còn phiên: failed component_restarted | — | — |
| ⬜ | SLM-26 | [U] | Huỷ phiên hoặc SIGTERM: cancelled, không xuất | — | — |
| ⬜ | SLM-27 | [U] | Kho merged.pcd theo version, làm previous lần sau | — | — |
| ⬜ | SLM-28 | [U] | Khởi động bridge zenoh theo vai, namespace deviceId, cert agent gắn | — | — |
| ⬜ | SLM-29 | [I] | Cặp bridge zenoh mTLS chỉ chở topic allowlist dưới namespace | — | — |
| ✅ | SLM-30 | [I] | Bag → bridge → phiên quét → mapper → robotics-backend thật: 2D + glb version 1 | 2026-12-30 `c04087a` | [log](docs/evidence/ci/2026-12-30T102406Z-c04087a/raw.txt) |
| ⬜ | SLM-31 | [I] | slam và mapper ghi chung volume data (bug quyền ghi) | — | — |
| ⬜ | SLM-32 | [U] | mapper nhận cấu hình gói theo tenant qua env SLAM_MAPPING_CONFIG_JSON | — | — |
| ⬜ | SLM-33 | [I] | Cùng LAN cùng domain: dữ liệu robot không đi vòng qua mTLS | — | — |
| ⬜ | SLM-34 | [U] | slam: vị trí lidar từ /tf_static từng robot | — | — |

## V · Khám phá nhiều robot · M3 — 4/24 `████░░░░░░░░░░░░░░░░░░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ✅ | EXP-01 | [I] | E2E: 3 robot tự khám phá, bản đồ lưu và có bản sao | 2026-12-30 `c04087a` | [log](docs/evidence/ci/2026-12-30T102406Z-c04087a/raw.txt) |
| ✅ | EXP-02 | [I] | E2E: xem trước ≤10 s, vị trí ≤2 s cùng frame | 2026-12-30 `c04087a` | [log](docs/evidence/ci/2026-12-30T102406Z-c04087a/raw.txt) |
| ✅ | EXP-16 | [I] | E2E: phiên quét thứ hai, vị trí ≤0,3 m suốt phiên | 2026-12-30 `c04087a` | [log](docs/evidence/ci/2026-12-30T102406Z-c04087a/raw.txt) |
| ⬜ | EXP-03 | [I] | rbe: API phiên quét, một phiên mở mỗi tenant | — | — |
| ⬜ | EXP-04 | [I] | rbe: coord/scan start/stop có ack, gửi lại | — | — |
| ⬜ | EXP-05 | [U] | agent: chuyển coord/scan, coord/map cho probe | — | — |
| ⬜ | EXP-06 | [U] | probe ros2: pose frame mapId, bật/tắt khám phá | — | — |
| ⬜ | EXP-07 | [U] | explore-maps: xem trước 5 s, nạp bản cuối | — | — |
| ⬜ | EXP-08 | [I] | rbe: ảnh xem trước chỉ giữ bản mới nhất | — | — |
| ⬜ | EXP-09 | [U] | platform: API phiên quét admin, event lên SSE | — | — |
| ⬜ | EXP-10 | [U] | dashboard: nút quét, ảnh xem trước | — | — |
| ⬜ | EXP-11 | [U] | probe ros2: scan start khi đang định vị → tắt AMCL, SLAM mới | — | — |
| ⬜ | EXP-12 | [I] | probe/ros2 với ROS 2 Jazzy thật (ros2-client) | — | — |
| ⬜ | EXP-14 | [U] | dashboard: khung nhìn ảnh xem trước khi quét | — | — |
| ⬜ | EXP-15 | [U] | dashboard: /map lúc quét không hiện 'chưa có bản đồ' | — | — |
| ⬜ | EXP-13 | [U] | explore-maps: phân công frontier cho từng robot | — | — |
| ⬜ | AMP-01 | [I] | rbe: bản đồ đang dùng, map.activated | — | — |
| ⬜ | AMP-02 | [U] | Settings: Dùng bản đồ này, /map mở bản đang dùng | — | — |
| ⬜ | AMP-03 | [I] | rbe: coord/map khi đổi và khi robot nối lại | — | — |
| ⬜ | AMP-04 | [U] | probe ros2: đổi sang AMCL khi digest khớp | — | — |
| ✅ | AMP-05 | [I] | E2E: bật lại bản đồ cũ, 3 robot định vị đúng | 2026-12-30 `c04087a` | [log](docs/evidence/ci/2026-12-30T102406Z-c04087a/raw.txt) |
| ⬜ | AMP-06 | [I] | Gói đọc và tải file bản đồ đang dùng | — | — |
| ⬜ | AMP-07 | [U] | explore-maps phát bản đồ đang dùng lên ROS | — | — |
| ⬜ | AMP-08 | [U] | probe yêu cầu AMCL cập nhật không chuyển động sau khi nạp bản đồ | — | — |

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

## H · White-label/Installer · M5 — 0/5 `░░░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ⬜ | WLB-01 | [I] | Theming không cần rebuild | — | — |
| ⬜ | INS-01 | [H] | Người ngoài cài <30 phút | — | — |
| ⬜ | INS-02 | [I] | install.sh idempotent | — | — |
| ⬜ | INS-03 | [I] | Backup/restore Postgres | — | — |
| ⬜ | INS-04 | [I] | Sao lưu/khôi phục giữ CA gói gốc | — | — |

## I · Tải & bền bỉ · M6 — 0/3 `░░░`

| | ID | Tầng | Mô tả | Lần cuối | Evidence |
|---|---|---|---|---|---|
| ⬜ | LOD-01 | [I] | 50 agent 72h không mất QoS1 | — | — |
| ⬜ | LOD-02 | [I] | Bão reconnect có backpressure | — | — |
| ⬜ | LOD-03 | [H] | 30 ngày fleet thật, 0 brick | — | — |
