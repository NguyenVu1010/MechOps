---
plan: explore-e2e
milestone: M3
status: locked
created: 2026-12-22T07:13:25Z
contract: []
supersedes: []
branch: feat/slam-e2e
reviewed: 2026-12-23T06:38:24Z
reviewed_why: "Không bị vượt: 6/6 task, 3/3 test ID (EXP-01, EXP-02, AMP-05) xanh ngay trong plan này, E2E lượt 36. Plan đóng khi founder mở PR feat/slam-e2e và merge; nhánh đã push, chưa PR theo quyết định 'Push ngay' (không PR, không merge)."
closed:
closed_as:
why_closed:
covers: [EXP-01, EXP-02, AMP-05]
adr: [0037, 0038]
requirements:
  - "Mục tiêu founder 2026-12-22 (/goal): 3 robot quét map mới bằng SLAM, dashboard thấy bản đồ và vị trí liên tục, bản đồ lưu database, Settings bật lại bất cứ lúc nào"
  - ADR-0037 (EXP-01, EXP-02, AMP-05), ADR-0038
locked: 2026-12-22T07:14:59Z
---

# explore-e2e · spec — CÁI GÌ

## Hành vi mong đợi

Một lượt E2E dựng các thành phần thật của bốn repo đội cạnh 3 robot TurtleBot3 mô phỏng, rồi đi đúng đường
người dùng đi trên dashboard:

1. **EXP-01.** Admin gọi API platform mà nút "Bắt đầu quét" gọi (`POST /v1/scans`, 3 robot kèm vị trí xuất
   phát theo hệ toạ độ của nơi đó). Lệnh đi platform → robotics-backend → agent → `ros2-probe` → `explore_lite`
   của từng robot. Ba robot tự khám phá tới khi không còn biên (hoặc hết hạn), admin gọi "Kết thúc quét".
   Phiên thành `done`; robotics-backend có `{mapId}` version 1 dạng `ros-occupancy`; platform có bản sao.
   Lưới phủ ≥ 85 % ô trống đi tới được của bản đồ thật; tường lệch ≤ 0,15 m.
2. **EXP-02.** Trong lúc quét, luồng SSE mà dashboard đọc (`GET /v1/stream`) có sự kiện `scan` loại `preview`,
   hai ảnh liên tiếp cách nhau ≤ 10 s; sự kiện `pose` của cả 3 robot cách nhau ≤ 2 s, `frame` trùng frame của
   phiên, lệch ≤ 0,3 m so với vị trí thật trong Gazebo; ảnh xem trước không tạo phiên bản bản đồ.
3. **AMP-05.** Quét bản đồ thứ hai (mapId khác), rồi gọi API mà nút "Dùng bản đồ này" trong Settings gọi
   (`PUT /v1/active-map`) với bản đầu. Platform và robotics-backend ghi bản đang dùng là bản đầu; cả 3 robot
   báo nạp xong (`active-map-robot` `result=done`), định vị bằng AMCL trên bản đầu, vị trí lệch ≤ 0,3 m;
   khởi động lại platform vẫn giữ bản đầu.

Chạy bằng `./mo e2e` (suite `explore`), kết quả vào tracker như các suite E2E khác.

## Ngoài scope

- Trình duyệt và React: test gọi đúng API và đọc đúng SSE mà dashboard dùng; bấm nút thật thuộc EXT-44
  (ADR-0030 bước 2).
- Triển khai gói qua platform (manifest ký, agent edge có docker): gói `explore-maps` chạy thẳng bằng cert
  gói của lượt chạy, robotics-backend đọc danh sách gói từ file.
- robotics-backend đọc robot từ platform (chỗ đứt 6): E2E ghi fleet file khớp deviceId probe khai.
- Robot 3D (RTAB-Map) và robot thật.
- Đo tài nguyên: đã đo ở ADR-0037.

## Nguồn yêu cầu

ADR-0037 (Decision 1–7, Consequences: "Đo bằng EXP-01 so với bản đồ thật của thế giới mô phỏng"),
ADR-0038, catalog EXP-01, EXP-02, AMP-05.
