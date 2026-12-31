---
plan: slam-live-sim-e2e
milestone: M3
status: answered
created: 2026-12-20T05:45:43Z
covers: [SLM-01]
adr: [0031, 0032, 0034]
requirements:
  - ADR-0032 Môi trường ảo
  - ADR-0031 bước 5g
  - docs/product/05-test-catalog.md SLM-01
answered: 2026-12-20T05:45:47Z
questions: 8
---

# slam-live-sim-e2e · clarify — CHƯA RÕ CÁI GÌ

> Founder uỷ quyền tự chọn phương án khuyến nghị; lý do ghi tại đây.

### 1. Hai "máy" (robot, edge) trên một máy dev tách nhau thế nào?
**Đáp:** Mỗi máy là một container `docker:dind` (đã có sẵn bản ghim), agent thật chạy cạnh daemon đó.
Thành phần gói khai `network: host` nên dùng mạng của máy mô phỏng, hai bên không tranh cổng. Loại: gắn
socket docker của máy dev cho cả hai agent (chung một daemon, trùng tên container, trùng cổng host).

### 2. Robot và edge cùng mạng LAN, cùng `ROS_DOMAIN_ID` 0, có thấy nhau thẳng qua DDS không?
**Đáp:** Phải kiểm trong bài, vì manifest không đặt domain nào. Thấy nhau thẳng thì dữ liệu vượt qua mTLS
của zenoh, và đó là lỗi sản phẩm thật chứ không phải của bài test: thêm test ID và sửa ở gói trước.
SLM-30 không bắt được vì đặt hai domain khác nhau bằng tay.

### 3. Gazebo chạy ở đâu?
**Đáp:** Trong một image riêng của E2E (nền `ros:jazzy-ros-base-noble` đã có, thêm `ros-gz`), dùng mạng của
máy robot, gắn `graph_slam` chỉ đọc. Loại: Gazebo native trong WSL (ADR-0032) — cảm biến phải vào mạng
của container robot, và CI không có bản native. Nếu image không dựng hình được thì quay lại native.

### 4. Nhiễu cảm biến?
**Đáp:** Dùng topic thô của Gazebo. Nhiễu trực tuyến của `graph_slam` là việc đo chất lượng SLAM, không
phải việc của bài này; odom bánh xe phải có, lấy từ khớp bánh như bridge của repo đó.

### 5. Ngưỡng IoU?
**Đáp:** Đo ba lượt rồi chốt ở plan, đặt thấp hơn lượt kém nhất một biên nhỏ, không hạ sau khi thấy đỏ.
So trên vùng robot quét tới, tường thật dày thêm một ô mỗi phía (lưới 5 cm). Chốt số trước khi khoá
testcases.

### 6. Trình duyệt?
**Đáp:** `fantoccini` như ADR-0031 đã duyệt. Cần một image có trình duyệt và WebDriver, ghim digest; chỉ
dùng trong `e2e/`.

### 7. RAM máy dev (WSL 9 GB)?
**Đáp:** Chạy một mình, không song song bài khác; mỗi service có `mem_limit`. Trình duyệt đóng trong lúc
SLAM chạy chỉ khi đo thấy thiếu. Thiếu nữa thì báo founder, không tự bỏ bước nào của chuỗi.

### 8. Gói chưa phát hành được (giấy phép `graph_slam` còn TODO)?
**Đáp:** Bài test tự điền digest của registry nội bộ và ký bằng khoá dùng một lần của lượt chạy, với
`licenseCheck: pass` chỉ trong bản sao đó. Manifest trong repo vẫn `fail` và vẫn chặn phát hành.
