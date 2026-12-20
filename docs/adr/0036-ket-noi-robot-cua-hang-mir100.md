# ADR-0036: Kết nối robot của hãng: probe cho từng hãng, MiR100 là robot đầu tiên
- Status: accepted
- Date: 2026-12-20
- Covers: [PRB-07, PRB-08, PRB-09, PRB-10, PRB-11, PRB-12]

## Context

Founder chốt 2026-12-20: agent MechOps gắn vào **robot của hãng** và lấy dữ liệu qua API của robot đó.
Robot đầu tiên là **MiR100**. Trước ADR này, tài liệu ngầm coi robot chạy ROS 2 và cho ta cài phần mềm lên nó.

Những gì biết về MiR100, kèm mức tin cậy:

| Dữ kiện | Nguồn | Mức tin |
|---|---|---|
| REST `…/api/v2.0.0/`. `GET status` có `position{x,y,orientation}` (độ), `battery_percentage`, `map_id`, `state_id`, `mission_queue_id`, `mission_text`, `errors` | mã nguồn [1] | cao |
| `state_id`: 3 sẵn sàng, 4 tạm dừng, 5 đang chạy, 11 lái tay, 12 lỗi | [1] | cao |
| `PUT status` đổi `state_id` và xoá lỗi; `POST`/`DELETE mission_queue` giao và huỷ việc | [1] | cao |
| `GET maps` liệt kê bản đồ | [1] | cao |
| Trong `GET maps/{guid}`: tên trường ảnh, cách mã hoá, độ phân giải, gốc toạ độ | chưa thấy nguồn | **phải xem trên robot** |
| rosbridge (ROS 1) ở cổng 9090, có `f_scan`, `b_scan` (`LaserScan`, quét phẳng), `imu_data`, `odom`, `/map` | [2] | cao với bản phần mềm 2.8.3.1, 2.13.4.1, 2.13.5.3 |
| Tác giả [2] khuyên không lên phần mềm 3.0 vì có thể hỏng cầu nối | [2] | vừa |
| Đồng hồ trong robot lệch khoảng 1 giây mỗi ngày | [2] | vừa |
| MiR có bộ chuyển VDA 5050 (2025), bán qua nhà tích hợp được chứng nhận. Chưa rõ có hỗ trợ MiR100 | [3] | vừa |

[1] `open-rmf/fleet_adapter_mir` · [2] `DFKI-NI/mir_robot` · [3] blog của MiR.
[1] và [2] là mã của cộng đồng, không phải tài liệu của hãng. Ta chỉ đọc để hiểu API, không chép mã.

## Options đã cân nhắc

**Lấy dữ liệu bằng đường nào**
1. **REST của robot.** ← chọn. Là giao diện hãng công bố, đủ cho giám sát và có bản đồ.
2. rosbridge cổng 9090. Giàu dữ liệu hơn, nhưng là giao diện nội bộ, dễ hỏng khi hãng nâng phần mềm.
3. Bộ chuyển VDA 5050 của MiR. Đúng chuẩn, nhưng phải mua qua bên thứ ba và chưa rõ hỗ trợ MiR100. Vẫn giữ cho Phase 1.
4. Dùng thẳng `fleet_adapter_mir`. Có sẵn, nhưng kéo theo cả Open-RMF và ROS 2, và tự tạo nhiệm vụ trên robot.

**Đặt mã ở đâu**
1. **Một probe riêng cho mỗi hãng, nói Probe API v1.** ← chọn. Đúng ADR-0004; agent và server không biết hãng nào.
2. Viết thẳng vào agent. Mỗi hãng mới lại phải phát hành agent mới.
3. Server gọi thẳng robot. Server thường không cùng mạng với robot.

## Decision

### 1. `mir-probe`
- Tiến trình Rust ở `mechops-agent/probe/mir/`, gọi REST của robot và gửi `hello`/`data`/`event` cho agent.
- Dùng các crate đã chốt (`tokio`, `reqwest`, `serde`). Không thêm thư viện.
- Một probe phục vụ được nhiều MiR, mỗi robot là một `deviceId` (Mode B có sẵn).

### 2. Chạy ở đâu
- Agent và probe chạy trên **máy của ta**: hộp nhỏ gắn trên robot, hoặc máy tại xưởng cùng mạng. **Không cài gì vào máy tính của MiR.**
- Hệ quả: OTA chỉ cập nhật phần mềm trên máy của ta, không cập nhật phần mềm MiR.
- CPU, RAM, ổ đĩa agent báo là của máy đó. Dashboard phải ghi rõ để không hiểu nhầm là của robot.

### 3. Đợt đầu chỉ đọc
| MechOps | MiR |
|---|---|
| `amr.batteryPct` | `battery_percentage` |
| `amr.pose` | `position`, đổi độ sang radian; `frame` = `mir-<map_id>` |
| `amr.missionId` | `mission_queue_id` |
| `amr.missionState` | suy từ `state_id` |
| `event` | khi `errors` hoặc `state_id` đổi |

- `ts` là giờ của máy ta, vì đồng hồ MiR trôi.
- Không gọi được robot → báo mất kết nối, **không** gửi lại số cũ như số mới.
- Probe chỉ có hàm `GET`. Test kiểm rằng nó không bao giờ gửi `PUT`, `POST`, `DELETE`.

### 4. Bản đồ lấy từ robot
- Một gói ở mechops-packages dùng `maps-source@1` (ADR-0032) tải bản đồ của MiR và nạp vào robotics-backend.
  Không đi qua Probe API vì mỗi dòng tối đa 64 KB.
- Bản đồ và vị trí cùng `frame` `mir-<map_id>`, nên robot đổi bản đồ thì dashboard không vẽ nhầm chỗ.
- Chỉ bắt đầu khi đã thấy một phản hồi `GET maps/{guid}` thật.

### 5. Gói SLAM là tính năng tuỳ chọn
- Lidar MiR100 quét phẳng, còn `slam-mapping` cần đám mây điểm 3D. **Gói không dùng cho MiR100.**
- SLM-01 và thử nghiệm tự khám phá tạm hoãn, dành cho robot có lidar 3D và ROS 2. Mã giữ nguyên.

### 6. Robot khai nó làm được gì
- Dùng `capabilities` đã có trong `hello` và inventory. Dashboard ẩn tính năng robot không khai.
- MiR100 đợt đầu **không khai `coord`**, nên điều phối coi nó là vật cản (ADR-0020 luật 7).

### 7. Ra lệnh cho robot: ADR riêng, chưa làm
- Luật hiện có: probe phải dừng robot khi lease hết hạn. Probe chạy **ngoài** robot; mất Wi-Fi giữa hai máy thì
  lệnh dừng không tới, còn MiR vẫn đi hết nhiệm vụ đã nhận.
- Hướng xem xét: chỉ giao từng chặng ngắn nằm trọn trong đoạn đã được cấp, để robot tự dừng ở cuối chặng.
  Phải đo trên robot thật.
- Nếu xưởng đã dùng MiR Fleet, phải chọn **một** bên ra lệnh.

### 8. Bảo mật
- Tạo tài khoản riêng trên MiR với quyền thấp nhất đủ đọc. Không dùng tài khoản quản trị.
- Chuỗi đăng nhập của API có giá trị như mật khẩu: chỉ nằm trong file quyền 0600 trên máy của ta, không gửi
  lên server, không ghi log.
- Robot chỉ có HTTP thì mật khẩu đi không mã hoá: máy của ta phải ở mạng riêng với robot.

### Test ID

| ID | Tầng | Nội dung |
|---|---|---|
| PRB-07 | I | MiR giả trả `status` → pin, vị trí (radian), `frame` đúng trong telemetry |
| PRB-08 | I | Robot mất kết nối hoặc trả dữ liệu hỏng → báo mất kết nối, không phát số cũ; có lại thì tự phục hồi |
| PRB-09 | I | Lỗi và trạng thái đổi → đúng một event mỗi lần đổi |
| PRB-10 | I | Probe chỉ gửi `GET`; mật khẩu không có trong log, telemetry, event |
| PRB-11 | I | Một probe, hai MiR: dữ liệu không lẫn; một robot chết không ảnh hưởng robot kia |
| PRB-12 | H | MiR100 thật: pin và vị trí trên dashboard khớp màn hình của robot |

## Consequences

+ Thêm hãng mới là thêm một probe; agent, server và hợp đồng MQTT không đổi.
+ Đợt đầu không thể làm robot chuyển động ngoài ý muốn.
+ Không đụng phần mềm của hãng.
− Cần thêm một máy của ta cạnh robot.
− Chưa điều phối được MiR100 cho tới ADR ra lệnh.
− API có thể khác giữa các bản phần mềm MiR; phải ghi rõ bản nào đã thử.
