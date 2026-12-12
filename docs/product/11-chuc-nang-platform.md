# 11 — Chức năng mechops-platform (server + dashboard): định nghĩa

> Ngày: 2026-12-05 · Chủ: founder · Trạng thái: **bản định nghĩa**. Test ID trong mục 6 là
> **dự kiến**: chỉ thành "định nghĩa xong" khi đã thêm vào `05-test-catalog.md` (lúc `/feature`).
> Quyết định đi kèm: ADR-0022 (3D), ADR-0023 (cài gói qua hệ thống ngoài). Hợp đồng với
> robotics-backend giữ nguyên ADR-0020.

## 0. Quyết định của founder ngày 2026-12-05

| Câu hỏi | Chốt |
|---|---|
| Map 3D, model robot, digital twin | **3D ngay Phase 0**, phạm vi "twin hình ảnh" (ADR-0022). Twin mô phỏng vẫn Phase 4 |
| Cài gói cho agent "gọi sang bên khác" | Platform **điều phối**, hệ thống ngoài **thực thi** qua webhook ký HMAC (ADR-0023). OTA Docker tự xây (ADR-0015) vẫn là provider mặc định |
| Thêm robot | **Enroll token là đủ**: robot tự vào danh sách, không có bước duyệt |

## 1. Khái niệm

| Khái niệm | Nghĩa trong platform |
|---|---|
| **Agent** | Tiến trình `mechops-agent` trên một máy (robot hoặc gateway). Có danh tính mTLS do CA của instance cấp. Một agent báo một hoặc nhiều device qua `inventory`. |
| **Robot** (= device) | Đơn vị người dùng thấy và quản lý. Một robot thuộc đúng một agent. Robot thường: 1 agent ↔ 1 robot. Gateway (Mode B, VDA 5050): 1 agent ↔ nhiều robot. |
| **Model robot** | Loại robot (ví dụ "AMR-500 rev B"): URDF + mesh, footprint, **schema cấu hình**. Nhiều robot dùng chung một model. |
| **Nhóm** | Tập robot do admin đặt (theo khu, khách, phiên bản…). Dùng để lọc, và làm đích cho deployment/wave. |
| **Bản đồ** | Bản đồ ROS (occupancy grid + `map.yaml`) của một khu, có thể kèm layout `.glb`. Platform chỉ giữ bản sao **hiển thị**; bản đồ dẫn đường thuộc robotics-backend (ADR-0020). |
| **Provider** | Nơi thực thi việc cài gói: `builtin` (OTA Docker của agent) hoặc hệ thống ngoài khai bằng webhook. |
| **Vai trò** | `admin` (mọi thao tác) · `viewer` (chỉ xem). Mọi thao tác ghi chỉ admin, và vào `audit_log`. |

## 2. Bản đồ màn hình

```
Đăng nhập
└── Khung chính (thanh trái)
    ├── Tổng quan          số robot online/offline/cảnh báo · bản đồ 3D thu nhỏ · deployment đang chạy · cảnh báo mở
    ├── Bản đồ 3D          toàn khu, mọi robot realtime          (mục 3.2)
    ├── Robot              danh sách + lọc                       (mục 3.1, 3.3)
    │   └── Chi tiết robot  tab: Tổng quan · Telemetry · ROS · Vị trí 3D · Sự kiện ·
    │                          Cấu hình · Phần mềm · Task · Log/Terminal (M4–M5)
    ├── Task               (chỉ hiện khi robotics-backend khai năng lực)  (mục 3.5)
    ├── Triển khai         deployment, wave, tiến độ             (mục 3.6)
    ├── Cảnh báo           (M4)
    └── Cài đặt
        ├── Enroll token   tạo / thu hồi
        ├── Model robot    URDF + mesh, footprint, schema cấu hình
        ├── Bản đồ         tải lên / đồng bộ từ robotics-backend
        ├── Provider       hệ thống cài gói ngoài
        ├── Người dùng     (admin)
        └── Audit log
```

## 3. Chức năng

### 3.1 Giám sát

**Tổng quan fleet**: số robot theo trạng thái (online · offline · có cảnh báo · đang cập nhật),
danh sách robot có vấn đề xếp đầu (offline lâu nhất, pin thấp nhất, node ROS chết), bản đồ 3D
thu nhỏ, deployment đang chạy.

**Danh sách robot**: cột tên, model, nhóm, trạng thái, lần thấy cuối, pin, `nodesUp/nodesTotal`,
phiên bản app, phiên bản agent. Lọc theo nhóm/model/trạng thái/phiên bản; tìm theo tên/ID. Trạng
thái đổi realtime qua SSE, không cần tải lại (đã có: DSH-02).

**Chi tiết robot**:

| Tab | Nội dung | Nguồn dữ liệu |
|---|---|---|
| Tổng quan | trạng thái, lần thấy cuối, agent/app version, model, nhóm, cảnh báo đang mở | `inventory`, `status`, `state` |
| Telemetry | biểu đồ CPU, RAM, disk, mạng, pin; khoảng 1 giờ / 24 giờ / 7 ngày / tuỳ chọn | `telemetry` (đã có: DSH-03) |
| ROS | node đang chạy/kỳ vọng, sự kiện `ROS_NODE_DOWN` | profile `ros`, `events` (M2, PRB-02) |
| Vị trí 3D | robot trên bản đồ, vệt đường 10 phút gần nhất, vận tốc | profile `amr.pose`, `velocity` (mục 3.2) |
| Sự kiện | dòng thời gian: online/offline, enroll, cấu hình đổi, deployment, cảnh báo | `events`, `audit_log` |
| Cấu hình | desired / reported / lệch (mục 3.4) | kênh `config` mới |
| Phần mềm | phiên bản hiện tại, lịch sử deployment, rollback | `ota/state`, deployments (M3) |
| Task | task đang/đã làm (khi có robotics-backend) | Coord API + sự kiện kênh B |
| Log/Terminal | tail log, phiên terminal có audit | M4–M5 (đã trong master plan) |

Ngưỡng "có vấn đề" mặc định (đổi được ở Cài đặt khi có module cảnh báo M4): offline > 60 s,
pin < 20 %, `nodesUp < nodesTotal`, disk > 90 %.

### 3.2 Twin hình ảnh 3D (ADR-0022)

- **Bản đồ 3D**: sàn là ảnh occupancy grid, ô chiếm đùn thành tường; tuỳ chọn layout `.glb`.
  Xoay/zoom/pan; nút "nhìn từ trên" (2D) cho PC yếu hoặc không có WebGL.
- **Robot**: vẽ bằng URDF của model (tư thế tĩnh); chưa có model → hộp theo footprint. Màu viền
  theo trạng thái (online · offline xám mờ ở vị trí cuối · cảnh báo đỏ). Nhãn tên, pin.
- **Realtime**: pose qua SSE sự kiện `pose` (2 s/mẫu), nội suy cho mượt. Robot offline đứng yên
  ở pose cuối, ghi "thấy lúc hh:mm".
- **Tương tác**: bấm robot → khung tóm tắt + link chi tiết; lọc theo nhóm; bám theo một robot.
- **Lớp từ robotics-backend** (khi khai `maps`/`traffic`): đoạn đường đang được cấp lease, task
  đang chạy. Platform chỉ vẽ, không diễn giải.
- **Sai frame** (pose `frame` ≠ frame bản đồ) → không vẽ robot đó, hiện cảnh báo.

Ngoài phạm vi Phase 0: tay máy cử động (joint state), lidar/point cloud, camera, mô phỏng.

### 3.3 Quản lý robot

**Thêm — tự nhận diện qua enroll token** (đã có phần lõi: PRV, DSH-02):

1. Admin tạo enroll token (hạn dùng, số lần dùng, nhóm và model mặc định gắn cho robot enroll
   bằng token này).
2. Trên robot: `mechops-agent enroll --server … --token …`.
3. Agent enroll → nhận cert → gửi `inventory` → **mỗi device tự hiện trong danh sách**, gắn
   nhóm/model mặc định của token. Không có bước duyệt (founder chốt 2026-12-05); an toàn dựa
   vào token ngắn hạn và thu hồi được.

**Sửa**: tên hiển thị, model, nhóm, ghi chú, vị trí khu. Không sửa được `deviceId`/`agentId` (là
danh tính, nằm trong topic).

**Xoá** — hai trường hợp, vì device tự hiện lại nếu agent còn báo nó:

| Trường hợp | Xoá nghĩa là |
|---|---|
| Agent chỉ có robot này | **gỡ agent**: thu hồi cert (server từ chối renew, EMQX từ chối kết nối), robot vào trạng thái "đã gỡ", dữ liệu lịch sử giữ theo retention. Muốn dùng lại phải enroll mới. |
| Gateway nhiều robot | **bỏ qua device**: ingest bỏ dữ liệu của `deviceId` đó, `inventory` sau này không làm nó hiện lại; agent vẫn sống cho các robot khác. |

Xoá cần gõ lại tên robot để xác nhận; vào audit.

### 3.4 Cấu hình robot — twin trạng thái

- Model robot khai **JSON Schema cấu hình** (ví dụ tốc độ tối đa, vùng cấm, tần số báo, tham số
  ứng dụng). Dashboard dựng form từ schema — cùng cách task-types của ADR-0020.
- Mỗi robot có ba lớp: **desired** (admin đặt), **reported** (agent báo đã áp), **lệch** (dashboard
  tô vàng khoá khác nhau, đỏ nếu agent báo lỗi áp).
- Đặt cấu hình cho cả nhóm được; robot riêng có thể ghi đè.
- Đường đi: platform kiểm schema → publish `devices/{deviceId}/config` (retained, QoS 1, có
  `version`) → agent chuyển cho probe/ứng dụng → agent publish `config/reported {version,
  ok|error}`. Robot offline nhận bản mới nhất khi online lại (retained), không nhận bản cũ.
- **Cần thêm vào `specs/`** (bản minor, chỉ thêm, đội agent làm chủ): hai channel trên và schema
  của chúng; ACL agent chỉ chạm `{deviceId}` của mình. Agent áp cấu hình vào đâu (file mount cho
  container app, ROS param qua probe) là quyết định của đội agent — câu hỏi mở Q2.

### 3.5 Gọi service robotics-backend (ADR-0020, không đổi)

- Dashboard **không bao giờ** gọi thẳng robotics-backend. Đường đi: dashboard → platform (REST)
  → Coord API (mTLS giữa hai service). Trạng thái về: kênh B (MQTT) → platform → SSE.
- Platform dùng: `GET /v1/task-types` (form task dựng từ JSON Schema), tạo/huỷ task (`If-Match`
  + `Idempotency-Key`), xem kế hoạch, bản đồ (mục 3.2), `capabilities`.
- Robotics-backend chưa đăng ký hoặc thiếu năng lực → menu Task và lớp traffic **ẩn**, không lỗi.
- **Dừng khẩn** từ dashboard đi platform → agent, **không qua robotics-backend**. Nút dừng khẩn
  qua mạng không phải E-stop an toàn (ADR-0020 luật 6) — UI ghi rõ.
- Phụ thuộc: robotics-backend chưa có mã (RBE-0001 chưa viết). Phần này làm khi `coord-v0.1.0`
  có tag; trước đó platform chỉ làm khung ẩn/hiện theo năng lực.

### 3.6 Cài gói (ADR-0015 + ADR-0023)

> 2026-12-08: gói tính năng và Kho gói (bật tính năng như SLAM, license theo robot) định nghĩa ở
> `13-goi-tinh-nang.md` (ADR-0025, ADR-0026). Deployment ở mục này là cơ chế cài bên dưới.

- **Deployment** = gói + nhóm/robot đích + wave + provider.
  - `builtin`: image Docker theo digest, agent tự rollback (M3, OTA-01..12).
  - provider ngoài: platform gửi job ký HMAC từng robot theo wave, nhận callback tiến độ, timeout
    → fail, wave dừng khi fail. Không có rollback tự động — UI ghi "do <provider> thực hiện".
- Tiến độ realtime: mỗi robot một dòng (chờ · đang chạy · xong · lỗi + lý do), wave hiện tại,
  nút dừng rollout, nút rollback (chỉ `builtin`).
- Cài đặt → Provider: tên, URL HTTPS, secret (hiện một lần), timeout, schema tham số. Chặn URL
  trỏ vào mạng nội bộ của instance.

### 3.7 Đã có trong master plan, giữ nguyên

Cảnh báo + thông báo email/Telegram/Zalo (M4) · remote log (M4) · terminal có audit (M5) ·
white-label logo/màu (M5) · installer (M5, INS-01/02).

## 4. Hợp đồng và dữ liệu phải thêm

| Chỗ | Thêm | Loại | Repo làm chủ |
|---|---|---|---|
| `specs/asyncapi.yaml` + schema | `devices/{id}/config`, `config/reported` | minor, chỉ thêm | agent |
| `api/openapi.yaml` | robot (sửa/xoá), model robot, bản đồ, cấu hình, provider, SSE `pose` | minor | platform |
| `api/provider.yaml` | webhook job + callback (ADR-0023) | mới, tag `api-v` | platform |
| DB server | `robot_models`, `maps`, `device_meta` (tên, nhóm, model), `device_config`, `providers`, `provider_jobs` | migration | platform |
| Deploy | volume `assets` (URDF/mesh/bản đồ) | compose | platform |
| `api/coord.yaml` | đã định ở ADR-0020 | — | robotics-backend |

## 5. Ngoài phạm vi (có chủ đích)

- Robot chờ duyệt khi enroll; khai trước theo serial (founder chọn token là đủ).
- Mô phỏng vật lý, joint state, lidar, camera trong 3D.
- Agent chạy lệnh cài tuỳ ý (ADR-0023 option 2).
- Adapter riêng cho từng sản phẩm bên thứ ba (Mender/AWX API) — chỉ webhook chung + tài liệu mẫu.
- Robotics-backend nói chuyện với người dùng.

## 6. Test ID

> 2026-12-05: RBT, MAP, CFG, PKG **đã vào catalog** (nhóm K–N, 70 ID). TSK-01 hoãn: thêm cùng
> nhóm kịch bản ADR-0020 khi robotics-backend có `coord-v0.1.0`.
>
> 2026-12-08: TSK-01 **không thêm**. Kịch bản của nó là kịch bản 7 của ADR-0020, đã vào catalog
> là **COE-07** (nhóm Q · Điều phối E2E, 121 ID).

| ID | Tầng | Định nghĩa "xong" |
|---|---|---|
| RBT-01 | [I] | Robot enroll bằng token có nhóm/model mặc định → tự hiện trong danh sách với đúng nhóm/model |
| RBT-02 | [I] | Admin sửa tên/nhóm/model → lưu + audit; viewer sửa → 403; sửa `deviceId` → 400 |
| RBT-03 | [I] | Gỡ robot (agent một device) → cert bị thu hồi: kết nối MQTT và renew đều bị từ chối; lịch sử còn |
| RBT-04 | [I] | Bỏ qua một device của gateway → `inventory` sau đó không làm nó hiện lại; device khác vẫn chạy |
| RBT-05 | [I] | Gỡ đồng thời hai device cuối của một agent → agent vẫn bị thu hồi (thêm 2026-12-05 từ audit) |
| RBT-06 | [I] | Robot đã gỡ được enroll lại và khai lại device cũ → device hiện lại, giữ tên/nhóm/lịch sử (thêm 2026-12-12 từ bug) |
| MAP-01 | [I] | Tải bản đồ ROS (pgm/png + yaml): sai định dạng/thiếu `resolution` → 400; đúng → toạ độ ô ↔ mét đúng theo `origin` |
| MAP-02 | [I] | Telemetry có pose → sự kiện SSE `pose` tới đúng tenant ≤ 3 s; tenant khác không nhận |
| MAP-03 | [I] | Tải model robot zip: zip slip, đuôi ngoài danh sách, quá 50 MB, `package://` ra ngoài zip → 400; zip hợp lệ → mesh phục vụ cùng origin |
| MAP-04 | [I] | Pose khác frame bản đồ → dashboard không vẽ robot, hiện cảnh báo |
| MAP-05 | [H] | 200 robot trên bản đồ 4000×4000 ô ≥ 30 fps trên laptop đồ hoạ tích hợp |
| CFG-01 | [I] | Đặt desired hợp lệ → agent nhận, reported cùng `version` → dashboard "đã áp" |
| CFG-02 | [I] | Robot offline lúc đặt 2 bản liên tiếp → online lại chỉ nhận bản mới nhất |
| CFG-03 | [I] | Desired sai schema của model → 400, không publish |
| CFG-04 | [I] | Agent báo áp lỗi → desired giữ nguyên, dashboard hiện lệch + lỗi |
| PKG-01 | [I] | Deployment qua provider: job ký đúng HMAC; callback sai chữ ký/quá hạn timestamp → 401 + audit, trạng thái không đổi |
| PKG-02 | [I] | Provider không trả kết quả trước timeout → robot `failed: timeout`, wave dừng |
| PKG-03 | [I] | Secret provider không xuất hiện trong response API, log, hay audit |
| PKG-04 | [I] | URL provider trỏ loopback/link-local/mạng compose → 400 |
| COE-07 (thay TSK-01) | [I] E2E | Robotics-backend chưa khai năng lực → menu Task ẩn; khai rồi → form dựng từ task-types, tạo task chạy hết vòng đời, không commit ở platform (ADR-0020 kịch bản 7; ở catalog nhóm Q) |

Catalog từ 53 lên 70 ID (TSK-01 chưa thêm). Khi thêm: cập nhật `track.py` và `commit_msg.py` ở cả 5 repo (như
lần thêm nhóm DSH), `08-master-plan.md`, `09-tach-repo.md`. 2026-12-08: TSK-01 không thêm; COE-07 thay nó
(nhóm P, Q đưa catalog lên 121 ID).

## 7. Thứ tự làm và ảnh hưởng milestone

| Đợt | Nội dung | ID | Ghi chú |
|---|---|---|---|
| M2 (đang mở) | xong PRB-02, DSH | — | như cũ |
| **M2b — Quản lý robot + 3D** (mới, ~4 tuần) | RBT, model robot, bản đồ, 3D, SSE `pose` | RBT-01..05, MAP-01..05 | ADR-0022; chen trước M3 |
| M3 — OTA v1 (+2 tuần) | OTA builtin như cũ; thêm cấu hình robot và provider ngoài | OTA-xx, CFG-01..04, PKG-01..04 | CFG cần spec minor từ đội agent |
| Khi `coord-v0.1.0` có tag | Task qua Coord API, lớp traffic trên 3D | COE-01..10 (COE-07 thay TSK-01) | phụ thuộc đội robotics-backend |

Phase 0 dài thêm ước **6 tuần** so với master plan (4 tuần M2b + 2 tuần trong M3).

## 8. Câu hỏi mở

- **Q1** — Bản đồ: design partner dùng Nav2 `map_server` (pgm + yaml) hay định dạng khác? Nếu
  khác, MAP-01 đổi định dạng đầu vào.
- **Q2** — Agent áp cấu hình vào đâu: file JSON mount vào container app, hay ROS parameter qua
  probe? Đội agent quyết trong plan CFG.
- **Q3** — Hệ thống ngoài đầu tiên của design partner là gì (GitLab CI, AWX, Mender…)? Dùng để
  viết tài liệu mẫu và test PKG với dữ liệu thật.
