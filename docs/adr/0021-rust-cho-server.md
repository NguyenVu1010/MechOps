# ADR-0021: Rust cho server, thay Go
- Status: accepted
- Date: 2026-12-01
- Covers: []
- Supersedes: ADR-0009

## Context

ADR-0009 chọn Go cho server và ghi điều kiện xét lại: "sau M3 nếu team đã thạo Rust".
Tới 2026-12-01 server vẫn chỉ là `func main() {}`, 0/49 test, chưa có dòng Go nghiệp vụ
nào. Agent đã chốt Rust (ADR-0012). Founder quyết định chuyển server sang Rust ngay
bây giờ, trước khi viết dòng code đầu tiên. Đây là thời điểm rẻ nhất để đổi.

Lý do đổi:

1. **Một ngôn ngữ hệ thống, một toolchain.** Hai repo code chính (agent, platform) dùng
   chung container dev, chung clippy/cargo-deny, chung quy ước lỗi và log. Người review
   chỉ cần học một ngôn ngữ thay vì hai.
2. **Kiểu protocol sinh cùng một cách ở hai đầu.** Agent sinh kiểu từ `specs/schemas/`
   bằng `typify`. Server dùng đúng công cụ đó, nên hai đầu không thể hiểu khác nhau một
   schema. Với Go, phía server phải viết tay struct hoặc thêm một bộ sinh khác.
3. **PKI dùng cùng crate.** Agent sinh CSR bằng `rcgen`; CA của server (ADR-0016) ký
   bằng `rcgen` và đọc bằng `x509-parser`. Một bộ thư viện X.509 cho cả hai đầu.
4. **Fleet Manager có state machine** (staged rollout, ADR-0015) — cùng lợi thế
   `enum` + `match` đủ nhánh mà ADR-0012 dùng cho OTA phía agent.

Rủi ro đã biết: Rust viết chậm hơn Go cho CRUD, và hệ sinh thái thiếu `sqlc`. Chấp nhận
được vì server Phase 0 nhỏ (enroll, ingest, SSE, fleet, terminal relay).

## Options đã cân nhắc

1. **Giữ Go (ADR-0009).** Nhanh cho CRUD, nhưng hai ngôn ngữ hệ thống, hai bộ kiểu protocol.
2. **Rust cho server, giữ ranh giới protocol bằng `specs/`.** ← chọn
3. **Rust cho server và dùng chung crate `protocol` với agent qua git dependency.**
   Loại: agent là repo public, platform private; dependency git vắt qua hai repo khác
   đội làm hỏng thứ tự phát hành theo tag (ADR-0019). Mỗi repo tự sinh kiểu từ bản `specs/`
   đã ghim theo tag `spec-vX.Y.Z`, nên constitution #7 vẫn đúng: không ai import code của ai.

## Decision

**Server viết bằng Rust**, cùng phiên bản toolchain với agent (ghim trong `rust-toolchain.toml`
của mỗi repo và trong `docker/dev.Dockerfile`). ADR-0009 chuyển sang superseded.

Bộ crate server Phase 0. Thêm crate ngoài danh sách này hoặc ngoài danh sách ADR-0012
cần ADR theo constitution #5:

| Việc | Crate | Thay cho (Go, ADR-0009 / 02-dev-plan) |
|---|---|---|
| Runtime | tokio | goroutine |
| HTTP, SSE | axum (SSE có sẵn) | chi |
| TLS, mTLS cho `/v1/agents/me/renew` | rustls, tokio-rustls | crypto/tls |
| DB | sqlx (postgres, runtime-tokio, tls-rustls, migrate) | pgx + sqlc |
| Migration | `sqlx::migrate!` nhúng `server/migrations/` | golang-migrate |
| MQTT 5 | rumqttc (module v5), cùng crate agent | paho.golang |
| PKI | rcgen (feature `x509-parser`), x509-parser | crypto/x509 |
| Config | clap (feature `env`) | caarlos0/env |
| Log | tracing, tracing-subscriber (JSON) | slog |
| Lỗi | thiserror (lib), anyhow (bin) | `fmt.Errorf %w` |
| JSON | serde, serde_json; jsonschema trong test | encoding/json |
| Kiểu protocol | typify, từ `specs/schemas/` đã ghim | viết tay |
| Mật khẩu, phiên (M2) | argon2, jsonwebtoken | bcrypt, JWT |
| Ngẫu nhiên, băm token | rand, sha2, hex | crypto/rand, sha256 |
| Thời gian, ID | time, uuid | time, uuid |

Crate dùng chung hai đầu, bổ sung cho danh sách ADR-0012: **reqwest** (feature
`rustls-tls`, không OpenSSL) cho HTTP client — agent gọi `/v1/enroll`, test tích hợp
server gọi API của chính nó.

Luật SQL thay cho "SQL qua sqlc": **mọi câu SQL nằm trong `server/queries/*.sql`**, nạp
bằng `include_str!` vào `sqlx::query`. Không có chuỗi SQL trong file `.rs`. Không dùng
macro `query!` có kiểm lúc compile, vì nó buộc CI và máy dev có Postgres sống lúc build;
lỗi SQL được bắt bằng test tích hợp chạy trên Postgres thật.

Luật Rust của agent (ADR-0012) áp dụng nguyên cho server: `#![forbid(unsafe_code)]`,
clippy cấm `unwrap`/`expect`/`println!` ngoài test, `cargo-deny check` trong `./mo verify`.

## Consequences

+ Một ngôn ngữ hệ thống cho agent và server. Dashboard vẫn là Next.js (ADR-0017).
+ Kiểu protocol hai đầu sinh từ cùng schema bằng cùng công cụ.
+ Module Go `protocol/` và `server/` (đều rỗng) bị thay bằng crate Rust. Không mất code.
− Không có sqlc: kiểu trả về của query viết tay (`FromRow`), lỗi SQL chỉ lộ ở test tích hợp.
− Compile Rust chậm hơn Go; CI cần cache `target/`.
− Robotics-backend vẫn tự chọn ngôn ngữ (ADR-0019, ADR-0020); ADR này không ràng buộc đội đó.
