# ADR-0024: Robotics-backend lấy danh sách robot từ platform: ảnh trạng thái qua REST, sự kiện device qua kênh B
- Status: accepted
- Date: 2026-12-08
- Covers: [] (nhóm FLT-xx của robotics-backend và COE-06 thêm vào catalog trước bài test đầu tiên — `mechops-robotics-backend/docs/product/lo-trinh-tinh-nang.md`)
- Bổ sung cho: ADR-0020 (không supersede; chỉ mở rộng ranh giới truy cập của robotics-backend)

## Context

Robotics-backend phải biết robot nào trong tenant có năng lực `coord` (ADR-0020 luật 7): robot không có năng lực bị coi là vật cản và không bao giờ nhận lease. Robot nào bị gỡ hoặc thu hồi thì lease của nó phải được nhả.

Năng lực nằm trong `agents/{id}/inventory` (field `capabilities`, spec 0.4.0, CRD-04). Nhưng ADR-0020 chỉ cho robotics-backend vào broker với ACL `devices/+/coord/#` và `services/coord/#`, nên nó không đọc được inventory. ADR-0020 cũng đặt platform làm chủ dữ liệu thiết bị và tenant, và cấm bên này sửa dữ liệu của bên kia.

Kênh B chiều platform → robotics-backend (`services/platform/events/...`) đã có trong bảng kênh của ADR-0020, nhưng chưa có ACL cho robotics-backend nghe nó, và platform chưa có `api/events.yaml`.

## Options đã cân nhắc

1. **Platform làm nguồn: ảnh trạng thái qua REST, sau đó nghe sự kiện device có `seq` qua kênh B.** ← chọn
   - Đúng luật chủ dữ liệu của ADR-0020: platform là nguồn duy nhất.
   - Dùng lại đúng mẫu "ảnh trạng thái trước, sự kiện sau" (ADR-0020 luật 4), không thêm cơ chế.
   - Cần đội web làm `api/events.yaml` và endpoint đọc thiết bị cho client service.
2. **Chỉ dùng file cấu hình tĩnh ở robotics-backend.**
   - Không phải sửa hợp đồng nào.
   - Đổi đội robot thì phải sửa tay, dễ lệch với thật. Robot bị thu hồi vẫn nằm trong danh sách tới khi có người sửa.
3. **Cho robotics-backend đọc thẳng `agents/+/inventory`.**
   - Đơn giản nhất.
   - Robotics-backend đọc trực tiếp dữ liệu platform làm chủ, ngược luật chủ dữ liệu. Không biết robot đã bị thu hồi (thu hồi là trạng thái của platform, không nằm trong inventory). Phải mở ACL rộng tới mọi agent.

## Decision

Chọn phương án 1.

- **Sự kiện.** Platform phát `mechops/v1/{tenant}/services/platform/events/device`:
  - MQTT 5, QoS 1, không retained, một luồng `seq` mỗi tenant (ADR-0020 luật 3).
  - Có ít nhất các loại: thiết bị thêm vào, đổi `capabilities`, bị gỡ, bị thu hồi.
  - Tên field và schema chốt trong `mechops-platform/api/events.yaml` (bên phát làm chủ, ADR-0020 kênh B). Robotics-backend duyệt khi sửa.
- **Ảnh trạng thái.** Platform có endpoint REST đọc danh sách thiết bị của tenant kèm `capabilities` và `seq` watermark. Robotics-backend gọi bằng chứng chỉ mTLS service của nó. Khi khởi động, hoặc khi thấy `seq` bị hụt, robotics-backend tải lại ảnh này.
- **ACL.** Chứng chỉ của robotics-backend được thêm quyền **chỉ subscribe** `services/platform/events/#`. Các quyền khác của ADR-0020 giữ nguyên. Robotics-backend vẫn không đọc `agents/+/...` hay telemetry.
- **Lưới an toàn.** Danh sách robot là thông tin để lập kế hoạch, không phải cơ chế an toàn:
  - Agent vẫn tự từ chối lease cho device không có năng lực (`rejected: not_capable`, CRD-04). Robotics-backend gặp ack này thì đánh dấu robot là vật cản.
  - Trong lúc platform chưa có sự kiện device, robotics-backend dùng file cấu hình tĩnh. Khi platform có, file này bỏ đi.
- **Phạm vi:** không đổi kênh C, không đổi spec của agent.

## Consequences

+ Một nguồn sự thật cho thiết bị. Robot bị thu hồi biến khỏi điều phối mà không cần ai sửa tay.
+ Không thêm giao thức hay thư viện. Cùng mẫu ảnh trạng thái + `seq` mà platform đã dùng để đọc sự kiện của robotics-backend.
− Đội web có thêm việc: `api/events.yaml`, phát sự kiện device, endpoint đọc thiết bị cho client service, và ACL mới. Platform đang dừng chờ review, nên việc này xếp sau review đó.
− Hai hợp đồng có tag (sự kiện platform và Coord API) phụ thuộc chéo nhau. Bản N và N-1 phải cùng chạy được (luật phiên bản ADR-0019).
− Thêm một quyền ACL. Kiểm bằng test ACL của platform khi viết rule: robotics-backend không publish được vào `services/platform/#` và không đọc được `agents/+/#`.
