# ADR-0025: Gói tính năng và Kho gói — gói `fleet` chạy dưới agent trên máy edge
- Status: accepted
- Date: 2026-12-08
- Covers: [] (nhóm APP-xx thêm vào catalog trước bài test đầu tiên — `docs/product/13-goi-tinh-nang.md` mục 7)
- Liên quan: ADR-0015 (OTA tự xây), ADR-0005 (rollback tại agent), ADR-0023 (provider ngoài),
  ADR-0020 (danh tính và ACL của service), ADR-0018 (ROS 2 Jazzy), ADR-0026 (license gói)

## Context

Founder (2026-12-08): platform quản lý các service; người dùng bấm thêm tính năng khi cần, ví dụ
SLAM. Platform tải bản build, chạy trên một hoặc nhiều robot tuỳ cấu hình người dùng đặt trên giao
diện. Các gói khác làm tương tự. Lần đầu chỉ có **gói mặc định**; gói thêm tải về khi cần, **trả
phí theo robot, có dùng thử** (license: ADR-0026). ROS chuẩn là **Jazzy**.

Đã có sẵn: OTA builtin (image theo digest, wave, rollback tại agent — ADR-0015, ADR-0005), cấu hình
robot dạng twin (`11-chuc-nang-platform.md` mục 3.4), provider ngoài (ADR-0023). Còn thiếu một khái
niệm gom những thứ này thành "tính năng" mà người dùng bật/tắt được.

Một số tính năng không chạy trên robot mà chạy phía server, ví dụ ghép bản đồ nhiều robot, kết nối
WMS, chính robotics-backend. Phải chọn chỗ chạy cho chúng. Bối cảnh: bán on-prem cho nhà máy, mỗi
khách một bản cài Docker Compose trên một máy (`01-spec-v2.md`), đội part-time.

## Options đã cân nhắc (chỗ chạy gói phía server)

1. **Platform gọi Docker Engine trên chính máy của nó.** Đơn giản, nhưng platform phải giữ docker
   socket, tức quyền root trên máy: một lỗi ở platform là mất máy. Phải viết lại triển khai,
   rollback, kiểm sức khoẻ cho server, trong khi agent đã có.
2. **Một agent chạy trên máy edge, máy đó là một device loại `edge`; gói `fleet` cài bằng OTA
   builtin như gói robot.** ← chọn
   - Dùng lại nguyên digest, wave, rollback, sức khoẻ, mTLS. Platform không chạm docker socket.
   - Máy edge có thể là chính máy chạy platform hoặc máy khác (máy GPU riêng cho SLAM 3D). Mở rộng
     bằng cách thêm máy edge.
3. **Kubernetes (k3s).** HA và mở rộng tốt, nhưng quá nặng cho khách SME và cho đội part-time. Xét
   lại khi làm SaaS nhiều tenant (Phase 1+).
4. **Provider ngoài (ADR-0023).** Giữ nguyên cho khách đã có Kubernetes hay CI/CD riêng: gói `fleet`
   được giao cho provider thay vì OTA builtin.

## Decision

### Gói tính năng

Một **gói** là một đơn vị người dùng bật/tắt được, mô tả bằng file `mechops-package.yaml`
(schema `package-manifest.schema.json`, hợp đồng của platform, `mechops-platform/api/`):

- `id`, `version` (semver), nhà phát hành, giấy phép mã nguồn của từng thành phần, `tier`:
  `default` (có sẵn, miễn phí) hoặc `addon` (tải thêm, cần license — ADR-0026).
- `kind`: `robot` (chạy trên từng robot) · `fleet` (chạy trên máy edge) · `robot+fleet` (cả hai,
  ví dụ SLAM nhiều robot: robot quét, edge ghép).
- Mỗi thành phần: image theo digest cho từng kiến trúc (`amd64`, `arm64`), giới hạn CPU/RAM, thiết bị
  cần (`/dev/video*`, GPU), mạng.
- `requires`: ROS distro (`jazzy`), cảm biến, năng lực robot, gói khác (ví dụ cầu ROS).
- `config`: JSON Schema; dashboard dựng form từ đó (cùng mẫu task-types của ADR-0020). Cấu hình đi
  xuống bằng twin cấu hình (mục 3.4), không bằng image mới.
- `ros`: topic/service gói đọc và ghi. Platform dùng để phát hiện xung đột (hai gói cùng ghi `/map`).
- `mode`: nhóm chế độ loại trừ nhau trên một robot, ví dụ `mapping` ↔ `navigation`. Đổi chế độ là
  một deployment: dừng gói chế độ cũ, chạy gói chế độ mới, rollback nếu gói mới không khoẻ.
- `provides`: năng lực gói bổ sung (`mapping`, `docking`…); robotics-backend và dashboard bật tính
  năng theo đó.
- `health`: cách agent/probe xác nhận gói khoẻ (container sống + tín hiệu từ probe trong N giây).

### Kho gói

- Kho gói là danh mục do platform hiển thị. Gói `default` đi kèm bản cài. Gói `addon` lấy từ
  registry của MechOps; quyền tải cấp theo license (ADR-0026).
- Phase 0–1: chỉ gói do MechOps phát hành. Gói của bên thứ ba cần ký gói và kiểm chữ ký: ADR riêng.
- Mỗi gói trước khi phát hành qua bước kiểm giấy phép tự động (thành phần GPL/LGPL, điều kiện phân
  phối), kết quả ghi vào manifest. Thiếu thì không phát hành.

### Cài và chạy

- Bật gói = tạo deployment (mục 3.6 của `11-chuc-nang-platform.md`) cho các thành phần, đích là
  robot/nhóm (thành phần `robot`) và máy edge (thành phần `fleet`). Wave, dừng-khi-fail, rollback
  như OTA builtin. Robot không đủ `requires` bị loại khỏi đích, kèm lý do.
- **Máy edge chạy agent** như robot, `kind: edge`. Mỗi thành phần `fleet` có danh tính riêng (cert
  CN `pkg-<id>`), quyền MQTT gói trong `services/<id>/#`, theo mẫu ADR-0020. Gói không đọc DB của
  platform; dữ liệu của gói nằm trong volume của nó.
- **Robotics-backend** là gói `fleet` mặc định đầu tiên.
- **Cầu ROS:** gói `fleet` cần dữ liệu ROS từ robot thì khai `requires` gói mặc định `ros-bridge`
  (Zenoh, `rmw_zenoh` của Jazzy). DDS không đi qua mạng nhà máy (multicast, NAT, Wi-Fi).

### ROS

- Gói đóng sẵn ROS **Jazzy** trong container. Robot chạy Jazzy: hỗ trợ đầy đủ. Robot Humble: "cố
  gắng" (message chuẩn thường nói chuyện được qua DDS, không đảm bảo); Kho gói ghi rõ mức hỗ trợ.

## Consequences

+ Một mô hình cho mọi tính năng: robot, server, hay cả hai. Thêm tính năng không sửa platform.
+ Không có thành phần nào giữ quyền root trên máy: gói chạy dưới agent, như trên robot.
+ Bản đồ từ gói SLAM đi thẳng vào robotics-backend (`map import`, plan `m2b-ban-do`) và 3D twin.
− **Đổi `specs/` của agent (chỉ thêm, minor):** `kind: edge` trong `inventory`; manifest OTA phải
  mang được giới hạn tài nguyên, thiết bị, mạng, nhiều container một gói. OTA manifest chưa có schema
  (M3), nên thiết kế từ đầu cho đủ. Đội agent làm qua plan riêng, đội web duyệt.
− Platform thêm hợp đồng `api/package-manifest.schema.json` (tag `api-v`), giữ N/N-1.
− Máy edge là một máy cần agent, cert, theo dõi: khách on-prem có thêm một thứ để cài (bản cài mặc
  định đặt agent edge ngay trên máy platform).
− Robot Humble chỉ được hỗ trợ "cố gắng".

## Bổ sung 2026-12-08 (ADR-0027)

Manifest gói và danh mục do **MechOps Hub** ký bằng khoá phát hành; platform kiểm chữ ký trước khi
hiện hay cài gói. "Registry của MechOps" ở trên là registry của Hub.
