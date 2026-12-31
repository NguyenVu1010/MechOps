# ADR-0030: E2E ở repo chính — harness Rust điều phối tiến trình thật, làm hai bước (API trước, giao diện sau)
- Status: accepted
- Date: 2026-12-16
- Covers: [EXT-44, EXT-46]
- Liên quan: ADR-0019 (tách repo, E2E ở repo chính), ADR-0025 (gói tính năng), ADR-0028 (repo
  mechops-packages), ADR-0029 (kernel + gói, Q5 `--packages-file` cho dev và test)

## Context

EXT-44 là E2E đầu tiên của hệ. Nó cần năm mảnh ghép lại:
- kernel nhận gói;
- agent cài gói qua OTA;
- platform bật hoặc gỡ gói (deployment, sự kiện `package.enabled`/`package.disabled`);
- dashboard có Kho gói và form tự dựng;
- bộ khung E2E.

Ngày 2026-12-16 mới có hai mảnh đầu. Ngoài ra:
- `e2e/` chưa có test nào. README để dành quyết ngôn ngữ và cách dựng khi làm bài đầu.
- Không repo nào có gói mẫu thật. `mechops-packages` mới có khung.
- Không có robot sim nhẹ:
  - agent thật cần probe, mà probe chưa có;
  - sim ROS2/Gazebo quá nặng cho E2E;
  - robot giả chỉ nằm trong mã test robotics-backend.
- Robot vào sổ kernel bằng `--fleet-file`. Gói bật hay tắt theo `--packages-file`, kernel đọc lại theo
  chu kì (ADR-0029 Q5).

Founder chốt ngày 2026-12-16: chia hai bước, robot giả độc lập, gói mẫu ở `mechops-packages`, harness viết
bằng Rust.

## Options đã cân nhắc

### Q1. Làm một lượt hay hai bước

1. **Hai bước.** ← chọn
   - Bước 1: E2E qua API, không trình duyệt, không platform.
   - Bước 2: platform và dashboard có Kho gói, thêm công cụ điều khiển trình duyệt (ADR riêng).
2. **Một lượt.** Loại:
   - chạm ba repo cùng lúc;
   - chặn mọi kiểm tra đầu-cuối của bản 2 tới khi đội web xong Kho gói.

### Q2. Robot sim

1. **Robot giả độc lập.** ← chọn
   - Tách robot giả trong test robotics-backend (`fleet10::robot`) thành binary `sim-robot` của
     `rbe-testkit`.
   - Robot này tuân lease, epoch và seq, rồi gửi ack và progress qua MQTT.
2. **Agent thật cộng probe sim mới.** Loại ở bước 1:
   - agent thật cần platform để enroll;
   - đường điều phối của agent đã có test CRD ở repo agent canh.

   Agent thật vào E2E ở bước 2.

### Q3. Gói mẫu

1. **Ở `mechops-packages/packages/goi-mau`, viết bằng Rust.** ← chọn
   - Gói gọi Package API qua HTTPS với cert `pkg-goi-mau`, `O=<tenant>`.
   - Gói đăng ký loại task kèm form, claim task, xin chặng, báo xong.
   - Đúng ADR-0028: mã gói ngoài nằm ở `mechops-packages`.
2. **Ở `robotics-backend/examples`.** Loại: lệch ADR-0028, sau này phải chuyển.

### Q4. Ngôn ngữ harness

1. **Rust: crate `e2e/` ở repo chính.** ← chọn
   - Chỉ dùng crate đã có trong stack: tokio, reqwest với rustls, rumqttc, serde_json.
   - Không phụ thuộc đường dẫn cargo vào repo đội.
2. **Python.** Loại: cần thư viện MQTT và HTTP mTLS ngoài stack, và không dùng lại được gì của đội.
3. **Shell cộng curl.** Loại: không quan sát được MQTT, khó kiểm "không đâm".

### Q5. Harness lấy các thành phần ở đâu

1. **Harness chỉ điều phối tiến trình.** ← chọn
   - Harness nhận đường dẫn binary đã build qua biến môi trường: `rbe-service`, `it-certs`,
     `sim-robot` từ robotics-backend, và `goi-mau` từ mechops-packages.
   - Khi dev, binary build từ bản clone `../mechops-*`. Khi CI, build từ `repos/*` đang ghim.
   - Hạ tầng là EMQX và Postgres, dùng chung cấu hình `it` của robotics-backend.
2. **Image cho mọi thành phần, dựng bằng compose.** Để bước 2: robotics-backend chưa có image chạy
   thật, platform thì đã có compose.

## Decision

### Bước 1: EXT-46, E2E qua API

**Kịch bản**, kernel không khởi động lại suốt bài:
1. Harness bật `goi-mau` bằng cách ghi `--packages-file`.
2. Loại task của gói hiện trong `GET /task-types`, kèm form.
3. Harness tạo task qua Coord API bằng cert platform.
4. Gói mẫu claim task, xin chặng. Robot giả chạy xong và task thành `done`.
5. Giữa chừng, harness đổi chủ `traffic@1` từ `coord-traffic` sang `coord-traffic-b`.
   - Harness nghe lease trên MQTT và kiểm rằng hai robot không bao giờ cùng giữ một đoạn.
   - Robot chạy tiếp và về đích.
6. Gỡ gói thì loại task biến mất khỏi `GET /task-types`.

**Tracker:**
- EXT-46 vào catalog repo chính và `owned_tests`.
- EXT-44 cũng vào `owned_tests`, nhưng chỉ có test ở bước 2.

**Chạy:**
- `./mo e2e` ở repo chính.
- Trong lúc chưa có GitHub Actions, chạy native trong WSL.

### Bước 2: EXT-44, có giao diện

- Platform: Kho gói → Bật → deployment; phát `package.enabled`/`package.disabled`.
- Kernel nghe các sự kiện đó thay cho file.
- Dashboard: trang Kho gói, form tự dựng.
- Agent thật cùng một probe sim.
- Công cụ điều khiển trình duyệt (ADR riêng).
- EXT-46 giữ nguyên, làm bài nhanh chạy trước.

## Consequences

+ Có kiểm tra đầu-cuối cho bản 2 ngay, không chờ đội web.
+ Harness bước 1 dùng lại được cho bước 2: chỉ thêm tiến trình platform và dashboard.
+ `mechops-packages` có gói thật đầu tiên, chốt luôn stack Rust cho gói không dùng ROS.
− "Đổi gói giao thông" ở bước 1 là hai id của cùng một mã (`coord-traffic`, `coord-traffic-b`). Nó kiểm
  bàn giao epoch, chưa kiểm hai thuật toán khác nhau.
− Robot giả không phải agent thật. Đường agent → probe chưa nằm trong E2E tới bước 2.
− Repo chính phải ghim thêm submodule `repos/packages` khi gói mẫu có tag.
