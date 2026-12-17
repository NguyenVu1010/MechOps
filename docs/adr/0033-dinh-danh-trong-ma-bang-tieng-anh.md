# ADR-0033: Định danh trong mã bằng tiếng Anh, tài liệu vẫn tiếng Việt
- Status: accepted
- Date: 2026-12-17
- Covers: []
- Liên quan: S0066 (quy ước tên tiếng Anh, lúc dựng gói slam-mapping), ADR-0019 (năm repo đội), ADR-0028 (gói ở mechops-packages), ADR-0032 (tên gói `ban-do-slam` đổi theo ADR này)

## Context

Tới 2026-12-17, định danh trong mã trộn hai thứ tiếng: crate, module, hàm và kiểu phần lớn tiếng Anh
(`coordmaps.rs`, `pkgmaps.rs`), nhưng tên test, file test, một số hàm, biến, tên gói và tên nhánh là
tiếng Việt không dấu (`prv01_enroll_token_hop_le`, `it_ban_do_coord.rs`, `cmp07_goi_nap_ban_do`, gói
`ban-do-slam`). Quy ước đặt tên test trong skill `rust-conventions` còn lấy ví dụ tiếng Việt.

Founder yêu cầu (2026-12-17): "sử dụng tiếng anh cho các thành phần trong ứng dụng", và chọn đổi
toàn bộ mã nguồn đã có, không chỉ mã mới. Repo `mechops-agent` công khai; tên tiếng Việt không dấu
khó đọc với người ngoài và dễ nhầm nghĩa (`ban` = bản / bàn / bán).

## Options đã cân nhắc

1. **Chỉ áp cho mã mới**: rẻ, nhưng hai thứ tiếng sống song song lâu dài; người đọc vẫn phải
   đoán nghĩa tên cũ. Founder đã loại.
2. **Đổi cả chữ hiển thị trên giao diện** (dashboard, mobile, thông báo lỗi): là việc i18n, khác
   bản chất với đặt tên trong mã; founder không chọn trong đợt này.
3. **Đổi mọi định danh trong mã, giữ tài liệu tiếng Việt** (chọn).

## Decision

**Tiếng Anh** cho mọi định danh trong mã ở mọi repo MechOps:
- tên crate, package, module, file mã, thư mục mã, hàm, phương thức, kiểu, biến, hằng, macro;
- tên test: `<id bỏ gạch, chữ thường>_<english_description>` (Rust, Python, TS), `Test<ID bỏ gạch>_<EnglishDescription>` (Go) — tiền tố ID giữ nguyên để tracker khớp;
- tên gói tính năng, thành phần trong manifest, image, container, service compose, khoá cấu hình mới, cờ CLI mới;
- tên nhánh git mới.

**Giữ tiếng Việt**: tài liệu (`docs/`, ADR, catalog, README), `.steering/` (plan, spec, clarify,
mục nhật ký), commit message, chữ hiển thị cho người dùng (việc i18n là quyết định riêng).
Comment và chuỗi log: mã mới viết tiếng Anh (S0066); comment và log đã có không đổi hàng loạt,
sửa dần khi chạm tới.

**Không đổi dù đang tiếng Việt** (đổi là phá vỡ hoặc mất dấu vết):
- field, topic, mã lỗi, giá trị enum trong hợp đồng `specs/` và `api/` — thêm bản mới cạnh bản cũ
  nếu cần, theo luật chỉ thêm;
- tên file migration SQL đã áp ở bất kỳ DB nào; khoá cấu hình, biến môi trường, cờ CLI đã phát hành
  (đổi thì giữ tên cũ làm bí danh);
- tên nhánh đã push, tag, ID test catalog, mục steering đã đóng, plan đã freeze, evidence.

**Tên gói của ADR-0032**: `ban-do-slam` → `slam-mapping` (gói chưa phát hành, chưa rời máy dev).

Cách đổi mã đã có: mỗi repo một nhánh `chore/english-identifiers` chồng lên nhánh mới nhất, chỉ đổi
tên (không đổi hành vi), `./mo verify` và lượt test tích hợp có tracking xanh trước và sau, tracker
không mất ID nào.

## Consequences

- Skill `rust-conventions`, `test-evidence`, `task` và CLAUDE.md của mọi repo đổi ví dụ đặt tên sang
  tiếng Anh; spec-guardian coi định danh tiếng Việt mới là lỗi cần sửa.
- Đổi tên hàng loạt chạm nhiều file: các nhánh khác đang mở sẽ xung đột khi rebase. Làm khi các
  nhánh chồng của đợt bản đồ đã xong, một repo một lượt.
- Evidence cũ giữ tên test cũ; lượt tracking kế tiếp ghi tên mới. Tracker khớp theo tiền tố ID nên
  trạng thái không đổi.
- Tài liệu tiếng Việt nhắc tên mã cũ (plan đã freeze, steering đã đóng) không sửa; tài liệu còn sửa
  được thì cập nhật theo tên mới.
