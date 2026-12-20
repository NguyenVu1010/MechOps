---
plan: slam-live-sim-e2e
milestone: M3
status: draft
created: 2026-12-20T05:45:43Z
covers: [SLM-01]
adr: [0031, 0032, 0034]
requirements:
  - ADR-0032 Môi trường ảo
  - ADR-0031 bước 5g
  - docs/product/05-test-catalog.md SLM-01
---

# slam-live-sim-e2e · plan — LÀM THẾ NÀO

## 1. Delta hợp đồng `specs/`
Không đổi. Bài test chỉ dùng API và topic đang có (agent spec 0.6.1, Coord API).

## 2. Mô hình và luồng

| "Máy" | Container | Chạy gì |
|---|---|---|
| Instance | compose `deploy/` của platform, dự án riêng | server, EMQX, Postgres, dashboard, Caddy |
| Điều phối | `rbe-service` + Postgres riêng | tin CA instance và `package-root.pem` (`--client-ca`, ADR-0034) |
| Robot | `docker:27.5-dind` + agent thật | `robot-bridge` do agent dựng; Gazebo dùng chung mạng của máy này |
| Edge | `docker:27.5-dind` + agent thật | `edge-bridge`, `slam`, `mapper` do agent dựng |
| Registry | `registry:2.8.3` | image gói của lượt chạy; hai daemon kéo từ đây theo digest |
| Trình duyệt | image có WebDriver, ghim digest | `fantoccini` điều khiển |

Robot và edge nằm chung một mạng, cùng `ROS_DOMAIN_ID` mặc định, như mạng LAN thật (SLM-33).

Các bước:
1. Dựng instance, điều phối, registry; build và đẩy image gói.
2. Bản sao manifest: điền digest, `licenseCheck: pass`, ký bằng khoá dùng một lần; nạp vào Kho.
3. Enroll hai agent bằng token thật; tạo nhóm robot.
4. Trên trình duyệt: đăng nhập, nhập `edgeEndpoint`, bật gói; mở trang bản đồ và để nguyên.
5. Đợi bốn thành phần chạy khoẻ; mở phiên qua `127.0.0.1:7400` trên máy edge.
6. Gazebo chạy lộ trình `warehouse_3laps` của `graph_slam`.
7. Đóng phiên; đợi hai bản đồ ở điều phối, ở platform, rồi trên trang đang mở.
8. Tính IoU giữa lưới 2D và các khối hộp trong `warehouse.sdf`.

Không có state machine mới.

## 3. Ma trận thất bại

| Hỏng ở đâu | Lúc nào | Hành vi mong đợi | Test ID |
|---|---|---|---|
| mất điện | robot hoặc edge | ngoài bài này | SLM-13 |
| mất mạng | robot đứt khỏi edge | ngoài bài này | SLM-05 |
| disk đầy | máy edge | ngoài bài này | OTA-16 |
| lệch giờ | Gazebo dùng giờ mô phỏng | `slam` chạy giờ thật, dữ liệu mang dấu giờ mô phỏng: phải đo trước ở T2; hỏng thì đóng dấu giờ thật ở node mô phỏng, không sửa gói | SLM-01 |
| cảm biến không tới SLAM | bước 6 | bài đỏ tại bước đó, kèm log từng thành phần | SLM-01 |
| Gazebo chậm hơn giờ thật | bước 6 | đợi "hết lộ trình" từ driver, không đợi số giây cố định | SLM-01 |

## 4. Chia tầng test
SLM-01 ở tầng E2E: một bài, chạy riêng (`E2E_SUITES=sim`), không nằm trong lượt mặc định vì cần nhiều
RAM. Mỗi bước 1–8 là một khẳng định có tên, để khi đỏ biết hỏng ở khâu nào.

IoU: so ô "có vật" của lưới trong vùng robot quét tới. Ngưỡng đo từ ba lượt ở T5, ghi vào testcases
trước khi khoá.

## 5. Đường ranh module
- `MechOps/e2e/sim/`: compose, image Gazebo, node odom bánh xe, script dựng hai máy.
- `MechOps/e2e/tests/`: bài Rust điều khiển toàn chuỗi; phép tính IoU là hàm thuần có test riêng.
- Không có mã sản phẩm mới. Phát hiện lỗi sản phẩm thì cấp test ID và sửa ở repo đội trước.
- `graph_slam` gắn chỉ đọc; file sinh ra (model robot) nằm trong volume của lượt chạy.

Image Gazebo theo `graph_slam/docker/sim.Dockerfile`, bỏ phần rviz và tay cầm.

## 6. Quyết định cần ADR
Không có. `fantoccini` đã duyệt ở ADR-0031; Gazebo, dind và registry chỉ nằm trong `e2e/`.

## 7. Rủi ro phải thử trước
1. Gazebo dựng được lidar trong container không có GPU, và chạy được bao nhanh.
2. RAM 9 GB: instance, hai daemon, SLAM (trần 4 GB), Gazebo và trình duyệt cùng lúc.
3. Dấu giờ mô phỏng so với giờ thật (mục 3).

4. Vị trí gắn lidar: `slam` không đọc `/tf_static` và gói không truyền thông số robot, nên SLAM coi lidar
   trùng gốc IMU và không dùng odom bánh xe (`config/default.yaml` của `graph_slam`). Bài này sinh robot
   mô phỏng bằng chính cấu hình mặc định đó. Robot thật gắn lidar lệch thì chưa được hỗ trợ: việc riêng,
   ghi trong nhật ký, không che bằng `OVERLAY` đặt tay ở bài test.

Các điểm 1–3 làm trước (T1–T3). Hỏng điểm nào thì sửa plan trước khi viết bài test.
