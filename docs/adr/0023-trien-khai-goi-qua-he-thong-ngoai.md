# ADR-0023: Cài gói cho robot qua hệ thống ngoài — platform điều phối, provider thực thi
- Status: accepted
- Date: 2026-12-05
- Covers: [] (nhóm PKG-xx thêm vào catalog trước bài test đầu tiên — `docs/product/11-chuc-nang-platform.md` mục 6)
- Liên quan: ADR-0015 (OTA tự xây), ADR-0005 (rollback tại agent), ADR-0020 (luật hợp đồng giữa service)

## Context

Ngày 2026-12-05 founder định nghĩa "cài gói cho agent (có thể gọi sang bên khác)" là:
**platform chỉ điều phối, giao việc cài cho hệ thống khác** — CI/CD của vendor, Ansible/AWX,
Mender, RAUC… qua webhook/adapter.

ADR-0015 đã chốt OTA app-level (Docker image theo digest, wave, rollback tại agent) là phần
**tự xây** và là sản phẩm chủ lực. Nhưng vendor thật thường đã có công cụ cài đặt riêng (gói
`.deb`, playbook Ansible, image OS qua RAUC) mà họ không bỏ. Nếu MechOps chỉ cài được Docker
image, vendor phải dùng hai bảng điều khiển.

## Options đã cân nhắc

1. **Provider qua webhook: platform gửi job đã ký, hệ thống ngoài thực thi rồi gọi lại báo
   tiến độ.** ← chọn
   - Một giao diện chung cho mọi hệ thống ngoài; thêm hệ thống mới là viết một adapter nhỏ phía
     vendor (hoặc dùng sẵn job template của AWX/CI) chứ không sửa platform.
   - Hỏng thế nào: hệ thống ngoài treo hoặc báo sai — platform có timeout và chỉ tin chữ ký.
2. **Agent chạy lệnh cài tuỳ ý trên robot (`exec` provider).** Linh hoạt nhất, nhưng biến kênh
   lệnh thành remote shell không qua audit phiên (đi vòng TRM), và rollback không ai đảm bảo.
   Loại cho Phase 0; nếu cần sẽ là ADR riêng có allowlist lệnh.
3. **Adapter riêng cho từng sản phẩm (Mender API, AWX API, GitLab API…) trong server.** Mỗi
   adapter là mã phải bảo trì theo phiên bản API của bên thứ ba; part-time không kham nổi.
   Webhook chung + tài liệu mẫu cho AWX/GitLab CI đạt cùng kết quả.
4. **Không làm, chỉ OTA Docker.** Founder loại ngày 2026-12-05.

## Decision

### Mô hình

- **Deployment** (đã có trong master plan M3) thêm trường `provider`:
  - `builtin` — OTA của ADR-0015, giữ nguyên mọi luật của constitution #3. Mặc định.
  - `<tên provider>` — do admin khai trong Cài đặt → Provider.
- Một **provider** gồm: tên, URL HTTPS nhận job, secret HMAC (sinh bởi platform, hiện một lần),
  timeout mỗi robot (mặc định 30 phút), JSON Schema tham số job (dashboard dựng form từ đó —
  cùng mẫu task-types của ADR-0020).
- Wave, nhóm robot, dừng-khi-fail dùng lại của `SRV.fleet`: platform gọi provider **theo từng
  robot trong wave**, chờ kết quả rồi mới sang wave sau.

### Hợp đồng webhook (bản đầu `api/provider.yaml` trong `mechops-platform`, tag theo `api-v`)

- Platform → provider: `POST <url>` thân JSON `{jobId, deploymentId, deviceId, agentId,
  params, callbackUrl, expiresAt}`, header `X-MechOps-Signature: sha256=<HMAC(secret, body)>`
  và `X-MechOps-Timestamp` (từ chối nếu lệch > 5 phút — chống phát lại).
- Provider → platform: `POST /v1/provider-jobs/{jobId}/events` với `{state: running|succeeded|
  failed, message?, version?}`, ký cùng cách. Sai chữ ký, job không thuộc provider đó, hay
  trạng thái lùi → 401/409, ghi audit, không đổi trạng thái.
- Hết `timeout` không có kết quả cuối → job `failed: timeout`, wave dừng như robot fail.

### Điều platform KHÔNG hứa với provider ngoài

- Không rollback tự động, không ghi SQLite trước hành động, không pull theo digest — các đảm
  bảo đó chỉ có ở `builtin`. Dashboard ghi rõ "do <provider> thực hiện" trên deployment.
- Sau khi provider báo `succeeded`, platform chỉ tin trạng thái robot qua telemetry thật
  (robot online lại, version mới trong `inventory`/`state` nếu có) để đánh dấu "đã xác nhận".

### An ninh

- URL provider phải HTTPS; không cho trỏ tới địa chỉ nội bộ của chính instance (chống SSRF tới
  Postgres/EMQX) — chặn loopback, link-local và mạng compose.
- Secret HMAC lưu mã hoá trong DB bằng khoá từ `.env` (cùng chỗ `MECHOPS_JWT_SECRET`), không
  bao giờ trả lại qua API hay log. Chỉ admin tạo/sửa/xoá provider và tạo deployment.
- Mọi job, callback và lỗi chữ ký vào `audit_log`.

## Consequences

+ Vendor giữ công cụ cài đặt sẵn có, vẫn có một chỗ duy nhất để xem và chạy rollout theo wave.
+ Không thêm dependency; không đổi `specs/` của agent (agent không biết provider tồn tại).
+ Đường để làm OS-level OTA (RAUC) mà không tự xây: RAUC chạy dưới provider của vendor.
− Độ tin cậy của deployment ngoài bằng độ tin cậy của hệ thống ngoài; "0 sự cố brick" của
  Phase 0 chỉ áp cho `builtin`.
− Platform mở thêm một endpoint nhận gọi từ ngoài (`/v1/provider-jobs/...`) — phải qua Caddy
  như mọi API, có rate-limit theo provider.
− Thêm một hợp đồng có tag (`api/provider.yaml`) phải giữ tương thích N/N-1.
