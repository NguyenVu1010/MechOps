# MechOps — Phase 0 Acceptance Test Catalog

> Vai trò: **định nghĩa "xong" cuối cùng** của Phase 0. Mỗi milestone chỉ đóng khi các test của nó pass. Mỗi test có ID cố định — dùng trong CI, trong PR description, và làm context cho Claude Code.
> Ba tầng test:
> - **[U]** Unit/contract — chạy trong CI mỗi PR (validate bằng JSON Schema + test vector của protocol spec mục 9)
> - **[I]** Integration — docker-compose + agent giả lập, chạy trong CI nightly
> - **[H]** Hardware-in-the-loop — Jetson + Pi thật, chạy tay trước mỗi release, có checklist ký tên

---

## A. Provisioning & danh tính (M1)

| ID | Tầng | Kịch bản | Kết quả mong đợi |
|---|---|---|---|
| PRV-01 | I | Enroll với token hợp lệ | Agent nhận cert CN=agentId, connect MQTT thành công, xuất hiện trên dashboard < 10s |
| PRV-02 | I | Enroll với token đã dùng / hết hạn | Bị từ chối, lỗi rõ ràng trên CLI, không tạo rác trong DB |
| PRV-03 | I | Cert còn < 30 ngày | Agent tự gia hạn, không gián đoạn kết nối MQTT |
| PRV-04 | I | Cert hết hạn hoàn toàn (robot tắt 4 tháng) | Agent báo lỗi rõ, hướng dẫn re-enroll; không crash-loop |
| PRV-05 | H | Enroll trên Jetson + Pi từ script `curl \| sh` | Cài + enroll xong < 5 phút mỗi máy, theo đúng docs |

## B. ACL & cách ly (M1) — *bộ test bán hàng: vendor sẽ hỏi đúng những câu này*

| ID | Tầng | Kịch bản | Kết quả mong đợi |
|---|---|---|---|
| ACL-01 | I | Agent A publish vào topic của agent B | Broker từ chối (disconnect hoặc drop theo cấu hình EMQX), có log |
| ACL-02 | I | Agent A subscribe wildcard `mechops/v1/default/#` | Chỉ nhận được topic thuộc inventory của chính nó |
| ACL-03 | I | Client không có cert connect broker | Từ chối ở tầng TLS, không tới được tầng auth |
| ACL-04 | I | Agent gửi payload > 64KB | Agent từ chối trước khi publish (theo protocol spec 9); server cũng drop nếu nhận được |

## C. Telemetry, state, events (M1–M2)

| ID | Tầng | Kịch bản | Kết quả mong đợi |
|---|---|---|---|
| TEL-01 | U | Mọi payload mẫu trong `/schemas/testvectors` | Validate pass/fail đúng như đánh dấu |
| TEL-02 | I | Agent chạy 24h liên tục | Không memory leak (RSS ổn định), `seq` không tụt, không trùng |
| TEL-03 | I | Rút mạng agent 5 phút | LWT phát trong ≤ keepalive×1.5; dashboard hiện offline; mọi device trong inventory chuyển offline |
| TEL-04 | I | Reconnect sau TEL-03 | State retained cập nhật online; events buffer replay đủ, đúng thứ tự `seq`, `ts` gốc giữ nguyên |
| TEL-05 | I | Mất mạng 24h+ | Telemetry buffer downsample 30s, không vượt trần 24h; reconnect không làm nghẽn broker (đo băng thông replay) |
| TEL-06 | I | Lệch giờ hệ thống > 30s so NTP | Event `agent.clock_skew` phát ra, hiển thị cảnh báo trên device detail |
| TEL-07 | H | Field lạ trong payload (giả lập version mới) | Agent/server bỏ qua field lạ, không lỗi (forward-compat theo spec mục 1) |

## D. Probe API (M2)

| ID | Tầng | Kịch bản | Kết quả mong đợi |
|---|---|---|---|
| PRB-01 | U | Handshake với `apiVersion` không hỗ trợ | `accepted:false` + lý do; agent không crash |
| PRB-02 | I | ros2-probe khai 1 device, gửi data AMR profile | Battery + pose hiện trên dashboard, đúng envelope `profiles.amr` |
| PRB-03 | I | Kill probe process | 3 ping không pong → device chuyển `degraded` + event; agent vẫn sống, OTA vẫn hoạt động |
| PRB-04 | I | Probe restart, handshake lại | Device về trạng thái bình thường, inventory không nhân đôi |
| PRB-05 | I | 2 probe đồng thời trên 1 agent (giả lập Mode B) | Inventory hợp nhất đúng N device; data không lẫn deviceId |
| PRB-06 | H | Node ROS 2 chết trên robot thật (kill nav2) | Event `ROS_NODE_DOWN` ≤ 10s, alarm hiện trên dashboard |

## J. Dashboard & người dùng (M2) — *thêm 2026-12-04: master plan M2 mục DSH chưa có ID*

| ID | Tầng | Kịch bản | Kết quả mong đợi |
|---|---|---|---|
| DSH-01 | I | Đăng nhập và phân quyền admin/viewer | Sai mật khẩu → 401, cùng một thông báo dù user có tồn tại hay không; không có phiên hoặc phiên hết hạn → 401; viewer gọi API ghi (tạo enroll token) → 403; admin → thành công |
| DSH-02 | I | Trạng thái device realtime qua SSE | Agent online rồi offline → client SSE nhận `device.status` tương ứng ≤ 15s; client của tenant khác không nhận sự kiện nào |
| DSH-03 | I | Telemetry theo khoảng thời gian cho biểu đồ | Trả điểm tăng dần theo `ts`, chỉ trong `[from, to)`; device của tenant khác → 404, không lộ là có tồn tại |
| DSH-04 | I | Dashboard cùng origin: đăng nhập → danh sách device realtime | `next start` + server thật: đăng nhập đặt cookie `httpOnly`, token không tới JS phía trình duyệt; `/api/*` proxy gắn Bearer; SSE qua proxy nhận `device.status`; đăng xuất xoá cookie |

## K. Quản lý robot (M2) — *thêm 2026-12-05: M2b, `11-chuc-nang-platform.md` mục 3.3*

| ID | Tầng | Kịch bản | Kết quả mong đợi |
|---|---|---|---|
| RBT-01 | I | Robot enroll bằng token có nhóm và model mặc định | Mỗi device trong `inventory` tự hiện trong danh sách, gắn đúng nhóm/model của token, không cần bước duyệt |
| RBT-02 | I | Sửa thông tin robot | Admin sửa tên/nhóm/model → lưu và ghi audit; viewer → 403; đổi `deviceId` → 400 |
| RBT-03 | I | Gỡ robot có agent chỉ một device | Cert agent bị thu hồi: kết nối MQTT và renew đều bị từ chối; lịch sử telemetry còn nguyên |
| RBT-04 | I | Bỏ qua một device của gateway nhiều device | `inventory` sau đó không làm device đó hiện lại, dữ liệu của nó bị bỏ; các device khác của agent vẫn chạy |
| RBT-05 | I | Gỡ đồng thời hai device cuối của một agent | Mọi thứ tự xen kẽ: agent luôn bị thu hồi (renew 403, broker ban), không bao giờ còn agent sống mà không còn device nào |

## L. Bản đồ & twin hình ảnh 3D (M2) — *thêm 2026-12-05: M2b, ADR-0022*

| ID | Tầng | Kịch bản | Kết quả mong đợi |
|---|---|---|---|
| MAP-01 | I | Tải bản đồ ROS (pgm/png + `map.yaml`) | Sai định dạng hoặc thiếu `resolution`/`origin` → 400; hợp lệ → quy đổi ô ↔ mét đúng theo `origin` và `resolution` |
| MAP-02 | I | Pose từ telemetry tới dashboard | Telemetry có `amr.pose` → sự kiện SSE `pose` tới client đúng tenant ≤ 3s; client tenant khác không nhận |
| MAP-03 | I | Tải model robot (zip URDF + mesh) | Zip slip, đuôi ngoài danh sách cho phép, quá 50 MB, `package://` trỏ ra ngoài zip → 400; zip hợp lệ → mesh phục vụ cùng origin, có kiểm tenant |
| MAP-04 | I | Pose khác frame của bản đồ | Dashboard không vẽ robot đó và hiện cảnh báo sai frame |
| MAP-05 | H | Hiệu năng bản đồ 3D | 200 robot trên bản đồ 4000×4000 ô ≥ 30 fps trên laptop đồ hoạ tích hợp |

## E. OTA (M3) ⭐ — *bộ test quan trọng nhất Phase 0, mọi ID phải pass trên phần cứng thật*

| ID | Tầng | Kịch bản | Kết quả mong đợi |
|---|---|---|---|
| OTA-01 | I/H | Deploy version mới, health check pass | State machine đi đủ DOWNLOADING→…→SUCCESS; app mới chạy; image cũ dọn sau `keepPreviousHours` |
| OTA-02 | I/H | Deploy version có health check fail | Tự ROLLING_BACK→ROLLED_BACK **không cần lệnh server**; app cũ chạy lại; dashboard hiện đúng lý do |
| OTA-03 | I/H | Container mới crash-loop (chết trước cả health check) | Như OTA-02 — rollback cục bộ |
| OTA-04 | H | **Rút điện giữa DOWNLOADING** | Boot lên: agent thấy state dở dang → coi như fail → app cũ chạy bình thường, không mất dữ liệu |
| OTA-05 | H | **Rút điện giữa SWITCHING** | Boot lên: rollback về version cũ còn nguyên trên đĩa; robot không bao giờ ở trạng thái "không có app nào chạy" |
| OTA-06 | I | Rút mạng giữa DOWNLOADING | Retry có backoff; mạng về thì tiếp tục hoặc fail sạch sẽ — không treo vô hạn |
| OTA-07 | I | Digest không khớp image (giả mạo/hỏng) | VERIFYING fail → FAILED, không bao giờ start container sai digest |
| OTA-08 | I | Lệnh deploy có `expiresAt` quá hạn (agent offline 3 ngày mới nhận) | `rejected/expired`, không thực thi |
| OTA-09 | I | Staged rollout 3 nhóm, nhóm 1 fail | Fleet Manager dừng, không đẩy nhóm 2–3; trạng thái wave rõ trên dashboard |
| OTA-10 | I | Gửi deploy mới khi deploy cũ đang chạy | Từ chối có lý do (một deployment tại một thời điểm) — không race |
| OTA-11 | H | Disk gần đầy (< dung lượng image mới) | Fail sạch ở DOWNLOADING với lỗi rõ ràng, không làm hỏng app đang chạy |
| OTA-12 | H | Toàn bộ OTA-01→05 trên cả Jetson **và** Pi | Ma trận bắt buộc trước mỗi release agent |

## M. Cấu hình robot (M3) — *thêm 2026-12-05: twin trạng thái, `11-chuc-nang-platform.md` mục 3.4*

| ID | Tầng | Kịch bản | Kết quả mong đợi |
|---|---|---|---|
| CFG-01 | I | Đặt cấu hình desired hợp lệ | Agent nhận bản retained, báo `config/reported` cùng `version` → dashboard hiện "đã áp" |
| CFG-02 | I | Robot offline lúc đặt hai bản liên tiếp | Online lại chỉ nhận bản mới nhất, không nhận bản cũ |
| CFG-03 | I | Desired sai schema của model robot | 400, không publish gì lên broker |
| CFG-04 | I | Agent báo áp cấu hình lỗi | Desired giữ nguyên; dashboard hiện lệch kèm lỗi |

## N. Cài gói qua hệ thống ngoài (M3) — *thêm 2026-12-05: ADR-0023*

| ID | Tầng | Kịch bản | Kết quả mong đợi |
|---|---|---|---|
| PKG-01 | I | Deployment qua provider webhook | Job gửi đi có chữ ký HMAC đúng; callback sai chữ ký hoặc timestamp lệch > 5 phút → 401 + audit, trạng thái không đổi |
| PKG-02 | I | Provider không trả kết quả trước timeout | Robot `failed: timeout`, wave dừng như khi robot fail |
| PKG-03 | I | Secret của provider | Không xuất hiện trong response API, log hay audit |
| PKG-04 | I | URL provider trỏ vào mạng nội bộ | loopback, link-local, mạng compose của instance → 400 |

## O. Điều phối — phía agent (M3) — *thêm 2026-12-05: kênh C của ADR-0020, lease + `epoch`*

| ID | Tầng | Kịch bản | Kết quả mong đợi |
|---|---|---|---|
| CRD-01 | I | Lease hết hạn mà không được gia hạn | Agent gửi `hold` cho probe trong ≤ `ttlMs` + 100 ms kể cả khi mất kết nối broker; event `coord.lease_expired` |
| CRD-02 | I | Lease mang `epoch` thấp hơn epoch agent đã thấy, kể cả sau khi agent khởi động lại | `coord/ack` `rejected: stale_epoch`, không chuyển cho probe; lease của epoch cao hơn thay lease của epoch cũ |
| CRD-03 | I | Tin lease trùng `id` (QoS 1 giao lại) hoặc `seq` cũ hơn trong cùng epoch | Tin trùng xử lý đúng một lần; `seq` cũ → `rejected: stale_seq`, không chuyển cho probe |
| CRD-04 | I | Lease cho device không khai năng lực `coord` hoặc probe của nó đang chết | `rejected: not_capable` / `probe_down`; inventory khai `capabilities` đúng theo `hello` của probe |
| CRD-05 | I | Robot đang có lease thì rớt mạng rồi có mạng lại | Lease hết hạn → `hold`; có mạng lại robot không tự chạy tiếp, chỉ lease mới mới cho đi |
| CRD-06 | I | Probe báo tiến độ điều phối | Agent phát `devices/{id}/coord/progress` QoS 0, `seq` tăng dần; tiến độ cho device không thuộc probe bị bỏ |

## F. Alert & notification (M4)

| ID | Tầng | Kịch bản | Kết quả mong đợi |
|---|---|---|---|
| ALT-01 | I | Robot offline > ngưỡng cấu hình | Email + Telegram/Zalo trong ≤ 60s |
| ALT-02 | I | Battery dưới ngưỡng rồi hồi lại | Alarm raised → cleared; notification không spam lặp (cooldown) |
| ALT-03 | I | 50 robot giả lập cùng offline (mất điện xưởng) | Notification gộp/ngưỡng chống bão, không bắn 50 tin riêng |
| ALT-04 | I | Webhook endpoint chết | Retry có giới hạn, lỗi hiển thị trong dashboard, không chặn alert khác |

## G. Remote terminal & log (M4–M5)

| ID | Tầng | Kịch bản | Kết quả mong đợi |
|---|---|---|---|
| TRM-01 | I | Mở phiên terminal, chạy lệnh, đóng | PTY hoạt động; **audit log đầy đủ input/output**, xem lại được từ dashboard |
| TRM-02 | I | User role `viewer` mở terminal | Bị từ chối — terminal là quyền admin |
| TRM-03 | I | Rớt mạng giữa phiên | Phiên đóng sạch ≤ 30s, không để PTY mồ côi trên robot |
| TRM-04 | I | Log tail bật rồi quên | Tự tắt sau TTL (mặc định 15 phút) — không stream vô hạn tốn băng thông |

## H. White-label & installer (M5) — *test bằng người thật*

| ID | Tầng | Kịch bản | Kết quả mong đợi |
|---|---|---|---|
| WLB-01 | I | Đổi logo + màu qua config instance | Dashboard phản ánh, không cần rebuild image |
| INS-01 | H | Người ngoài team cài instance mới theo docs, VPS trống | Xong < 30 phút, không cần hỏi ai (đúng DoD của M5) |
| INS-02 | I | `install.sh` chạy lại trên máy đã cài (idempotent) | Không phá dữ liệu, báo trạng thái đúng |
| INS-03 | I | Backup/restore Postgres volume theo docs | Instance mới nhận dữ liệu cũ đầy đủ, device reconnect bình thường |

## I. Tải & bền bỉ (M6 — hardening)

| ID | Tầng | Kịch bản | Kết quả mong đợi |
|---|---|---|---|
| LOD-01 | I | 50 agent giả lập, telemetry 2s/lần, 72h | Không mất event QoS 1; TimescaleDB compression chạy; dashboard vẫn phản hồi < 2s |
| LOD-02 | I | 50 agent reconnect đồng loạt sau khi broker restart | Bão replay không đánh sập server; backpressure hoạt động |
| LOD-03 | H | Fleet design partner chạy 30 ngày | Không sự cố brick (bằng chứng cho North Star tháng 9); uptime agent ≥ 99.5% |

---

## Quy tắc vận hành catalog

1. **Mỗi PR khai báo ID test nó ảnh hưởng** — Claude Code đưa được quy tắc này vào workflow qua CLAUDE.md của repo.
2. **[H] có checklist giấy/markdown ký tên + ngày** trong `/docs/hw-test-runs/` — kỷ luật này rẻ, còn robot brick tại khách thì không.
3. Bug mới phát hiện → **thêm test ID mới trước khi sửa** — catalog chỉ phình ra, không teo lại.
4. Release agent = OTA-12 pass + toàn bộ [U][I] xanh trong CI. Không ngoại lệ, kể cả "chỉ sửa một dòng".
