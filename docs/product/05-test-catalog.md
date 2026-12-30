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
| PRV-06 | I | Agent enroll lại sau khi cert hết hạn, khai lại `deviceId` cũ (thêm 2026-12-10, plan `m1-cert-het-han`; nửa phía platform của PRV-04) | Device về agent mới, giữ tên, nhóm, model và lịch sử; agent cũ bị thu hồi; device của agent còn hạn không đổi chủ |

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
| PRB-07 | I | `mir-probe` đọc một MiR giả trả `GET status` (ADR-0036) | Pin, vị trí (độ → radian), `frame` = `mir-<map_id>` đúng trong `profiles.amr` |
| PRB-08 | I | MiR mất kết nối, hoặc trả dữ liệu hỏng | Báo mất kết nối, không phát số cũ như số mới; có lại thì tự phục hồi |
| PRB-09 | I | `errors` hoặc `state_id` của MiR đổi | Đúng một event mỗi lần đổi; không đổi thì không lặp |
| PRB-10 | I | Ghi lại mọi request của `mir-probe` và mọi đầu ra của nó | Chỉ có `GET`; chuỗi đăng nhập không có trong log, telemetry, event |
| PRB-11 | I | Một `mir-probe`, hai MiR, rồi một robot chết | Dữ liệu không lẫn `deviceId`; robot còn lại không bị ảnh hưởng |
| PRB-12 | H | MiR100 thật | Pin và vị trí trên dashboard khớp màn hình của robot; ghi bản phần mềm MiR đã thử |
| PRB-13 | U | `mir-maps`: một bản đồ MiR (`GET maps/{guid}`) → zip `ros-occupancy` (ADR-0036, mechops-packages) | Ảnh PNG giữ nguyên byte; `map.yaml` có `resolution`, `origin` (yaw radian), ngưỡng chiếm chỗ; `mapId` và `frame` = `mir-<guid>`, khớp `frame` của `mir-probe`; cùng đầu vào → cùng digest |
| PRB-14 | U | `mir-maps`: MiR trả bản đồ hỏng (không phải base64 hay PNG, thiếu hoặc sai `resolution`, quá cỡ) | Lỗi có mã, không nạp gì; các bản đồ khác vẫn nạp; log không có nội dung phản hồi, chuỗi đăng nhập |
| PRB-15 | U | `mir-maps`: đồng bộ định kỳ với MiR giả và kernel giả (mTLS) | Chỉ `GET` tới MiR; mỗi bản đồ nạp một lần, không đổi thì không nạp lại, đổi thì nạp bản mới; kernel từ chối thì thử lại vòng sau, không chết |
| PRB-16 | H | Bản đồ của MiR100 thật trên dashboard | Robot hiện đúng chỗ trên bản đồ (kiểm màu điểm ảnh và gốc toạ độ đã đoán, plan mir-maps); ghi bản phần mềm MiR |
| PRB-17 | I | `mir-probe`: MiR trả `map_id` ≤ 128 ký tự mà không dùng làm mã bản đồ được (ngoài mẫu `^[A-Za-z0-9][A-Za-z0-9-]{0,58}$` của `mir-maps`) | Pin, trạng thái, vị trí vẫn gửi; `pose` không có `frame`; một event `MIR_MAP_UNSUPPORTED` mức `warning` cho mỗi `map_id` lạ, không lặp mỗi chu kỳ; `map_id` hợp lệ trở lại thì `frame` trở lại |
| PRB-18 | U | `mir-maps`: cấu hình `pixels` (`ros` / `negated`), `originCorner` (`bottom-left` / `top-left`), `angleUnit` (`deg` / `rad`); mặc định đúng như đoán ở plan mir-maps | `map.yaml` đổi `negate` và `origin` đúng theo từng lựa chọn (góc trên-trái quy về dưới-trái, tính cả góc xoay); giá trị lạ → gói không chạy, không gọi robot |
| PRB-19 | U | `mir-maps`: lệnh kiểm tra đọc `GET status` và bản đồ hiện tại của một robot, ghi file SVG có ảnh bản đồ và chấm vị trí robot | Chấm nằm đúng điểm ảnh tính từ `map.yaml` đã chuyển (cùng cấu hình như lúc nạp); chỉ `GET`; robot không có trong file hoặc bản đồ hỏng → lỗi có mã, không ghi file |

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
| RBT-06 | I | Robot đã gỡ được enroll lại và khai lại device cũ | Device hiện lại dưới agent mới, giữ tên/nhóm/model và lịch sử telemetry, phát `device.added`; device từng bị bỏ qua riêng lẻ thì vẫn bị bỏ qua |

## L. Bản đồ & twin hình ảnh 3D (M2) — *thêm 2026-12-05: M2b, ADR-0022*

| ID | Tầng | Kịch bản | Kết quả mong đợi |
|---|---|---|---|
| MAP-01 | I | Tải bản đồ ROS (pgm/png + `map.yaml`) | Sai định dạng hoặc thiếu `resolution`/`origin` → 400; hợp lệ → quy đổi ô ↔ mét đúng theo `origin` và `resolution` |
| MAP-02 | I | Pose từ telemetry tới dashboard | Telemetry có `amr.pose` → sự kiện SSE `pose` tới client đúng tenant ≤ 3s; client tenant khác không nhận |
| MAP-03 | I | Tải model robot (zip URDF + mesh) | Zip slip, đuôi ngoài danh sách cho phép, quá 50 MB, `package://` trỏ ra ngoài zip → 400; zip hợp lệ → mesh phục vụ cùng origin, có kiểm tenant |
| MAP-04 | I | Pose khác frame của bản đồ | Dashboard không vẽ robot đó và hiện cảnh báo sai frame |
| MAP-05 | H | Hiệu năng bản đồ 3D | 200 robot trên bản đồ 4000×4000 ô ≥ 30 fps trên laptop đồ hoạ tích hợp |
| MAP-11 | I | Robotics-backend phát `map.published` (ADR-0032) | Platform kéo file theo `uri`, kiểm `digest`, lưu bản sao hiển thị; dashboard đang mở đổi sang bản đồ mới ≤ 5 s không tải lại trang. Digest lệch → không lưu, giữ bản cũ, cảnh báo. Version cũ vẫn xem được |
| MAP-12 | I | Hụt `seq` hoặc nối lại broker trên `services/coord/events/#` | Platform tải lại `GET /v1/tenants/{t}/maps`; sự kiện `task`/`plan` cùng luồng không bị coi là hụt; tin trùng không tạo bản sao thứ hai |
| MAP-13 | I | Bản đồ `glb` (`{mapId}-3d`) | Dashboard nạp mesh, căn đúng `frame` với lưới 2D cùng `mapId`, robot vẽ trên mesh theo pose. Mesh quá cỡ hoặc không phải glTF → không vẽ, báo lỗi, lưới 2D vẫn hiện |
| MAP-14 | I | Robotics-backend đã khai năng lực `maps` | Nút tải bản đồ lên ẩn; `POST /v1/maps` → 409 `maps_managed_by_coord`. Chưa khai → tải lên như MAP-01 |
| MAP-15 | I | Bản đồ của tenant A được phát | Client tenant B không nhận sự kiện SSE, không thấy bản đồ trong `/v1/maps`, tải file → 404 |
| MAP-16 | U | dashboard: số đo của bản đồ hiển thị cho người đọc | Độ phân giải lưu dạng float32 (0,05 thành 0.05000000074505806) hiện gọn ≤ 4 chữ số thập phân, bỏ số 0 thừa (0.05, 0.1, 0.025) |
| MAP-17 | U | dashboard: tường 3D gộp khối liền nhau | Trên mỗi hàng khối, các khối có ô chiếm liền nhau gộp thành một hộp dài (cùng phủ đúng các ô đó, không phủ khối trống); bản đồ kho 4000×4000 ô (trang `/map/bench`) còn < 5000 hộp — để MAP-05 đạt fps |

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
| OTA-09 | I | Staged rollout 3 nhóm, nhóm 1 fail | Fleet Manager dừng, không đẩy nhóm 2–3; trạng thái wave rõ trên dashboard; vòng điều phối chỉ đọc và ghi đích cùng tenant với deployment (mọi câu SQL lọc theo tenant) |
| OTA-10 | I | Gửi deploy mới khi deploy cũ đang chạy | Từ chối có lý do (một deployment tại một thời điểm) — không race |
| OTA-11 | H | Disk gần đầy (< dung lượng image mới) | Fail sạch ở DOWNLOADING với lỗi rõ ràng, không làm hỏng app đang chạy |
| OTA-12 | H | Toàn bộ OTA-01→05 trên cả Jetson **và** Pi | Ma trận bắt buộc trước mỗi release agent |
| OTA-13 | I | Image thiếu chữ ký cosign hoặc ký bằng khoá lạ (thêm 2026-12-09, ROB-0003) | VERIFYING fail `signature_invalid`, không start container, bản cũ vẫn chạy |
| OTA-14 | I | `kill -9` agent giữa DOWNLOADING, SWITCHING, HEALTH_CHECK (tiền trạm CI cho OTA-04/05) | Khởi động lại trên cùng `ota.db` → bản cũ chạy, không container mồ côi |
| OTA-15 | I | Docker daemon dừng giữa HEALTH_CHECK | ROLLING_BACK chờ, `rollback_failed` trong `ota/state`; daemon lên → ROLLED_BACK |
| OTA-16 | I | Đĩa đầy giả lập (tiền trạm CI cho OTA-11) | `disk_full`, bản cũ chạy, `ota.db` không hỏng |
| OTA-17 | I | `ota.rollback` thủ công trong `keepPreviousHours` | Về bản trước bằng một lệnh, image cũ không phải tải lại |
| OTA-18 | I | `ota.rollback` thủ công sau deploy có `replaces` (thêm 2026-12-10, founder quyết) | Gói bị thay chạy lại đúng container đã giữ và trở lại `installed`; gói hiện tại dừng-giữ (lần cài đầu thì rời `installed`); không lúc nào hai gói cùng chạy |
| OTA-19 | U | Bản build mặc định không mang công tắc `hw-fault` (thêm 2026-12-10, clarify m3-ota-v1 mục 13) | Feature mặc định không bật `hw-fault`/`integration`; binary mặc định không đọc `MECHOPS_OTA_PAUSE` |
| OTA-20 | I | Deployment kẹt (đích đã nhận lệnh, im lặng, chưa quá hạn) nhiều hơn một trang quét (thêm 2026-12-17, bug ở APP-13) | Deployment mới vẫn được gửi trong 10 s; lượt điều phối đi hết các deployment `running`, không dừng ở 50 cái cũ nhất |
| OTA-21 | I | Deployment nhiều wave đang chạy, wave 1 fail (thêm 2026-12-17, tách vế dashboard của OTA-09) | Trang deployment trên dashboard hiện từng wave và trạng thái từng đích (chờ, đã gửi, xong, fail, dừng) theo `GET /v1/deployments/{id}`; wave bị dừng hiện rõ lý do |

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

## P. Điều phối — phía robotics-backend (M2–M3) — *thêm 2026-12-08: ADR-0020, ADR-0024, RBE-0001; SVC, LDR, EVB, TAK, CMP thuộc M2b; FLT, TRF, LSE, ALC, PLN, PRF thuộc M3*

| ID | Tầng | Kịch bản | Kết quả mong đợi |
|---|---|---|---|
| SVC-01 | U | Mọi `api/testvectors` qua kiểu typify | valid parse được, invalid bị từ chối |
| SVC-02 | I | Client không cert hoặc CN khác `mechops-server` | Bắt tay TLS bị từ chối hoặc 403, có log |
| SVC-03 | I | Instance lên rồi bị kill -9 | `status` retained `online` kèm epoch, sau đó LWT `offline` |
| SVC-04 | U | Cấu hình ttl ngoài 500–5000 | Không khởi động, lỗi rõ |
| SVC-07 | I | `--client-ca` gộp CA của instance với CA gói gốc (thêm 2026-12-20, ADR-0034; SVC-05, SVC-06 đã giữ chỗ trong plan m2b-khung-service) | Cert gói ba tầng (CA gói gốc → CA tenant → leaf) gọi được Package API của đúng tenant, tenant khác → 403; cert gói cũ do CA instance ký và cert platform vẫn qua. File thiếu CA gói gốc → cert ba tầng bị từ chối ở bắt tay TLS, có log |
| LDR-01 | I | Hai instance cùng khởi động | Đúng một bên giữ lock, epoch tăng đúng 1 |
| LDR-02 | I | Cắt kết nối PG của bên chỉ huy | Ngừng phát lease trong ≤ ttl/2; bên kia lên với epoch+1 |
| LDR-03 | I | Instance dự phòng | Không publish gì trên `devices/+/coord/lease` |
| EVB-01 | I | 1000 thay đổi qua hai lần đổi chỉ huy | `seq` liên tục, không trùng, không hụt |
| EVB-02 | I | Broker mất 10 s | Outbox phát lại đúng thứ tự |
| EVB-03 | I | Snapshot `tasks`/`plan` | Trả `seq` watermark khớp outbox |
| EVB-04 | I | Sự kiện lớn hơn giới hạn (65 KB, dưới `max_packet_size` 66KB của EMQX) | `append` từ chối, transaction rollback, không tốn `seq`; tin lớn nhất còn được nhận qua broker |
| TAK-01 | I | POST trùng `Idempotency-Key` cùng body / khác body | Trả lại kết quả cũ / 409 |
| TAK-02 | I | Thiếu `Idempotency-Key` hoặc `If-Match` | 428 |
| TAK-03 | I | Cancel với version cũ / task đã kết thúc | 412 / 409 |
| TAK-04 | U | Chuyển trạng thái sai | Bị từ chối; chỉ pending→assigned→running→done/failed/cancelled |
| TAK-05 | I | `params` sai schema của task-type | 400 chỉ rõ đường dẫn field sai |
| TAK-06 | I | Thêm task-type chỉ bằng cấu hình | Có trong `GET task-types`, task mới ghi `schemaVersion` |
| TAK-07 | I | Tenant không phục vụ / task của tenant khác | 404 `unknown_tenant`; task tenant khác trả y hệt task không có |
| TAK-08 | I | Body lớn hơn 64 KB | 413 `too_large`, không tạo task |
| CMP-01 | I | Nạp bản đồ trùng nội dung | Cùng digest, không tạo version mới |
| CMP-02 | I | Tải theo `uri` | sha256 tải về khớp `digest` |
| CMP-03 | I | Phát hành version mới | Sự kiện map; version cũ vẫn tải được, không đổi |
| CMP-04 | I | Bản đồ của tenant khác, version không có | Cùng một 404 `not_found`; không khai `maps` → `not_supported`; log không có `uri` |
| CMP-05 | I | Nạp bản đồ sai | File rỗng, quá cỡ, sai chữ ký, `mapId`/`frame` sai → thoát khác 0, không ghi hàng nào; `frame` phải theo pattern `^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$` như `active-map.frame` (`a b`, `kho/1` → từ chối, nạp qua gói → 400), để mọi bản đã nạp bật làm bản đang dùng được mà `map.activated` và `coord/map` vẫn đúng schema |
| CMP-06 | I | Nạp bản đồ kèm `graph.json` | `map-meta.graph` đúng schema; tải `graph.uri` khớp digest; đồ thị sai → không ghi; không có đồ thị → `/graph` 404 |
| CMP-07 | I | Gói nạp bản đồ qua Package API (ADR-0032) | Gói khai `mapping` và đang bật → version mới + đúng một `map.published`. Gói không khai `mapping` hoặc chưa bật → 403. File sai → 400 như CMP-05, không ghi hàng nào. Trùng digest → không version mới |
| CMP-08 | I | Hai lần nạp đồng thời cùng `mapId` | Ra version liên tiếp, không trùng số; mỗi version đúng một `map.published`, theo thứ tự `seq` |
| FLT-01 | I | Robot không có `coord` | `obstacle`, không có tin nào tới `coord/lease` của nó |
| FLT-02 | I | Device bị gỡ hoặc thu hồi | Nhả lease, đoạn của nó giữ như vật cản |
| FLT-03 | I | File sổ robot hỏng khi đang chạy | Giữ sổ cũ, log lỗi nêu tên file; robot đang có lease không bị ảnh hưởng |
| FLT-04 | I | Progress/ack từ device không có trong sổ | Bỏ qua: không lease, không đặt chỗ, không dòng `robot_plan` |
| FLT-05 | I | Chỉ huy cũ (epoch cũ) áp sổ robot sau khi mất khoá | Bị chặn (fencing), `fleet_robots` không đổi |
| FLT-06 | I | File sổ hợp lệ nhưng không có khoá tenant của service | Giữ sổ cũ, log lỗi một lần như FLT-03, không release robot nào; muốn xoá hết phải ghi mảng rỗng |
| TRF-01 | U | Hai yêu cầu cùng đoạn đồng thời | Đúng một được cấp |
| TRF-02 | I | Hai robot xin cùng ngã tư cách 100 ms, kèm tin trùng | Đúng một grant |
| TRF-03 | U | Robot `unreachable` | Đoạn của nó vẫn bị chặn, robot khác đi vòng |
| TRF-04 | U | `graph.json` sai ngữ nghĩa | Id trùng, `from`/`to` không có, zone chưa khai, `lengthM` không dương, `frame` khác → từ chối cả đồ thị, chỉ rõ phần tử |
| TRF-05 | I | File vật cản tĩnh đổi khi đang chạy | Áp theo digest thành đặt chỗ `blocked`; file hỏng thì giữ bản cũ; hỏng lúc khởi động thì không khởi động |
| TRF-06 | I | `traffic clear` | Gỡ mọi đặt chỗ của device; chỉ huy đọc lại sổ ở chu kỳ quét kế tiếp |
| TRF-07 | I | Kết quả theo `requestId` quá hạn giữ | Chỉ huy dọn khỏi `traffic_requests` (và sổ trong RAM) sau hạn giữ (mặc định 10 phút); trong hạn gửi lại vẫn trả kết quả cũ |
| TRF-08 | I | `traffic clear` với `--tenant`/`--map-id`/`--device` sai pattern | Thoát ≠ 0, thông báo nêu tham số sai, không xoá hàng nào |
| LSE-01 | I | Grant | Message Expiry = `ceil(ttl/1000)`, không retained, đủ `epoch`/`seq`/`id` |
| LSE-02 | I | Robot đang đi | Gia hạn trước khi trôi qua ttl/2 |
| LSE-03 | I | Ack `rejected` từng lý do | Không gửi lại mù quáng, cập nhật sổ robot |
| LSE-04 | I | Mất progress quá ngưỡng | `unreachable`, ngừng gia hạn, phát sự kiện plan |
| LSE-05 | I | Robot có mạng lại | Không cấp lại lease cũ; chỉ grant mới sau khi tính lại |
| LSE-06 | I | Robot của task bị gỡ tuyến khi `unreachable` | `robot_plan` và sự kiện plan không còn `leaseId`/`segments` cũ; đặt chỗ vẫn `blocked` tới khi robot báo lại (LSE-08) hoặc người gỡ |
| LSE-07 | I | Robot `holding` chờ đặt chỗ | Không thử lại ở mỗi progress (≤ 2 lần/s khi không có gì nhả); đoạn chặn vừa nhả → grant ở progress kế (≤ 300 ms) |
| LSE-08 | I | Robot `unreachable` (hoặc gỡ khỏi sổ rồi có lại) báo tiến độ lại khi không còn tuyến | Đặt chỗ `blocked` ở các đoạn robot không đứng trên được nhả, `idle`; đoạn robot báo đang đứng giữ lại (LSE-11) (lộ trình mục 2: giữ tới khi robot báo lại hoặc người gỡ; sửa 2026-12-13: bản trước nhả cả đoạn đang đứng) |
| LSE-09 | I | Robot nhận tuyến (lệnh `assign` của máy lease) mà đặt chỗ đầu bị chặn | Có dòng `robot_plan` `holding` kèm `taskId` ngay, trước grant đầu |
| LSE-10 | I | Đoạn được nhả từ ngoài máy lease (`traffic clear`) khi robot đang `holding` chờ đoạn đó | Robot nhận grant trong ≤ 1 s, không đợi chu kỳ quét sổ (mặc định 5 s) |
| LSE-11 | I | Robot mất liên lạc, có lại, báo đang đứng trên một đoạn (không còn tuyến) | Giữ đúng đoạn đó `blocked` (vật cản đỗ), nhả các đoạn còn lại; robot khác không được cấp đoạn đó; `blockedSegments` = đoạn đó. Progress không kèm đoạn → không nhả gì, vẫn `unreachable` |
| LSE-12 | I | Robot hết tuyến (tới đích) | `release` gửi robot; giữ đúng đoạn robot đang đứng `blocked` (vật cản đỗ), nhả phần còn lại; robot khác không được cấp đoạn đó; `blockedSegments` = đoạn đó; nhận tuyến mới thì đặt chỗ mới thay đoạn đỗ (đoạn không thuộc tuyến mới được nhả, robot đang chờ nó được cấp) |
| LSE-13 | I | Robot đang đứng ở một đoạn nhận tuyến mới không chứa đoạn đó | Grant chỉ gồm cửa sổ mới, nhưng đoạn đang đứng vẫn giữ tới khi robot báo đã sang cửa sổ mới (cùng `leaseId`, không gửi grant thêm); robot khác chờ đoạn đó chỉ được cấp sau mốc này |
| LSE-14 | I | Robot `holding` (đặt chỗ cửa sổ bị chặn) đang đứng trên một đoạn | Giữ đoạn đang đứng `blocked` trong lúc chờ; robot khác không được cấp đoạn đó; đặt chỗ thành công thì đoạn đó vào đặt chỗ mới |
| LSE-15 | I | Hai robot chờ nhau (vòng chờ đặt chỗ: A giữ chỗ B cần, B giữ chỗ A cần) | Robot có đường vòng được tính lại tuyến tới đúng đích cũ, né đoạn/zone robot kia giữ, và được cấp; robot kia đi tiếp khi đoạn được nhả. Không có đường vòng: log `lease.deadlock` một lần mỗi vòng, metric, chờ người gỡ |
| LSE-16 | I | Robot rảnh chưa từng có tuyến báo progress lần đầu trên một đoạn | Giữ đúng đoạn đó `blocked` (vật cản đỗ, như LSE-12); robot khác không được cấp đoạn đó tới khi robot rời đi; nhận tuyến thì đặt chỗ mới thay đoạn đỗ (bug tìm ở plan v2-chang 2026-12-14: robot đứng yên vô hình với robot khác) |
| LSE-17 | I | Huỷ task của robot đang đứng trên đoạn mà robot khác đang chờ (thêm 2026-12-20, bug, robotics-backend) | Đoạn đang đứng không lúc nào trống, kể cả khi robot bị huỷ chưa gửi progress nào sau đó: robot chờ không được cấp; phần còn lại của tuyến được nhả; robot bị huỷ rời đi thì robot chờ được cấp |
| LSE-18 | I | Kho lỗi đúng lúc thu đặt chỗ về đoạn robot đang đứng khi robot hết tuyến (thêm 2026-12-20, bug, robotics-backend) | Không nhả gì: robot đang chờ không được cấp vào đoạn có xe. Kho hồi lại → progress kế tiếp thu đặt chỗ về đúng đoạn đang đứng `blocked`, `blockedSegments` = đoạn đó; lỗi ở bước đánh dấu `blocked` cũng được thử lại |
| ALC-01 | I | Task mới, có robot rảnh | `pending → assigned`, robot gần nhất theo đồ thị |
| ALC-02 | I | Không robot rảnh | Task ở `pending`, không lỗi |
| ALC-03 | I | Robot được giao rớt mạng | Task `failed` hoặc giao lại theo cấu hình, có sự kiện |
| ALC-04 | I | Robot đi hết tuyến | `assigned → running` (ack `accepted` đầu tiên mang `taskId`) → `done` (progress `idle` ở đoạn cuối), có `release`, robot nhận task kế |
| ALC-05 | I | Huỷ task `assigned`/`running` | `release` lease ≤ ttl/2, robot rảnh, không phân công lại task đã huỷ |
| ALC-06 | I | Kill -9 chỉ huy ngay sau commit `assigned` | Bên mới giao tuyến cho đúng robot đã ghi, không phân công lần hai, không task kẹt `assigned` không có lease |
| ALC-07 | I | Tạo task có điểm không có trên bản đồ đang điều phối, hoặc không có đường | 400 `invalid_params` chỉ đúng tham số; không tạo task, không sự kiện, không lease |
| ALC-08 | I | Tạo task khi bản đồ điều phối chưa nạp | Task vẫn tạo (không kiểm điểm); đọc lại bản đồ tối đa một lần mỗi khoảng chờ, log warn không lặp mỗi request; nạp xong thì kiểm điểm |
| ALC-09 | I | Robot tới đích đúng lúc kho không ghi được `done` (thêm 2026-12-20, bug, robotics-backend) | Kho hồi lại → task `done` đúng một lần, robot nhận task kế; không kẹt `running` |
| ALC-10 | I | Robot mất liên lạc khi đang chạy trên đoạn cuối, kho không ghi được `failed`, rồi robot có lại (thêm 2026-12-20, bug, robotics-backend) | Kho hồi lại → task `failed` đúng một lần (ALC-03); không bao giờ `done` khi robot chưa báo `idle` ở đích |
| PLN-01 | I | 200 lần gia hạn cùng đoạn | 0 sự kiện plan; đổi đoạn thì đúng 1 |
| PLN-02 | I | Robot mất liên lạc bị gỡ tuyến, đặt chỗ còn `blocked` | `robot-plan` có `blockedSegments` đúng các đoạn đó; robot báo lại hoặc `traffic clear` → field biến mất, đúng một sự kiện plan (sửa 2026-12-12: bản trước ghi "báo lại vẫn còn", trái lộ trình mục 2 — LSE-08) |
| PLN-03 | I | Robot `leased` còn giữ thêm đoạn đang đứng ngoài cửa sổ (LSE-13) | `robot-plan` có `blockedSegments` = đoạn đó; robot sang cửa sổ → field biến mất, đúng một sự kiện plan |
| PRF-01 | I | 200 robot × 10 Hz (sim trong repo) | p99 progress→lease < 200 ms |

## Q. Điều phối E2E (M3) — *thêm 2026-12-08: 10 kịch bản kiểm chứng của ADR-0020 trên `mechops-agent/sim`, E2E ở repo chính; số ID trùng số kịch bản. **COE-01, 02, 04, 09 phải xanh trên sim trước khi chạy điều phối trên robot thật***

| ID | Tầng | Kịch bản | Kết quả mong đợi |
|---|---|---|---|
| COE-01 | I | E2E (KB 1, **bắt buộc trước robot thật**): robotics-backend chết giữa ca | Mọi robot dừng trong ≤ ttl, không robot nào ra khỏi đoạn đã cấp |
| COE-02 | I | E2E (KB 2, **bắt buộc trước robot thật**): hai instance cùng ra lệnh | Agent chỉ theo epoch cao nhất; không đoạn nào bị hai robot giữ |
| COE-03 | I | E2E (KB 3): hai robot xin cùng ngã tư trong 100 ms | Đúng một robot được cấp ngã tư |
| COE-04 | I | E2E (KB 4, **bắt buộc trước robot thật**): robot rớt mạng 30 s | Robot rớt mạng tự dừng; robot khác tính lại; có mạng lại không tự chạy |
| COE-05 | I | E2E (KB 5): hủy task đúng lúc đang giao | Task kết thúc `cancelled`, robot không nhận việc |
| COE-06 | I | E2E (KB 6): agent N và N-1 chạy chung | Agent N-1 bị coi là vật cản |
| COE-07 | I | E2E (KB 7): thêm loại task mới | Thêm loại task: form hiện, chạy hết vòng đời, không commit ở platform (thay TSK-01) |
| COE-08 | I | E2E (KB 8): platform khởi động lại khi đang có 200 sự kiện | Platform phát hiện hụt `seq`, tải lại ảnh; dashboard khớp |
| COE-09 | I | E2E (KB 9, **bắt buộc trước robot thật**): e-stop khi robotics-backend treo nhưng vẫn giữ kết nối | E-stop dừng robot ≤ 1 s mà không qua robotics-backend |
| COE-10 | I | E2E (KB 10): tải 200 robot × 10 Hz | p99 < 200 ms với 200 robot × 10 Hz |

## R. Gói tính năng (M3) — *thêm 2026-12-09: M3b, ADR-0025, `13-goi-tinh-nang.md`; APP-01..03, 05, 07 ở platform, APP-04, 06, 08 E2E, APP-09..11 ở agent*

| ID | Tầng | Kịch bản | Kết quả mong đợi |
|---|---|---|---|
| APP-01 | I | Manifest gói sai schema, image không theo digest, thiếu chữ ký hay kết quả kiểm giấy phép | Gói không vào Kho, lý do rõ |
| APP-02 | I | Bật gói cho nhóm có robot thiếu `requires` | Robot đó bị loại khỏi đích kèm lý do; robot khác vẫn triển khai |
| APP-03 | I | Hai gói cùng ghi một topic trên cùng robot, ngoài nhóm chế độ | Không cho bật, chỉ rõ topic và gói |
| APP-04 | I | E2E: đổi chế độ mapping → navigation trên sim, gói mới không khoẻ trong N giây | Rollback về chế độ cũ, gói cũ chạy lại |
| APP-05 | I | Đổi chế độ khi robot đang giữ task | Bị chặn, không deployment nào được tạo |
| APP-06 | I | E2E: gói `fleet` cài lên máy edge qua OTA builtin | Thành phần chạy với cert CN `pkg-<id>`, chỉ publish được `services/<id>/#` |
| APP-07 | I | Gỡ gói đang được gói khác `requires` | Bị chặn, chỉ rõ gói phụ thuộc |
| APP-08 | I | E2E: bật `slam-2d` trên sim, lập bản đồ | Bản đồ vào robotics-backend (`map.published`) và hiện trên 3D twin |
| APP-09 | I | Manifest OTA một gói nhiều container, có giới hạn CPU/RAM, thiết bị, mạng | Agent tạo đúng các container với đúng giới hạn; một container không khoẻ → cả gói rollback |
| APP-10 | I | Agent chạy ở chế độ máy edge | `inventory` khai `kind: edge`; agent không cần probe vẫn nhận và chạy gói |
| APP-11 | I | Deployment có `replaces` (đổi chế độ) ở agent, gói mới không khoẻ | Gói cũ chạy lại; nửa phía agent của APP-04 |
| APP-12 | I | Container trong manifest OTA có `packageIdentity: true` (ADR-0031) | Agent sinh khoá trên máy, xin cert qua platform bằng cert agent, gắn cert/khoá/CA chỉ đọc vào container; khoá không xuất hiện trong MQTT hay log; gia hạn trước hạn. Gia hạn gửi platform deployment đã cài bản gói đang chạy: sau `ota.rollback` thủ công là deployment gốc của bản được chạy lại, không phải `deploymentId` của lệnh rollback. |
| APP-13 | I | Agent xin cert gói `pkg-<id>` (ADR-0031) | Agent không phải đích của deployment đang hiệu lực của gói đó trong tenant → 403; đúng → cert CN `pkg-<id>`, đúng một `O` = tenant, hạn ngắn; đích đã cài xong (`succeeded`) vẫn được gia hạn dù deployment sau đó `failed` hay `cancelled` (bản đó vẫn chạy trên máy), tới khi agent cài xong một deployment mới hơn của cùng gói hoặc gói bị gỡ |
| APP-14 | I | Bật gói thứ hai cùng interface `exclusive` (ví dụ `traffic@1`, ADR-0031) | Thay thế trong một thao tác: `package.disabled` gói cũ rồi `package.enabled` gói mới, `seq` liên tiếp; không lúc nào hai gói cùng chủ |
| APP-15 | U | Bật gói mà thành phần khai cấu hình chạy: `network`, `resources`, `devices`, `env`, `command`, `volumes`, `packageIdentity` (thêm 2026-12-18, bug: platform chỉ gửi image + digest) | Manifest OTA của từng vai mang đủ cấu hình đó theo đúng dạng `ota-manifest` (mạng → `network.mode`, thiết bị → `{host}`), qua được kiểu sinh từ `specs/`; thành phần không khai gì → container chỉ có image + digest như cũ |
| APP-16 | U | Container của gói chạy trên máy có agent (thêm 2026-12-18, ADR-0032: thành phần gói cần biết robot của mình) | Agent thêm `MECHOPS_DEVICE_ID` = deviceId của agent vào env mọi container nó dựng, ghi đè biến cùng tên trong manifest; giá trị không vào log |
| APP-17 | U | Cert gói theo tenant (thêm 2026-12-18, ADR-0034, mechops-platform) | Cert gói của hai tenant ký bởi hai CA trung gian khác nhau cùng gốc CA gói; `tenantCaPem` là CA trung gian đúng tenant; `certPem` gồm leaf + CA trung gian, xác thực được tới gốc |
| APP-18 | U | Agent gắn CA tenant cho container gói (thêm 2026-12-18, ADR-0034, mechops-agent) | Response có `tenantCaPem` → file `tenant-ca.pem` chỉ đọc cạnh `tls.crt`, env `MECHOPS_PACKAGE_TENANT_CA`; không có → như cũ |
| APP-19 | U | Chỗ giữ cấu hình trong `env` của thành phần (thêm 2026-12-18, ADR-0034, mechops-platform) | `${config.<đường>}`, `${tenant}`, `${backend.url}` được điền trong lệnh OTA (chuỗi nguyên, số/bool thành chuỗi, object thành JSON); đường không có giá trị → `config_missing`, không gửi lệnh |
| APP-20 | U | Bật gói kèm cấu hình theo tenant (thêm 2026-12-18, ADR-0034, mechops-platform) | `config` sai `config` schema của manifest → 400 `config_invalid`; trường thiếu có `default` → điền mặc định; ảnh trạng thái bản cài trả `config` |
| APP-21 | I | Cấu hình gói của tenant còn khi gói thôi bật (thêm 2026-12-19, bug, mechops-platform) | Đổi chế độ đi rồi về, bị gói exclusive khác thay, hoặc gỡ khỏi robot cuối rồi bật lại không gửi `config` → đúng cấu hình đã lưu; tenant khác không thấy |
| APP-22 | U | `init-ca` bị ngắt giữa lúc ghi CA (thêm 2026-12-19, bug, mechops-platform) | Chạy lại `init-ca` tự sinh phần dở; không kẹt ở trạng thái có khoá mà không có cert. Đã kẹt sẵn từ bản cũ (có khoá, thiếu cert) thì không sinh đè, lỗi nêu tên file |
| APP-23 | I | Form cấu hình gói trên trang Kho gói (thêm 2026-12-20, ADR-0034, mechops-platform) | Form dựng từ khối `config` của manifest bất kỳ gói nào; hiện cấu hình đang lưu; thiếu trường bắt buộc hoặc sai kiểu, dạng → báo tại trường, không gửi; trường để trống không gửi (platform điền mặc định); dạng schema lạ → ô JSON; không sửa gì → không gửi `config` (platform dùng bản đang lưu). Kiểm ở mức logic; trang chạy thật kiểm ở SLM-01 |

## S. Sự kiện device của platform (M2–M3) — *thêm 2026-12-11: ADR-0024, WEB-0005 (repo platform); danh tính service, outbox có `seq`, ảnh trạng thái cho robotics-backend; cả nhóm ở platform*

| ID | Tầng | Kịch bản | Kết quả mong đợi |
|---|---|---|---|
| PEV-01 | I | 1000 thay đổi thiết bị, server khởi động lại hai lần giữa chừng | `seq` liên tục, không trùng, không hụt |
| PEV-02 | I | Broker mất 10 s trong lúc có thay đổi | Outbox phát lại đủ và đúng thứ tự |
| PEV-03 | I | Tải ảnh trạng thái trong lúc đang có thay đổi | Ảnh cộng các sự kiện có `seq` > watermark cho ra đúng trạng thái thật |
| PEV-04 | I | Cert service thử publish vào `services/platform/#`, subscribe `agents/+/#`, và chạm topic của tenant khác | Cả ba bị từ chối và bị ngắt kết nối |
| PEV-05 | I | Cert service gọi endpoint ảnh trạng thái | Chỉ thấy thiết bị của tenant ghi trong `services`; CN lạ hoặc đã thu hồi nhận `403` |
| PEV-06 | I | Hai instance `svc-coord-a` và `svc-coord-b` cùng kết nối | Cả hai giữ được phiên và nhận cùng dãy `seq` |
| PEV-07 | I | Thu hồi một service đang kết nối | Phiên bị ngắt, kết nối lại bị từ chối, gia hạn cert nhận `403` |
| PEV-08 | I | Sự kiện lớn hơn 65 KB (ví dụ `capabilities` rất dài) | Bị từ chối lúc ghi, transaction rollback, không tốn `seq`; sự kiện kế tiếp vẫn phát được với `seq` liền kề |
| PEV-09 | I | Agent khai `capabilities` trong inventory, rồi khai khác đi | Lưu theo device; `device.added` và ảnh trạng thái mang đúng giá trị; đổi → đúng một `device.capabilities_changed` mang giá trị mới; khai lại y nguyên hoặc chỉ đổi thứ tự → không phát; thiếu field = rỗng |

## T. Robotics-backend bản 2: kernel + gói (M3) — *thêm 2026-12-13: ADR-0029; EXT-44 E2E ở repo chính, còn lại ở robotics-backend*

| ID | Tầng | Kịch bản | Kết quả mong đợi |
|---|---|---|---|
| EXT-01 | I | Gói đang bật đăng ký `provides` hợp lệ và 1 loại task | Interface và loại task hiện trong `GET /packages`, `GET /task-types` ≤ 1 s. Kernel không khởi động lại |
| EXT-02 | I | Cert không phải `pkg-*` (platform, device) gọi API gói | 403, không ghi gì |
| EXT-03 | I | Cert `pkg-a` đăng ký cho id `b` | 403 |
| EXT-04 | I | Gói không có trong danh sách đang bật của tenant | 403 `package_not_enabled` |
| EXT-05 | I | Đăng ký interface không khai trong `provides` của manifest đã bật | 403 |
| EXT-06 | I | Interface sai major (`traffic@2` khi kernel hỗ trợ `@1`) | 409 `interface_incompatible`, không đăng ký phần nào |
| EXT-07 | I | Tên loại task không có tiền tố `<pkg>.`, hoặc trùng loại đã có | 400 hoặc 409. Loại đang có không đổi |
| EXT-08 | I | Một trong N loại task sai schema, hoặc schema > 64 KiB, hoặc > 32 loại | 400, không loại nào được đăng ký (nguyên khối) |
| EXT-09 | I | Gói khởi động lại, đăng ký lại y hệt | Idempotent: không sự kiện trùng, task đang chạy không đổi |
| EXT-10 | I | Đăng ký lại, đổi schema, trong lúc có task đang chạy | Task cũ giữ phiên bản schema cũ. Task mới kiểm theo schema mới |
| EXT-11 | I | Đăng ký lại, bỏ một loại task đang có task `pending` | Task `pending` → `failed: type_removed`. Task đã claim chạy tiếp |
| EXT-12 | I | Gói thứ hai đăng ký `traffic@1` khi đã có chủ sống | 409 `slot_taken`. Chủ cũ không đổi |
| EXT-13 | I | Đổi gói giao thông (gỡ A, bật B) khi robot đang chạy | Không lúc nào hai chủ cùng cấp (epoch). Robot dừng an toàn ở cuối đoạn đã cấp rồi đi tiếp dưới B. Không lease nào bị cấp trùng |
| EXT-14 | I | Chủ `traffic` cũ (epoch cũ) còn sống, gửi lease sau bàn giao | Agent bỏ qua lease epoch cũ (theo LSE và COE hiện có). Kernel từ chối ghi |
| EXT-15 | I | Chủ `traffic` chết giữa lúc 10 robot đang chạy | Lease hết hạn, robot dừng ở cuối đoạn đã cấp. Interface `unavailable`. Không robot nào đi vào đoạn chưa cấp |
| EXT-16 | I | Chủ `traffic` sống lại hoặc chủ mới lên | Đọc lại trạng thái đã lưu. Đoạn robot đang đứng vẫn bị giữ (LSE-11). Cấp tiếp, không đâm (hai robot không cùng đoạn) |
| EXT-17 | I | Không có gói `allocation`, tạo task `transport` | Task `pending` kèm `capability_missing: allocation`. Gói lên → task được giao |
| EXT-18 | I | Tenant không có gói `traffic` nào | Tạo task cần robot đi → 503 `capability_missing`. Kernel vẫn phục vụ bản đồ, robot, task-types |
| EXT-19 | I | Heartbeat ngừng quá TTL | Interface và loại task `available: false`. Tạo task loại đó → 503 `handler_unavailable`. Gói khác không ảnh hưởng |
| EXT-20 | I | Handler chết khi robot đang chạy chặng của nó, quá ân hạn | Task `failed: handler_gone` đúng một sự kiện. Robot giữ đúng đoạn đang đứng (LSE-11). Tài nguyên gói giữ được nhả |
| EXT-21 | I | Gói sống lại trong ân hạn | Giữ claim, robot và tài nguyên. Không có `failed` |
| EXT-22 | I | Gói bị gỡ trên giao diện (`package.disabled`) | Như EXT-20 nhưng ngay lập tức. Gọi API sau đó → 403 |
| EXT-23 | I | Heartbeat đúng ranh giới TTL (TTL − 1 ms và TTL + 1 ms) | Trước ranh giới: sống. Sau ranh giới: hết hạn. Không nhấp nháy `available` |
| EXT-24 | I | Hai bản sao cùng handler claim một task cùng lúc | Đúng một bên thắng, bên kia 409 |
| EXT-25 | I | Gói claim task của loại không phải của mình | 403 |
| EXT-26 | I | Chuyển trạng thái sai (`done → running`, `pending → done`, chưa claim) | 409, trạng thái không đổi |
| EXT-27 | I | Platform huỷ task khi handler đang chạy | Handler nhận sự kiện. Robot dừng giữ chỗ. Transition sau đó → 409 `task_cancelled` |
| EXT-28 | I | Gửi lại transition cùng `idempotencyKey` | Một lần chuyển, một sự kiện |
| EXT-29 | I | Đổi lãnh đạo kernel giữa lúc claim. Request mang epoch cũ | Lãnh đạo mới giữ claim. Request epoch cũ bị từ chối |
| EXT-30 | I | Handler giữ robot đang làm task của handler khác | 409. Gói `allocation` không bao giờ giao robot đang bị giữ |
| EXT-31 | I | Handler xin chặng cho robot mình không giữ | 403 |
| EXT-32 | I | Chặng tới node không có trong bản đồ, hoặc không có đường | 422, robot không bị cấp gì |
| EXT-33 | I | Robot rớt mạng giữa chặng của handler | `leg.failed: unreachable` gửi handler. Không quyết trong ân hạn → task `failed` |
| EXT-34 | I | Thay `coord-routing` bằng gói tính tuyến giả (tuyến khác, cùng đồ thị) | `traffic` dùng tuyến của gói mới, không sửa kernel. Kernel binary giữ nguyên digest |
| EXT-35 | I | Thay `coord-alloc` bằng gói phân công giả (chọn robot xa nhất) | Task được giao đúng robot gói giả chọn. Kernel giữ nguyên digest |
| EXT-36 | I | Giữ `segment:*` đang trống | Kernel uỷ quyền cho chủ `traffic`, `hold.granted`. Không robot nào được lease đoạn đó tới khi nhả |
| EXT-37 | I | Giữ đoạn đang có robot lease | `pending`. Không cấp đoạn cho robot mới. Robot đang ở trên đi tiếp. Granted khi robot rời |
| EXT-38 | I | Giữ tài nguyên chưa khai | 403 |
| EXT-39 | I | Hold hết TTL không gia hạn | Tự nhả, `hold.expired`. Robot chờ được cấp |
| EXT-40 | I | Bộ 2 đoạn, một đoạn bận, và hai gói giữ chồng nhau | Không giữ đoạn nào tới khi cả bộ trống. Bên đến sau `pending` theo thứ tự. Không vòng chờ với robot |
| EXT-41 | I | Giữ `segment:*` khi không có chủ `traffic` | 503 `capability_missing`, không giữ một nửa |
| EXT-42 | I | Kiểm cây phụ thuộc của kernel | Kernel không phụ thuộc `rbe-lease`, `rbe-alloc`, crate traffic hay routing (`cargo tree` trong CI) |
| EXT-43 | I | Toàn bộ nhóm P (LSE, TRF, ALC, PLN, FLT, PRF-01) chạy trên kernel + 4 gói mặc định | Xanh nguyên vẹn, không sửa test. PRF-01 p99 < 200 ms. Gói treo hoặc gọi dồn API → 429 riêng gói đó, không ảnh hưởng PRF |
| EXT-44 | I | E2E (repo chính, sim) | Bật gói mẫu từ Kho gói → form hiện → tạo task → robot sim chạy xong. Đổi gói giao thông từ giao diện khi robot chạy → không đâm, chạy tiếp. Gỡ gói → form mất. Kernel không redeploy |
| EXT-45 | I | Gói tenant A đọc hoặc ghi task, tài nguyên, sự kiện, slot của tenant B | 403 hoặc 404, không lộ dữ liệu. Chủ `traffic` của A không nhận progress của robot tenant B |
| EXT-46 | I | E2E (repo chính, không trình duyệt, ADR-0030) | Ghi `--packages-file` bật gói mẫu → loại task và form hiện trong `GET /task-types` → tạo task → robot sim chạy xong. Đổi chủ `traffic@1` khi robot chạy → không hai robot cùng giữ một đoạn, robot chạy tiếp. Gỡ gói → loại task mất. Kernel không khởi động lại |
| EXT-47 | I | Platform phát `package.enabled`/`package.disabled` trên kênh B (ADR-0031) | Kernel đổi danh sách gói đang bật không khởi động lại; tin có `seq` cũ hơn tin đã áp bị bỏ; `--packages-file` chỉ còn cho dev và test; hàng gói đang bật trong Postgres có `provides` không đọc được → đọc danh sách báo lỗi nêu tenant và gói (lúc khởi động thì không khởi động, vòng quét giữ danh sách cũ và ghi log), không coi gói như không cung cấp gì; topic sự kiện platform (`services/platform/events/...`) dựng và tách ở module topic (`rbe-fleet`), giữ nguyên từng byte |

## U. Pipeline bản đồ SLAM (M3) — *thêm 2026-12-17: ADR-0032; gói `slam-mapping` (ADR-0032 gọi là ban-do-slam; đổi theo quy ước tên tiếng Anh) ở mechops-packages, E2E mô phỏng ở repo chính (ROS 2 Jazzy + Gazebo Harmonic, robot và thế giới của `graph_slam`). SLM-14..23 là test của gói, chạy ở mechops-packages. "Ngưỡng" là tham số ghi trong plan, số đo vào evidence*

| ID | Tầng | Kịch bản | Kết quả mong đợi |
|---|---|---|---|
| SLM-01 | I | Admin bật gói và nhập cấu hình trên trang Kho gói bằng trình duyệt (APP-23); một robot mô phỏng quét thế giới kho, đóng phiên | Gói chạy với cấu hình vừa nhập; nhập sai thì trang báo tại trường và không gửi. `{mapId}` (lưới 2D) và `{mapId}-3d` (mesh `glb`) version 1 vào robotics-backend và hiện trên dashboard, không thao tác tay. Lưới 2D khớp tường thật của thế giới Gazebo (IoU ≥ ngưỡng) |
| SLM-02 | I | Ba agent robot trong một môi trường, quét cùng lúc vùng chồng nhau | Một bản đồ ghép; dữ liệu ba robot không lẫn nhau (namespace theo `deviceId`); sai lệch ghép ≤ ngưỡng so với ground truth; ba robot hiện đúng vị trí trên cùng bản đồ |
| SLM-03 | I | Quét thêm vào bản đồ cũ: phiên mới trên `mapId` đã có, có vùng chồng với version N | Version N+1 chứa vùng cũ và vùng mới, vùng chồng lệch ≤ ngưỡng; version N vẫn tải được, không đổi |
| SLM-04 | I | Quét thêm không có vùng chồng, hoặc ghép khớp kém | Không ghép bừa: phiên lỗi `no_overlap`, không version mới, version cũ giữ nguyên |
| SLM-05 | I | Đứt mạng robot ↔ edge giữa phiên rồi có lại | SLAM không chết; dưới ngưỡng thời gian → phiên chạy tiếp; quá ngưỡng → phiên lỗi rõ ràng. Không version dở nào được nạp |
| SLM-06 | I | Robot tenant khác hoặc cert gói sai nối vào router zenoh | Bị từ chối, không message nào vào SLAM; robot đúng tenant không bị ảnh hưởng |
| SLM-07 | I | Tắt gói `slam-mapping` giữa phiên quét | Phiên huỷ, không nạp version dở; bridge trên robot dừng, dữ liệu cảm biến ngừng ra khỏi robot |
| SLM-08 | I | Mở phiên thứ hai trên cùng `mapId` khi phiên trước chưa đóng | 409 `session_busy`; `mapId` khác chạy song song được |
| SLM-09 | I | Robot đứng yên, hoặc môi trường suy biến (hành lang dài không đặc điểm) | Không nạp bản đồ rỗng hay hỏng: dưới ngưỡng keyframe/điểm → lỗi `insufficient_data` |
| SLM-10 | I | Robot hiện realtime khi quét và khi vận hành | Pose trong frame bản đồ tới dashboard ≤ 3 s, lệch ≤ 0,5 m so với ground truth Gazebo; robot ở frame khác → không vẽ (MAP-04) |
| SLM-11 | I | Băng thông và tài nguyên | Sau lọc voxel, dữ liệu mỗi robot ≤ ngưỡng Mbit/s; ba robot cùng lúc SLAM theo kịp thời gian thực (scan bị rơi ≤ ngưỡng). Số đo ghi vào evidence |
| SLM-12 | I | Mesh vượt ngưỡng tam giác hoặc cỡ file | Bộ xuất giảm tới ngưỡng; vẫn vượt → không nạp `-3d`, lưới 2D vẫn nạp, lỗi rõ |
| SLM-13 | I | Thành phần `fleet` chết giữa phiên (container edge bị kill) | Phiên đánh dấu lỗi, không bản đồ dở; agent dựng lại container, phiên mới mở được; robot không phải khởi động lại |
| SLM-14 | U | Bộ xuất: đám mây `.pcd` + quỹ đạo keyframe → lưới 2D (mechops-packages) | Zip `ros-occupancy` (`map.yaml` + `map.pgm`): chỉ điểm trong dải chiều cao cấu hình thành ô chiếm, sàn thành ô trống, còn lại chưa biết; `resolution`, `origin` đúng cấu hình và dữ liệu; xuất hai lần cùng đầu vào → cùng digest |
| SLM-15 | U | Bộ xuất: mesh `glb` bằng Poisson (mechops-packages) | glTF binary bản 2 hợp lệ (accessor nằm trong buffer), số tam giác ≤ trần cấu hình sau khi giảm; toạ độ ở đúng frame bản đồ của lưới 2D (bao của mesh nằm trong bao đám mây + biên) |
| SLM-16 | U | Bộ xuất: mesh vẫn quá trần cỡ file sau khi giảm (mechops-packages) | Không có `-3d`, lưới 2D vẫn xuất; kết quả ghi lý do `mesh_too_large` kèm số đo |
| SLM-17 | U | Bộ xuất: ghép hai đám mây chồng nhau (hai robot, hoặc phiên mới với bản cũ) bằng FGR + ICP của Open3D (mechops-packages) | Khôi phục phép biến đổi biết trước, lệch ≤ 0,1 m và ≤ 2°; bản ghép ở frame của bản cũ (hoặc robot đầu) |
| SLM-18 | U | Bộ xuất: hai đám mây không chồng lấn đủ (mechops-packages) | Lỗi `no_overlap` kèm độ chồng đo được; không file nào được ghi |
| SLM-19 | U | Bộ xuất: quá ít điểm hoặc keyframe (robot đứng yên) (mechops-packages) | Lỗi `insufficient_data` kèm số đo và ngưỡng; không file nào được ghi |
| SLM-20 | U | Bộ nạp: nạp lưới và mesh qua Package API `maps-source@1` (mechops-packages) | `POST …/packages/slam-mapping/maps/{mapId}/versions` và `…/{mapId}-3d/versions` bằng cert gói (mTLS); query đúng `coord.yaml` 0.5.0 (`glb` không có `resolution`/`origin`); body đúng bytes file; `digest` = sha256 của body; 201 và 200 (trùng bản mới nhất) đều là thành công |
| SLM-21 | U | Bộ nạp: kernel từ chối hoặc lỗi (mechops-packages) | 403 (`interface_not_enabled`…), 400, 409, 413 → lỗi rõ mã, không thử lại; 429, 5xx, đứt kết nối → thử lại có giới hạn rồi lỗi; log không chứa cert, khoá, bytes hay `uri` |
| SLM-22 | U | Manifest `slam-mapping` và kiểm giấy phép (mechops-packages) | Kind `robot+fleet`, interface `maps-source@1`, image bên thứ ba ghim `@sha256:<digest>`, image tự build để `@sha256:CI` (CI điền lúc phát hành, còn để thì chặn phát hành), mỗi thành phần khai giấy phép; allowlist zenoh của robot chỉ có topic cảm biến; giấy phép `graph_slam` chưa có → kiểm giấy phép `fail` nêu tên thành phần (chặn phát hành, không chặn build dev) Từ ADR-0034: `config.edgeEndpoint` bắt buộc, `frame` dài 1..64 (khớp coord.yaml), khối lồng `default: {}` và `additionalProperties: false`, mọi khoá cấu hình là khoá mapper biết (hoặc của thành phần khác), `env` dùng đúng chỗ giữ `${config.edgeEndpoint}`, `${tenant}`, `${backend.url}`, `${config}`; hai bridge tin `tenant-ca.pem`, robot tắt kiểm tên. |
| SLM-23 | I | Contract test với image `graph_slam` đã ghim, trên bag ghi sẵn dưới namespace robot (mechops-packages) | `/<ns>/mss/save` trả thành công; `map.pcd` hợp lệ, không rỗng, và `kf_opt.tum` có keyframe; bộ xuất chạy trên đó ra lưới 2D + `glb` hợp lệ. Cỡ, thời gian, RAM ghi vào evidence |
| SLM-24 | U | Đóng phiên quét: lưu bản đồ mọi robot của phiên, xuất, nạp (thêm 2026-12-17, mechops-packages) | Phiên đi `open → closing → done`; mỗi robot gọi `/<ns>/mss/save` một lần, bộ xuất nhận đúng các thư mục `save-*` của phiên. Xuất hoặc nạp lỗi → phiên `failed` kèm mã của bộ xuất/bộ nạp, không có version nào được giữ trong kho |
| SLM-25 | U | Thành phần `slam` khởi động lại khi còn phiên `open` hoặc `closing` (thêm 2026-12-17, mechops-packages) | Phiên cũ thành `failed` mã `component_restarted`, không xuất, không nạp; mở phiên mới trên cùng `mapId` được ngay |
| SLM-26 | U | Huỷ phiên, hoặc thành phần nhận SIGTERM khi đang quét (thêm 2026-12-17, mechops-packages) | Phiên `cancelled`, tiến trình `mss_node` của phiên dừng, bộ xuất và bộ nạp không được gọi |
| SLM-27 | U | Kho bản đồ của gói giữ đám mây ghép theo version (thêm 2026-12-17, mechops-packages) | Nạp thành công → `merged.pcd` lưu theo `mapId` và version robotics-backend trả về; lần xuất sau trên `mapId` đó nhận bản mới nhất làm `--previous`; version cũ trong kho không đổi; nạp lỗi → kho không đổi |
| SLM-28 | U | Khởi động bridge zenoh của gói theo vai `robot`/`edge` (thêm 2026-12-18, mechops-packages; bug: cấu hình trỏ cert sai chỗ, không nằm trong image nào) | Phía robot: namespace = deviceId từ `MECHOPS_DEVICE_ID` (cùng luật đổi tên với thành phần `slam`), nối tới endpoint edge đã khai, chế độ client; hai phía dùng đúng cert/khoá/CA agent gắn (`MECHOPS_PACKAGE_*`). Thiếu deviceId, deviceId không thành namespace, thiếu endpoint hoặc cert → thoát mã khác 0 kèm lý do, không chạy bridge Từ ADR-0034: hai vai tin CA tenant (`MECHOPS_PACKAGE_TENANT_CA`), không bao giờ lùi về CA instance (thiếu → mã 2); robot tắt kiểm tên edge. Từ SLM-33: DDS chỉ dùng giao diện loopback, trừ khi đặt `ROS_AUTOMATIC_DISCOVERY_RANGE=SUBNET`; zenoh không dò multicast. |
| SLM-29 | I | Robot gửi cảm biến qua cặp bridge zenoh mTLS tới máy edge (thêm 2026-12-18, mechops-packages) | Topic cảm biến trong allowlist xuất hiện ở edge dưới `/<deviceId>/…`; topic ngoài allowlist không qua; robot không nhận topic nào từ edge; cert không do CA gói ký → không nối được |
| SLM-30 | I | Đường dữ liệu bản đồ không qua giao diện: bag ghi sẵn phát trên robot → cặp bridge zenoh mTLS → phiên quét → `mapper` → robotics-backend thật (thêm 2026-12-18, repo chính, E2E) | Phiên `done`; robotics-backend có `{mapId}` (lưới 2D, `ros-occupancy`) và `{mapId}-3d` (`glb`) version 1, tải về được và đúng định dạng; lưới không rỗng. Không có agent, platform, giao diện (phần đó là SLM-01) |
| SLM-31 | I | `slam` và `mapper` dùng chung volume `data` (thêm 2026-12-18, mechops-packages; bug: `slam` chạy root tạo `/data` trước, `mapper` uid 10001 không ghi được, phiên `store_failed` — lộ ra ở SLM-30) | Volume mới, `slam` ghi `saves/` trước; `mapper` vẫn tạo và ghi được `store/`, `work/`, đọc được `saves/` |
| SLM-32 | U | Thành phần `mapper` nhận cấu hình gói theo tenant qua env (thêm 2026-12-18, ADR-0034, mechops-packages) | `SLAM_MAPPING_CONFIG_JSON` (JSON của `${config}`) đè mặc định của bộ xuất, bỏ qua khoá của thành phần khác (`edgeEndpoint`); JSON hỏng hoặc khoá lạ → thoát mã 2 `bad_config`; `SLAM_MAPPING_TENANT`, `SLAM_MAPPING_BASE_URL` từ env |
| SLM-33 | I | Máy khác trong cùng LAN, cùng `ROS_DOMAIN_ID` (thêm 2026-12-20, bug, mechops-packages: bridge và `slam` nghe ROS của cả mạng con, dữ liệu đi vòng qua mTLS) | Topic cảm biến của robot bên cạnh không bị bridge của robot này chở đi dưới tên nó; topic robot ở máy edge không lộ ra LAN, và máy khác trong LAN không bơm được cảm biến vào `slam`. Đúng cả khi node ROS ở máy lạ gọi thẳng địa chỉ IP, không chỉ khi dò tìm; chưa gồm gói DDS tự chế gửi tới cổng của bridge (S0008 ở mechops-packages). Node ROS trên cùng máy vẫn thông: Fast DDS hay CycloneDDS, lên muộn, hay máy có hơn 33 tiến trình ROS |
| SLM-34 | U | `slam`: vị trí lidar so với IMU lấy từ `/tf_static` của từng robot (ADR-0046) | Tính lidar trong khung IMU qua cây TF tĩnh, đi được cả cạnh ngược; overlay riêng mỗi robot = overlay chung + `frames.T_b_l` (Hamilton w, x, y, z); overlay chung có `frames.T_b_l` thì giữ nguyên, không đọc TF; thiếu đường nối hai frame thì không mở phiên (`start_failed`, nêu robot và hai frame); overlay chung hỏng, quaternion bằng 0 hay không ghi được overlay cũng thành `start_failed`, robot đã khởi động được dừng; quaternion được chuẩn hoá; probe `/tf_static` hỏng (quá giờ, thoát lỗi, không in JSON) ghi WARNING một dòng nêu robot và đuôi stderr |


## V. Nhiều robot tự khám phá, bản đồ đang dùng (M3) — *thêm 2026-12-22: ADR-0037; EXP-01, EXP-02, AMP-05 là E2E mô phỏng ở repo chính (3 robot TurtleBot3, Gazebo Harmonic); EXP-03, EXP-04, EXP-08, AMP-01, AMP-03 ở robotics-backend; EXP-05, EXP-06, AMP-04, AMP-08 ở mechops-agent; EXP-07 ở mechops-packages; EXP-09, EXP-10, AMP-02 ở platform*

| ID | Tầng | Kịch bản | Pass khi |
|---|---|---|---|
| EXP-01 | I | E2E: admin bấm "Bắt đầu quét" trên dashboard với 3 robot mô phỏng ở một thế giới chưa có bản đồ; các robot tự khám phá tới khi hết biên, admin bấm "Kết thúc quét" | Phiên `done`; robotics-backend có `{mapId}` version 1 (`ros-occupancy`), platform có bản sao; lưới phủ ≥ 85% vùng trống đi tới được của thế giới; tường của bản đồ gộp lệch ≤ 0,15 m so với bản đồ thật (trung vị khoảng cách từ ô chiếm của bản quét tới ô chiếm gần nhất của bản thật) |
| EXP-02 | I | E2E: trong lúc quét | Dashboard nhận ảnh xem trước của bản đồ đang lớn: bản đồ đổi (một robot đi xa ≥ 0,3 m khỏi chỗ nó đứng lúc có ảnh trước) → ảnh mới ≤ 10 s; mọi robot cùng đứng thì không bắt có ảnh; mỗi robot báo vị trí theo frame phiên ≤ 20 s sau khi mở phiên, từ đó vị trí 3 robot cập nhật ≤ 2 s, cùng frame với ảnh xem trước, lệch ≤ 0,3 m so với vị trí thật; ảnh xem trước không tạo phiên bản bản đồ |
| EXP-16 | I | E2E: phiên quét thứ hai sau EXP-01 — robot xuất phát từ chỗ dừng của phiên đầu (dashboard điền sẵn vị trí), tự khám phá tới khi hết biên (thêm 2026-12-30 sau E2E lượt 49, S0112) | Phiên `done`; lưới phủ ≥ 85% vùng trống đi tới được, tường lệch trung vị ≤ 0,15 m như EXP-01; từ 20 s sau khi mở phiên tới khi kết thúc, mỗi robot có ≥ 10 pose so được với vị trí thật, mọi pose theo frame phiên và lệch vị trí thật ≤ 0,3 m |
| EXP-03 | I | robotics-backend: API phiên quét (tạo với `mapId` và robot kèm vị trí xuất phát, dừng, huỷ, đọc) | Trạng thái `open → stopping → done | failed | cancelled`; mỗi tenant tối đa một phiên mở (409); robot không có năng lực `explore` hoặc không thuộc tenant → 422; mỗi lần đổi trạng thái một event `scan.state` có `seq`; tenant khác không thấy phiên |
| EXP-04 | I | robotics-backend: gửi `coord/scan` xuống từng robot khi phiên mở và khi dừng | Mỗi robot một tin `start` (kèm `sessionId`, `frame`, vị trí xuất phát) rồi `stop`; chưa có `ack` thì gửi lại có hạn; robot ack `rejected` → phiên `failed` với lý do; robot nối lại giữa phiên → nhận lại `start`; topic kênh C (lệnh, filter và nhận dạng `coord/ack`, `coord/progress`) dựng và tách ở một module topic (`rbe-fleet`), giữ nguyên từng byte, không crate nào khác tự ghép hay tách topic kênh C |
| EXP-05 | U | agent: chuyển `coord/scan` và `coord/map` cho probe khai năng lực `explore` / `maps`, ack về `coord/ack` | Đúng probe giữ device đó nhận tin; không có probe khai năng lực → ack `rejected` `no_probe`; tin retained bị bỏ, không ack; tin trùng `id` (64 `id` gần nhất mỗi device) được ack lại kết quả cũ, không chuyển lần hai; device không khai năng lực thì agent không subscribe. Tin không dựng được thành dòng cho probe (mã hoá lỗi) → ack `rejected` `invalid` ngay, có log, không gửi probe dòng thiếu trường. |
| EXP-06 | U | `probe/ros2`: vị trí robot và bật/tắt khám phá | `amr.pose` theo frame `world` của phiên, tên frame = `mapId`; tin `scan start` → `explore/resume` true, `stop` → false; đang khám phá thì gửi lại `explore/resume` true mỗi 5 s (explore_lite tự dừng khi tạm không thấy frontier), `stop` hay nạp bản đồ thì thôi; probe ack sau khi ROS nhận; mất ROS (TF im 3 s) → event `ROS_UNAVAILABLE`, không gửi vị trí cũ; có lại → event `ROS_AVAILABLE` (info). Tin `map` tới khi robot đang khám phá: đã có bản đồ đúng `digest` thì gửi `explore/resume` false trước khi đổi node định vị (không từ chối `busy`); gửi lỗi → `rejected` `ros_error`, không đụng SLAM/AMCL; bản đồ không tới trong hạn thì không tắt khám phá. Dòng `scan`/`map` lệch Probe API mà đọc được `deviceId` và `id` → probe trả ngay `coordResult` `rejected` `invalid` (có log), không đụng ROS, không để agent chờ tới `probe_timeout`. |
| EXP-07 | U | gói `explore-maps`: hỏi phiên mở, đẩy ảnh xem trước, nạp bản cuối | Ảnh PNG của `/map_merged` mỗi ≤ 5 s, chỉ khi đổi; mở phiên → `/map_merged` thay ngay bản của phiên trước bằng bản mồi (đĩa trống 0,5 m quanh vị trí xuất phát mỗi robot, còn lại chưa biết), bản mồi không thành ảnh xem trước; phiên `stopping` → nạp một phiên bản qua `maps-source@1` rồi báo xong; robotics-backend từ chối → thử lại có hạn, phiên `failed` với lý do; log không có nội dung ảnh, cert |
| EXP-08 | I | robotics-backend: nhận ảnh xem trước của phiên | Chỉ giữ ảnh mới nhất, không tạo phiên bản; ảnh quá 2 MiB hoặc không phải PNG → 413/422; phiên không mở → 409; mỗi ảnh một event `scan.preview` (không chứa ảnh, chỉ đường tải) |
| EXP-09 | U | platform: API phiên quét cho dashboard và chuyển event lên SSE | Chỉ admin mở/dừng (viewer 403); gọi robotics-backend đúng tenant; `scan.state`, `scan.preview` tới SSE của đúng tenant; robotics-backend chết → 502 có lý do, không treo; mỗi lần tải lại ảnh từ robotics-backend (hụt `seq`, nối lại broker, tenant mới khai `maps`, thử lại sau lỗi) đều gửi SSE `resync` cho đúng tenant để dashboard đọc lại phiên quét và bản đang dùng |
| EXP-10 | U | dashboard: nút quét và ảnh xem trước trên `/map` | Nút "Bắt đầu quét" chọn robot và tên bản đồ; đang quét thì ảnh xem trước vẽ dưới robot, đổi khi có `scan.preview`; "Kết thúc quét" chờ phiên `done` rồi mở bản đồ mới; lỗi hiện thành chữ; khung quét (Dừng/Huỷ) còn hiện khi lần đọc lại `GET /v1/scans/current` lỗi mà đã có dữ liệu trước đó (chỉ ẩn khi chưa đọc được lần nào hoặc 404 `not_supported`) |
| EXP-11 | U | `probe/ros2`: `scan start` khi robot đang định vị trên một bản đồ | Tắt AMCL, đưa slam_toolbox về trạng thái đầu (bản đồ trống) rồi mới bật khám phá; vị trí theo frame của phiên mới, chỉ tính từ `map → odom` SLAM phát sau khi khởi động lại (không dùng của AMCL); chuyển lifecycle lỗi → `rejected` `localization_failed` (publish `explore/resume` lỗi → `ros_error`), AMCL chạy lại, robot giữ bản đồ cũ; cả việc quá 25 s (dưới hạn 30 s agent chờ) → `rejected`, hoàn tác như trên, không bao giờ `accepted` muộn. Mỗi lần đổi chế độ thành công (mở phiên quét, bật bản đồ; gồm cả SLAM ↔ AMCL) thì gửi ngay `profiles {}` (agent không phát lại vị trí cuối mang frame cũ) và bỏ qua `map → odom` tới trong 300 ms sau đó (bản cũ còn trong hàng hay tới trễ qua DDS, S0037). `start` gửi lại của phiên đang quét mà SLAM phải khởi động lại (thấy SLAM inactive/unconfigured) thì tính lại gốc của phiên từ vị trí cuối đã báo trong frame của phiên (không có thì từ vị trí xuất phát) và `odom → base`, không giữ gốc cũ; SLAM vẫn chạy thì giữ gốc. Đổi chế độ thì quên vị trí cuối của chế độ cũ. |
| EXP-12 | I | `probe/ros2` với ROS 2 Jazzy thật (`ros2-client`, ADR-0038): adapter nói chuyện với node rclpy qua DDS | Đọc `/<ns>/tf` thành vị trí; `explore/resume` tới subscriber rclpy; gọi được `get_state`/`change_state` của node lifecycle rclpy; `/<ns>/map` và `/<ns>/initialpose` tới đúng kiểu; nhận `/mechops/active_map` + `/mechops/active_map_info` transient local phát trước khi probe lên; binary `ros2-probe` chạy với file cấu hình và socket của agent |
| EXP-13 | U | gói `explore-maps`: phân công frontier cho từng robot (ADR-0041) | Frontier = ô trống kề ô chưa biết, gộp cụm, bỏ cụm < 0,5 m; mỗi robot nhận tối đa một cụm, mỗi cụm tối đa một robot, gần trước, chỉ giao cụm robot đi tới được qua ô trống từ chỗ nó đứng, không giao cụm cách cụm của robot khác ≤ 1 m; độ dài cụm đo theo số ô chưa biết kề cụm (lỗ chưa biết nhỏ giữa vùng đã quét không thành cụm); giữ cụm cũ nếu còn cụm cách tâm cũ ≤ 0,75 m; `/<ns>/explore_map` che (ô chưa biết kề frontier → có vật cản) mọi cụm không giao cho robot đó, trừ ô chưa biết cũng kề cụm của chính nó; robot dư không thấy frontier nào; robot đứng yên (đi < 0,3 m) 10 s trên cùng một cụm, hoặc đứng cách tâm cụm ≤ 0,5 m liên tục 3 s mà cụm còn → cấm cụm đó với robot ấy, giao cụm khác; TF của robot im > 3 s → không giao cụm, không xét đứng yên, che mọi cụm; mở phiên → mỗi `/<ns>/explore_map` chỉ có đĩa trống quanh chính robot đó; `/map_merged` không đổi; publish `/<ns>/explore_map` lỗi khi publisher còn hiệu lực thì ghi WARNING (chỉ DEBUG khi `stop_merge` đã huỷ publisher) |
| EXP-14 | U | dashboard: khung nhìn của ảnh xem trước khi quét | Camera căn theo ảnh xem trước như khi xem bản đồ đã lưu (khoảng cách = cạnh lớn của ảnh, không có sàn 10 m; ảnh nhỏ hơn 3 m vẫn nhìn từ 3 m); ảnh đầu tiên tới sau khi mở trang thì camera căn lại; ảnh sau chỉ căn lại khi cạnh lớn thật của ảnh (trước sàn 3 m) lớn lên hay co lại > 25 %; ảnh biến mất giữa phiên thì giữ khung cũ (không giật mỗi 5 s, không phá góc nhìn người dùng đang xoay) |
| EXP-15 | U | dashboard: `/map` trong lúc quét | Đang quét thì không hiện dòng "Chưa có bản đồ… tải ở Cài đặt" (chỉ hiện khi không quét và tenant chưa có bản đồ nào) |
| AMP-01 | I | robotics-backend: bản đồ đang dùng của tenant | `PUT` chọn `mapId` + `version` có thật (không có → 404); `GET` trả bản đang dùng; mỗi lần đổi một event `map.activated`; tenant khác không đổi được |
| AMP-02 | U | platform + dashboard: Settings › Bản đồ có "Dùng bản đồ này" | Chỉ admin; bản đang dùng có dấu; `/map` mặc định mở bản đang dùng (không còn tự lấy bản mới nhất); `map.activated` qua SSE đổi dashboard đang mở; `map.activated` không đọc được bản đang dùng (thiếu/sai `active`) → SSE `resync` để dashboard đọc lại `GET /v1/active-map`, không giữ bản cũ |
| AMP-03 | I | robotics-backend: gửi `coord/map` xuống robot khi bản đồ đang dùng đổi và khi robot nối lại | Mỗi robot có năng lực `maps` nhận một tin với `mapId`, `version`, `digest`; chưa ack thì gửi lại có hạn; robot ack `rejected` → event báo lỗi theo robot; robot đang trong phiên quét (tới khi ack `stop`) không nhận, dừng xong thì nhận |
| AMP-04 | U | `probe/ros2`: nhận `map` → dừng SLAM, chạy AMCL trên `/mechops/active_map` | Chỉ chuyển khi `digest` của bản đồ trên ROS khớp tin; đặt vị trí ban đầu; xong → `coordResult accepted` (agent ack `accepted`) và `amr.pose` theo frame `mapId` mới, chỉ tính từ `map → odom` AMCL phát sau khi chuyển (không dùng `map → odom` cũ của SLAM); quá hạn chờ bản đồ → ack `rejected` `map_unavailable`, robot giữ chế độ cũ; lời gọi lifecycle quá hạn hoặc mất trả lời mà node đã tới trạng thái đích → coi là xong, không hoàn tác; cả việc quá 110 s (dưới hạn 120 s agent chờ) → `rejected`, robot giữ chế độ cũ, không bao giờ `accepted` muộn. Mỗi lần đổi chế độ thành công (mở phiên quét, bật bản đồ; gồm cả SLAM ↔ AMCL) thì gửi ngay `profiles {}` (agent không phát lại vị trí cuối mang frame cũ) và bỏ qua `map → odom` tới trong 300 ms sau đó (bản cũ còn trong hàng hay tới trễ qua DDS, S0037). Lời gọi dịch vụ lifecycle đã thấy server mà không trả lời trong hạn là quá hạn, không phải "robot không có node": không bỏ bước dừng SLAM (khi nạp bản đồ) hay dừng AMCL (khi mở phiên quét) vì nó; chỉ dịch vụ không thấy trong hạn mới được coi là không có node. Lưới trên `/mechops/active_map` chỉ được dùng khi nó đi cặp với đúng info khớp tin (lưới tới trước hay sau info đều được), không bao giờ là lưới đã đi với info trước đó (lưới của bản cũ). Tin không có `initialPose` thì đặt vị trí cuối đã báo, nhưng mất ROS (TF im) thì quên vị trí đó: tới khi có vị trí mới, AMCL tự khởi tạo. |
| AMP-05 | I | E2E: sau EXP-01, quét bản đồ thứ hai, rồi trong Settings bật lại bản đồ đầu | Dashboard đổi sang bản đầu; 3 robot định vị trên bản đầu, sau khi mỗi robot quay tại chỗ một vòng (AMCL chỉ khớp laser khi robot đi hay quay) vị trí lệch ≤ 0,3 m so với vị trí thật; robotics-backend và platform ghi bản đang dùng là bản đầu; khởi động lại platform vẫn giữ |
| AMP-06 | I | robotics-backend: gói `explore-session@1` đọc bản đồ đang dùng và tải file của nó | `GET …/packages/{p}/active-map` trả bản đang dùng (null khi chưa chọn); `…/active-map/file` trả nguyên zip, `digest` khớp; thiếu interface → 403 `interface_not_enabled`; tenant khác → 403; chưa có bản đang dùng → 404 `no_active_map` |
| AMP-07 | U | gói `explore-maps`: phát bản đồ đang dùng lên `/mechops/active_map` | Bản đang dùng đổi → tải file một lần, digest đúng → phát `OccupancyGrid` lên `/mechops/active_map` (frame = `frame` của bản đang dùng) và `{mapId, version, digest}` (JSON trong `std_msgs/String`) lên `/mechops/active_map_info`, cả hai reliable + transient local, như probe đọc (AMP-04); digest sai → không phát, thử lại vòng sau; không đổi → không tải lại |
| AMP-08 | U | `probe/ros2`: nạp bản đồ trên robot đứng yên, không trộn frame khi đổi node định vị (viết lại 2026-12-30: bỏ AMCL cập nhật không chuyển động, S0039 → S0040) | Có vị trí ban đầu: sau `initialpose` probe không gọi thêm gì (không `request_nomotion_update`): robot đứng yên giữ vị trí ban đầu tới khi nó chạy, việc nạp xong ngay sau `initialpose`; từ khi có lưới và bắt đầu đổi node định vị tới khi có `coordResult`, không báo `amr.pose` (không trộn frame của chế độ cũ với `map → odom` của AMCL); còn chờ bản đồ thì robot chưa đổi gì, vẫn báo vị trí theo chế độ cũ. Lý do bỏ: E2E lượt 40, AMCL được mồi lệch 0,125 m sau 10 lần cập nhật không chuyển động nhảy sang mode sai, lệch 0,748 m rồi 1,08 m. Chứng minh trên hệ thật: E2E AMP-05 (S0032, S0033, S0039, S0107, S0108) |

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
| INS-04 | I | Sao lưu/khôi phục giữ CA gói gốc (thêm 2026-12-19, bug, ADR-0034, mechops-platform) | Sau khôi phục, CA gói gốc đúng như cũ nên cert gói do CA tenant trong DB ký vẫn hợp lệ; bản sao lưu cũ chưa có CA gói gốc vẫn khôi phục được |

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
