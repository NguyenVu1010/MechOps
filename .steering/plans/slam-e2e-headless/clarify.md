---
plan: slam-e2e-headless
milestone: M3
status: answered
created: 2026-12-17T19:08:37Z
covers: [SLM-30]
adr: [0032, 0030]
requirements:
  - docs/adr/0032-pipeline-ban-do-slam-tap-trung.md
  - docs/adr/0030-e2e-repo-chinh.md
answered: 2026-12-17T19:09:11Z
questions: 3
---

# slam-e2e-headless · clarify — CHƯA RÕ CÁI GÌ

> Founder uỷ quyền tự chọn phương án khuyến nghị; lý do ghi tại đây.

### 1. Bag phát không có `/clock` qua bridge (ngoài allowlist), SLAM cần thời gian gì?
**Đáp:** Bài chạy `slam` với `USE_SIM_TIME=true` (biến có sẵn của thành phần) và một tiến trình phụ của
test phát `/clock` ở edge theo stamp của `/amr_01/imu/data` đã qua bridge. Robot thật dùng giờ thật nên
không cần; đây là giàn test. Loại: thêm `/clock` vào allowlist (mở đường robot → edge cho topic không phải
cảm biến); phát bag không `--clock` với `use_sim_time=false` (stamp cũ hơn giờ thật hàng ngày, SLAM bỏ
dữ liệu).

### 2. Harness: Rust như EXT-46 hay compose + Python?
**Đáp:** Compose (profile `map` trong `e2e/compose.yml`) + test Python chạy bằng `pyunit.py` của
mechops-packages; output cùng dạng `test <tên> ... ok` nên `track.py --cargo` đọc được. Runner Rust không
có docker nên không điều khiển được container gói. Loại: gắn docker socket vào runner (quyền root host
cho test); viết lại các thành phần gói thành tiến trình trong runner (không còn là image thật).

### 3. Kernel và gói nói chuyện ở địa chỉ nào?
**Đáp:** Mọi thành phần phía edge (bridge edge, `slam`, `mapper`, kernel, test) chung network namespace
của bridge edge, như thành phần `network: host` trên máy edge thật; kernel nghe `127.0.0.1:8443`, cert
`e2e-certs` có SAN `localhost` dùng được nguyên. Loại: thêm `--san` cho `e2e-certs` (sửa repo
robotics-backend cho một bài test).
