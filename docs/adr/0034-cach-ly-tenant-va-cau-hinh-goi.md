# ADR-0034: Cách ly tenant giữa thành phần gói bằng CA trung gian theo tenant; cấu hình gói theo tenant đi vào env của thành phần
- Status: accepted
- Date: 2026-12-18
- Covers: [SLM-06, APP-17, APP-18, APP-19, APP-20, SVC-07]
- Liên quan: ADR-0016 (CA, enroll), ADR-0025 (gói tính năng), ADR-0031 (cert gói do agent xin hộ),
  ADR-0032 (pipeline bản đồ, bridge zenoh)

## Context

Gói `slam-mapping` (ADR-0032) là gói đầu tiên mà **thành phần của gói nói chuyện thẳng với nhau** qua
mạng: bridge zenoh trên robot nối tới bridge zenoh trên máy edge bằng mTLS, dùng cert gói ADR-0031.
Làm SLM-28/29 (2026-12-18) lộ ra ba chỗ hở:

1. **Không cách ly tenant.**
   - Cert gói của mọi tenant có cùng CN `pkg-<id>` và cùng một CA platform ký.
   - `ca.pem` agent gắn vào container chính là CA đó.
   - Router zenoh chỉ kiểm chuỗi cert, không kiểm `O`. ACL của zenoh chỉ khớp theo CN.
   - Hệ quả: robot tenant B có cert `pkg-slam-mapping` hợp lệ nối được vào edge tenant A (SLM-06 đỏ).
2. **Không kiểm được tên máy edge.**
   - Cert gói không có SAN của máy edge, nên client zenoh (mặc định kiểm tên) không nối được với cert
     thật.
   - SLM-29 xanh chỉ vì cert test tự thêm SAN.
3. **Cấu hình gói theo tenant không có đường xuống thành phần.**
   - Manifest có khối `config` (JSON Schema, dashboard dựng form) nhưng giá trị không đi đâu cả.
   - Robot không biết địa chỉ edge (`SLAM_EDGE_ENDPOINT` đang để giữ chỗ `edge.invalid`).
   - Mapper không nhận `grid`/`mesh`, không biết tenant và URL robotics-backend.

Founder đồng ý hướng CA trung gian theo tenant ngày 2026-12-18.

## Options đã cân nhắc

### Q1. Cách ly tenant cho mTLS giữa thành phần gói

1. **CA trung gian theo tenant.** ← chọn
   - Platform ký cert gói bằng một CA trung gian riêng của tenant.
   - CA trung gian do một **CA gói gốc mới** của platform ký (`pathLen 1`). Không dùng CA hiện có, vì CA
     đó có `pathLen 0` (`server/src/ca.rs`) nên không được ký CA trung gian. CA hiện có vẫn ký cert
     agent như cũ.
   - Agent gắn CA trung gian đó làm gốc tin cậy cho kết nối **giữa thành phần gói**.
   - Router zenoh của tenant A chỉ nhận chuỗi cert về CA của A, nên không cần zenoh hiểu `O`.
   - Bên kiểm theo gốc platform (kernel, Package API) vẫn xác thực được, vì `tls.crt` gửi kèm cả chuỗi.
2. **Đưa tenant vào CN** (`pkg-<id>.<tenant>`) rồi dùng ACL theo CN của zenoh. Loại vì:
   - đổi nghĩa CN mà kernel đang kiểm (EXT-45), là breaking;
   - ACL phải liệt kê từng tenant trong cấu hình của gói.
3. **Proxy TLS kiểm `O`** đặt trước router (kiểu stunnel). Loại vì:
   - thêm công cụ, image và cổng;
   - zenoh không còn thấy danh tính thật của client.
4. **Mỗi tenant một máy edge, tin vào mạng.** Loại: mạng không phải ranh giới bảo mật (constitution).

### Q2. Kiểm tên máy edge

1. **Tắt kiểm tên khi nối (`verify_name_on_connect: false`), tin bằng CA tenant.** ← chọn
   - Mọi cert dưới CA tenant của gói đều là thành phần cùng gói, cùng tenant.
   - Cái mất: một robot cùng tenant, cùng gói giả được edge. Chấp nhận được, vì nó đã có quyền đẩy cảm
     biến vào chính hệ thống đó.
2. **Platform cấp SAN theo địa chỉ máy edge.** Loại:
   - địa chỉ do mạng của site quyết định và đổi được;
   - platform không biết địa chỉ đúng.

### Q3. Cấu hình gói theo tenant xuống thành phần

1. **Chỗ giữ trong `env` của manifest, platform điền lúc tạo lệnh OTA.** ← chọn
   - Cú pháp:
     - `${config.<đường>}` lấy từ cấu hình của bản cài, đã kiểm theo `config` của manifest và điền mặc
       định;
     - `${tenant}` là tenant;
     - `${backend.url}` là URL Coord API robotics-backend của tenant.
   - Chuỗi giữ nguyên, số hay bool thành chuỗi, object thành JSON gọn.
   - Đường không có giá trị thì lệnh không gửi: lỗi `config_missing`, cùng chỗ với kiểm APP-15.
   - Agent không đổi gì.
2. **Agent ghi file cấu hình vào container** (thêm trường vào manifest OTA). Loại: đổi `specs/` agent cho
   cái platform tự làm được.
3. **Riêng địa chỉ edge: agent edge tự công bố.** Loại: chỉ giải được một giá trị, mà gói còn nhiều cấu
   hình khác.

## Decision

### Hợp đồng (chỉ thêm)

| File | Repo | Thêm gì |
|---|---|---|
| `init-ca` của server | platform | Sinh thêm CA gói gốc (`pathLen 1`) cạnh CA hiện có; CA trung gian theo tenant tạo khi xin cert gói lần đầu, khoá mã hoá như khoá CA |
| `--client-ca` của kernel | robotics-backend (cấu hình) | Gộp gốc CA gói với gốc platform. Cert gói cũ (hạn 24 giờ, do CA hiện có ký) vẫn qua trong lúc chuyển |
| `api/openapi.yaml` `POST /v1/package-certs` | platform | Response thêm `tenantCaPem` (CA trung gian của tenant). `certPem` gồm leaf + CA trung gian. `caPem` giữ nguyên nghĩa. |
| `api/openapi.yaml` bật gói | platform | Body nhận `config` (object), kiểm theo `config` của manifest, lỗi `400 config_invalid`; ảnh trạng thái bản cài trả `config` |
| `api/package-manifest.schema.json` | platform | Mô tả `env`: giá trị được có chỗ giữ `${config.…}`, `${tenant}`, `${backend.url}` (pattern không đổi) |
| `specs/schemas/ota-manifest.schema.json` | agent | Mô tả `packageIdentity`: thêm file `tenant-ca.pem`, env `MECHOPS_PACKAGE_TENANT_CA` |

### Gói `slam-mapping`

- Hai bridge dùng `tenant-ca.pem` làm `root_ca_certificate`, kèm `verify_name_on_connect: false`.
- `config` thêm `edgeEndpoint` (bắt buộc, `^tls/[A-Za-z0-9._-]+:[0-9]{1,5}$`). Robot đặt
  `SLAM_EDGE_ENDPOINT: ${config.edgeEndpoint}`.
- Mapper nhận:
  - `SLAM_MAPPING_TENANT: ${tenant}`;
  - `SLAM_MAPPING_BASE_URL: ${backend.url}`;
  - `SLAM_MAPPING_CONFIG_JSON: ${config}`.

### Test ID mới

| ID | Repo | Nội dung |
|---|---|---|
| APP-17 | platform | Cert gói của hai tenant ký bởi hai CA trung gian khác nhau, cùng gốc CA gói. `tenantCaPem` đúng của tenant. `certPem` có chuỗi tới gốc. |
| APP-18 | agent | Có `tenantCaPem` → ghi `tenant-ca.pem` (chỉ đọc) và đặt env `MECHOPS_PACKAGE_TENANT_CA`. Không có trường này thì như cũ. |
| APP-19 | platform | `env` có `${config.x}`, `${tenant}`, `${backend.url}` → lệnh OTA mang giá trị đã điền. Đường không có giá trị → `config_missing`, không gửi. |
| APP-20 | platform | Bật gói với `config` sai schema → `400 config_invalid`. Thiếu trường có `default` → điền mặc định. |

SLM-06 (đã có) kiểm ở mechops-packages: hai CA tenant dưới một gốc; robot tenant B bị edge tenant A từ
chối; robot tenant A không bị ảnh hưởng.

### Thứ tự

1. Hợp đồng platform (`api-v…`) và agent (`spec-v…`).
2. Platform: APP-17, APP-20, APP-19.
3. Agent: APP-18.
4. mechops-packages: bridge, manifest, SLM-06.

## Consequences

+ Cách ly tenant cho mọi gói có thành phần nói chuyện với nhau, không cần thêm công cụ.
+ Kernel và Package API không đổi cách kiểm.
+ Gói nhận cấu hình theo tenant mà không phải tự gọi về platform. Agent không phải đổi gì cho Q3.
− Platform giữ thêm khoá CA gói gốc và một khoá CA cho mỗi tenant (tạo khi xin cert gói lần đầu).
− Kernel phải tin thêm gốc CA gói (đổi cấu hình triển khai, không đổi mã).
− Trong cùng tenant và cùng gói, thành phần có thể giả nhau (Q2).
− Giá trị env vẫn giới hạn 1024 ký tự. Cấu hình lớn hơn phải chờ cách khác.
