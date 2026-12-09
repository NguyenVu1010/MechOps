# 13 — Gói tính năng và Kho gói: định nghĩa

> Quyết định đi kèm: ADR-0025 (gói tính năng, gói `fleet` chạy dưới agent trên máy edge), ADR-0026
> (license ký số offline, dùng thử, ân hạn). Dựa trên ADR-0015 (OTA builtin), ADR-0023 (provider
> ngoài), `11-chuc-nang-platform.md` mục 3.4 (twin cấu hình) và 3.6 (deployment).

## 0. Quyết định của founder ngày 2026-12-08

| Chủ đề | Quyết định |
|---|---|
| Mô hình | Người dùng bật tính năng từ platform; platform tải bản build, chạy trên 1 hoặc nhiều robot theo cấu hình đặt trên giao diện |
| Gói lúc đầu | Chỉ gói **mặc định**; gói thêm tải về khi cần |
| Thu phí | Gói thêm **trả phí theo robot**, **có dùng thử** |
| ROS | **Jazzy** |
| Giấy phép mã nguồn | Kiểm tự động trước khi phát hành gói |
| Gói phía server | Chạy dưới **agent trên máy edge**, cài bằng OTA builtin (ADR-0025 phương án 2) |

## 1. Khái niệm

| Từ | Nghĩa |
|---|---|
| **Gói** | Đơn vị người dùng bật/tắt được, mô tả bằng `mechops-package.yaml` (ADR-0025) |
| **Thành phần** | Một container của gói, chạy trên robot (`robot`) hoặc máy edge (`fleet`) |
| **Máy edge** | Máy chạy agent `kind: edge`, nhận thành phần `fleet`. Bản cài mặc định: chính máy platform |
| **Chế độ** | Nhóm gói loại trừ nhau trên một robot, ví dụ `mapping` ↔ `navigation` |
| **Gói mặc định** | `tier: default`, đi kèm bản cài, miễn phí |
| **Gói thêm** | `tier: addon`, tải từ registry MechOps, cần license (thử 30 ngày, sau đó trả theo robot) |

## 2. Danh mục gói (đề xuất, founder chỉnh)

### Gói mặc định

| Gói | Kiểu | Năng lực | Ghi chú |
|---|---|---|---|
| `robotics-backend` | fleet | `traffic`, `allocation`, `maps` | Điều phối (ADR-0020), gói fleet đầu tiên |
| `ros-bridge` | robot+fleet | `ros-bridge` | Zenoh (`rmw_zenoh`), cầu ROS robot ↔ edge |
| `slam-2d` | robot | `mapping` | SLAM 2D lidar; bản đồ tự vào `map import` của robotics-backend |
| `localization` | robot | `localization` | Định vị trên bản đồ có sẵn, tự định vị lại |
| `navigation` | robot | `navigation` | Nav2 cấu hình sẵn, nhận lease từ robotics-backend |
| `event-recorder` | robot | `recording` | Ghi rosbag quanh sự kiện (dừng khẩn, lỗi), tải lên khi có mạng |
| `diagnostics` | robot | `diagnostics` | Sức khoẻ pin, động cơ, cảm biến → telemetry |

### Gói thêm (trả phí theo robot, có thử)

| Gói | Kiểu | Năng lực |
|---|---|---|
| `slam-3d` | robot (+ edge có GPU) | `mapping-3d` |
| `map-merge` | robot+fleet | `multi-robot-mapping` — ghép bản đồ nhiều robot |
| `docking` | robot | `docking` — tự về sạc |
| `charge-scheduler` | fleet | `charging` — lịch sạc cả đội |
| `patrol` | robot | `patrol` — tuần tra theo điểm |
| `follow-me` | robot | `follow` |
| `zones` | robot+fleet | `speed-zones`, `geofence` |
| `doors-elevators` | fleet | `facility` — cửa tự động, thang máy |
| `vision-detect` | robot | `detection` — người, vật cản đặc biệt |
| `markers` | robot | `markers` — QR, AprilTag |
| `shelf-inventory` | robot+fleet | `inventory` — kiểm kê kệ |
| `remote-video` | robot | `video` — xem camera từ xa |
| `wms-connector` | fleet | `wms` — WMS/ERP/MES qua REST/webhook |
| `opcua` | fleet | `opcua` |
| `vda5050` | fleet | `vda5050` — robot hãng khác vào cùng đội |

Robotics-backend (traffic, allocation) dùng năng lực của gói khác qua `provides`: ví dụ `charge-scheduler` tạo task loại `charge`, `doors-elevators` giữ đoạn cửa như tài
nguyên đặt chỗ.

## 3. Luồng người dùng

1. **Kho gói**: danh sách gói, lọc theo đã cài / mặc định / thêm. Mỗi gói: mô tả, năng lực, yêu cầu
   phần cứng, mức hỗ trợ ROS (Jazzy đầy đủ · Humble cố gắng), giá theo robot, nút **Dùng thử** /
   **Mua** (gói thêm) hoặc **Bật** (gói mặc định).
2. **Bật gói**: chọn đích (robot, nhóm, cả đội; máy edge cho thành phần fleet). Robot không đủ
   `requires` hiện mờ kèm lý do. Dùng thử giới hạn 3 robot.
3. **Cấu hình**: form dựng từ JSON Schema của gói. Đổi cấu hình sau này đi qua twin cấu hình, không
   cần deployment mới.
4. **Triển khai**: deployment theo wave như OTA builtin; mỗi robot một dòng tiến độ; dừng khi fail;
   rollback.
5. **Gói đã cài** (trang robot và trang gói): phiên bản, trạng thái sức khoẻ, cấu hình, nút nâng cấp,
   tắt, gỡ.
6. **Chế độ**: trên trang robot, nút đổi **Lập bản đồ ↔ Vận hành** (một deployment nhỏ, rollback
   nếu gói mới không khoẻ). Không cho đổi khi robot đang giữ task.
7. **License** (Cài đặt → License): tải file license, xem gói / số robot / hạn / còn bao nhiêu ngày
   thử; cảnh báo khi sắp hết hạn và trong ân hạn.

## 4. Xung đột và phụ thuộc

- Hai gói cùng ghi một topic trên cùng robot (theo `ros` trong manifest) mà không cùng nhóm chế độ →
  không cho bật, chỉ rõ topic và gói.
- `requires` gói khác (ví dụ `map-merge` cần `ros-bridge`) → đề nghị bật kèm; không cho gỡ gói đang
  được gói khác cần.
- Gói thiếu tài nguyên (RAM, GPU) trên máy đích → loại khỏi đích kèm lý do.

## 5. Hợp đồng và dữ liệu phải thêm

| Repo | Thêm | Loại |
|---|---|---|
| `mechops-platform` | `api/package-manifest.schema.json`, bảng gói/thành phần/cài đặt/license, endpoint Kho gói, kiểm license (ADR-0026) | hợp đồng mới, tag `api-v` |
| `mechops-agent` | `specs/`: `kind: edge` trong `inventory`; schema manifest OTA mang giới hạn tài nguyên, thiết bị, mạng, nhiều container | chỉ thêm (minor), đội web duyệt |
| `mechops-robotics-backend` | CI build image gói `fleet`; đọc năng lực `provides` của gói khác | không đổi `api/` lúc đầu |
| `mechops-packages` (ADR-0028) | Mã nguồn và manifest mọi gói MechOps (kể cả manifest của `robotics-backend`), tag `<id>-vX.Y.Z`, CI đẩy ứng viên lên Hub | repo riêng tư, đội robotics |
| `mechops-hub` (ADR-0027) | Cấp license, registry gói, phát hành, kiểm giấy phép mã nguồn — quản trị phía MechOps: `14-mechops-hub.md` | repo riêng tư |

## 6. Ngoài phạm vi (có chủ đích)

- Gói của bên thứ ba và chữ ký gói: ADR riêng khi mở kho (Phase 1+).
- Kubernetes cho gói fleet: xét lại khi SaaS nhiều tenant (ADR-0025 phương án 3).
- Thanh toán trực tuyến: Phase 0–1 bán qua hợp đồng, MechOps phát file license.
- DRM chống vá bỏ license (ADR-0026: license là hợp đồng, không phải DRM).

## 7. Test ID

> 2026-12-09: APP-01..08 **đã vào catalog** (nhóm R), thêm APP-09, APP-10 cho phía agent. LIC chưa
> vào catalog: thêm khi plan license (M5) bắt đầu.

Thêm vào `05-test-catalog.md` + `track.py` + `commit_msg.py` ở cả 5 repo khi plan đầu tiên dùng tới.

| ID | Tầng | Định nghĩa "xong" |
|---|---|---|
| APP-01 | [I] | Manifest sai schema, image không theo digest, thiếu kết quả kiểm giấy phép → gói không vào Kho |
| APP-02 | [I] | Bật gói cho nhóm có robot thiếu `requires` → robot đó bị loại khỏi đích, kèm lý do; robot khác chạy |
| APP-03 | [I] | Hai gói cùng ghi `/map` ngoài nhóm chế độ → không cho bật, chỉ rõ topic và gói |
| APP-04 | [I] E2E | Đổi chế độ mapping → navigation trên sim; gói mới không khoẻ trong N giây → rollback về chế độ cũ |
| APP-05 | [I] | Robot đang giữ task → nút đổi chế độ bị chặn |
| APP-06 | [I] E2E | Gói `fleet` cài lên máy edge qua OTA builtin: cert CN `pkg-<id>`, chỉ publish được `services/<id>/#` |
| APP-07 | [I] | Gỡ gói đang được gói khác `requires` → bị chặn, chỉ rõ gói phụ thuộc |
| APP-08 | [I] E2E | `slam-2d` lập bản đồ trên sim → bản đồ vào robotics-backend (`map.published`) và hiện trên 3D twin |
| LIC-01 | [U] | License sai chữ ký, sai `instanceId`, hay bị sửa một byte → từ chối, audit ghi `licenseId`, không log nội dung |
| LIC-02 | [I] | Deployment vượt `maxRobots` hay khi đã hết hạn → 402/409, không publish gì |
| LIC-03 | [I] | Dùng thử lần hai cùng gói trên cùng bản cài → bị từ chối; thử quá 3 robot → bị từ chối |
| LIC-04 | [I] | Hết hạn: gói vẫn chạy, không thêm robot, cảnh báo; hết ân hạn: chỉ dừng trên robot đứng yên, không giữ task |
| LIC-05 | [U] | Lùi đồng hồ quá 24 h so với mốc lớn nhất đã thấy → coi như hết hạn, báo lỗi đồng hồ |

## 8. Thứ tự làm (đề xuất, founder chốt vào master plan)

| Bước | Nội dung | Cần trước |
|---|---|---|
| 1 | Schema manifest OTA của agent thiết kế đủ cho gói (tài nguyên, thiết bị, nhiều container) | M3 OTA v1 đang mở |
| 2 | Agent `kind: edge`; robotics-backend đóng thành gói fleet | M3 |
| 3 | Kho gói, manifest gói, bật/tắt/cấu hình, chế độ; gói mặc định `slam-2d`, `localization`, `navigation`, `ros-bridge` | bước 1–2 |
| 4 | License (ADR-0026), registry gói thêm, dùng thử | bước 3 |
| 5 | Gói thêm đầu tiên (đề xuất `docking`, `map-merge`) | bước 4 |

Đề xuất đặt bước 1–3 thành **M3b — Gói tính năng** ngay sau M3, bước 4–5 trong M5 (cùng installer
và white-label).

## 9. Câu hỏi mở

| # | Câu hỏi | Ai quyết | Đề xuất |
|---|---|---|---|
| G1 | Danh sách gói mặc định và gói thêm ở mục 2 | founder | **Đã chốt 2026-12-08:** như bảng |
| G2 | Giá theo robot của gói thêm, chiết khấu theo số robot | founder | **Đã chốt 2026-12-08:** cấu hình trong Hub; mặc định ở `14-mechops-hub.md` mục 4b |
| G3 | Đưa M3b vào master plan, dời các mốc sau | founder | **Đã chốt 2026-12-08:** như mục 8, đã vào `08-master-plan.md` |
| G4 | Robot Humble có được dùng thử gói không | founder | **Đã chốt 2026-12-08:** có, kèm cảnh báo "hỗ trợ cố gắng" |
