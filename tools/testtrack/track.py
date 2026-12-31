#!/usr/bin/env python3
"""
track.py — MechOps test tracker.
Nguồn sự thật: docs/test-status.json. Render: docs/test-status.md.
KHÔNG sửa tay 2 file đó — mọi thay đổi đi qua script này kèm evidence.

Cách dùng:
  go test -json ./... | python3 tools/testtrack/track.py --go-json -
  python3 tools/testtrack/track.py --go-json out.jsonl
  python3 tools/testtrack/track.py --hw OTA-04 --result pass --evidence docs/evidence/hw/OTA-04_2026-07-09.md
  python3 tools/testtrack/track.py --render          # chỉ render lại md từ json
"""
import argparse, json, os, re, subprocess, sys
from datetime import datetime, timezone

ROOT = subprocess.run(["git", "rev-parse", "--show-toplevel"],
                      capture_output=True, text=True).stdout.strip() or "."
STATUS_JSON = os.path.join(ROOT, "docs", "test-status.json")
STATUS_MD = os.path.join(ROOT, "docs", "test-status.md")
EVIDENCE_DIR = os.path.join(ROOT, "docs", "evidence", "ci")


# Catalog: ID -> (tier, mô tả ngắn). Đồng bộ với docs/05-test-catalog.md.
CATALOG = {
  # A. Provisioning
  "PRV-01": ("I", "Enroll token hợp lệ"), "PRV-02": ("I", "Token đã dùng/hết hạn"),
  "PRV-03": ("I", "Cert tự gia hạn <30 ngày"), "PRV-04": ("I", "Cert hết hạn hoàn toàn"),
  "PRV-05": ("H", "Enroll Jetson+Pi <5 phút"), "PRV-06": ("I", "Enroll lại sau hết hạn → lấy lại device"),
  # B. ACL
  "ACL-01": ("I", "Agent A publish topic B → từ chối"), "ACL-02": ("I", "Subscribe wildcard bị giới hạn"),
  "ACL-03": ("I", "Không cert → chặn tầng TLS"), "ACL-04": ("I", "Payload >64KB bị từ chối"),
  # C. Telemetry
  "TEL-01": ("U", "Test vectors validate đúng"), "TEL-02": ("I", "24h không leak, seq liền"),
  "TEL-03": ("I", "LWT khi rút mạng"), "TEL-04": ("I", "Replay đúng seq/ts sau reconnect"),
  "TEL-05": ("I", "Buffer 24h+ downsample"), "TEL-06": ("I", "Clock skew >30s có event"),
  "TEL-07": ("H", "Field lạ không gây lỗi"),
  # D. Probe API
  "PRB-01": ("U", "apiVersion sai → từ chối sạch"), "PRB-02": ("I", "AMR profile lên dashboard"),
  "PRB-03": ("I", "Probe chết → degraded, agent sống"), "PRB-04": ("I", "Probe restart không nhân đôi"),
  "PRB-05": ("I", "2 probe Mode B hợp nhất inventory"), "PRB-06": ("H", "Kill node ROS thật → alarm ≤10s"),
  "PRB-07": ("I", "mir-probe: pin, vị trí, frame đúng"), "PRB-08": ("I", "MiR mất kết nối → không phát số cũ"),
  "PRB-09": ("I", "MiR đổi trạng thái → một event"), "PRB-10": ("I", "mir-probe chỉ GET, không lộ mật khẩu"),
  "PRB-11": ("I", "Một mir-probe, hai MiR không lẫn"), "PRB-12": ("H", "MiR100 thật khớp dashboard"),
  "PRB-13": ("U", "mir-maps: bản đồ MiR → ros-occupancy"), "PRB-14": ("U", "mir-maps: bản đồ hỏng → lỗi, không nạp"),
  "PRB-15": ("U", "mir-maps: đồng bộ, chỉ GET, không nạp lặp"), "PRB-16": ("H", "Bản đồ MiR100 thật khớp vị trí robot"),
  "PRB-17": ("I", "mir-probe: map_id lạ → pose không frame, một cảnh báo"),
  "PRB-18": ("U", "mir-maps: cấu hình màu điểm ảnh, góc gốc, đơn vị góc"),
  "PRB-19": ("U", "mir-maps: lệnh kiểm tra vẽ chấm robot lên bản đồ"),
  "DSH-01": ("I", "Đăng nhập + RBAC admin/viewer"), "DSH-02": ("I", "Trạng thái realtime qua SSE"),
  "DSH-03": ("I", "Telemetry theo khoảng cho biểu đồ"), "DSH-04": ("I", "Dashboard cùng origin, cookie + SSE proxy"),
  "RBT-01": ("I", "Enroll token gắn nhóm/model mặc định"), "RBT-02": ("I", "Sửa robot + RBAC + audit"),
  "RBT-03": ("I", "Gỡ robot → thu hồi cert"), "RBT-04": ("I", "Bỏ qua device của gateway"),
  "RBT-05": ("I", "Gỡ đồng thời → agent vẫn bị thu hồi"),
  "RBT-06": ("I", "Robot đã gỡ enroll lại → device hiện lại"),
  # O. Coord (ADR-0020 kênh C)
  "CRD-01": ("I", "Lease hết hạn → hold, không cần mạng"), "CRD-02": ("I", "Epoch cũ bị từ chối, bền qua restart"),
  "CRD-03": ("I", "Lease trùng id/seq cũ xử lý một lần"), "CRD-04": ("I", "Không năng lực coord/probe chết → từ chối"),
  "CRD-05": ("I", "Có mạng lại không tự chạy tiếp"), "CRD-06": ("I", "Tiến độ coord từ probe lên MQTT"),
  "MAP-01": ("I", "Tải bản đồ ROS pgm+yaml"), "MAP-02": ("I", "Pose realtime qua SSE theo tenant"),
  "MAP-03": ("I", "Tải model URDF zip an toàn"), "MAP-04": ("I", "Sai frame → không vẽ, cảnh báo"),
  "MAP-05": ("H", "200 robot 3D ≥30 fps"),
  "MAP-11": ("I", "map.published → platform kéo theo digest"), "MAP-12": ("I", "Hụt seq luồng coord → tải lại ảnh bản đồ"),
  "MAP-13": ("I", "Mesh glb căn frame với lưới 2D"), "MAP-14": ("I", "Đã khai maps → khoá tải bản đồ tay"),
  "MAP-15": ("I", "Bản đồ cách ly tenant"),
  "MAP-16": ("U", "dashboard: số đo bản đồ hiển thị gọn"),
  "MAP-17": ("U", "dashboard: tường 3D gộp khối liền nhau"),
  # E. OTA
  "OTA-01": ("I", "Deploy pass toàn state machine"), "OTA-02": ("I", "Health fail → tự rollback"),
  "OTA-03": ("I", "Crash-loop → tự rollback"), "OTA-04": ("H", "Rút điện giữa DOWNLOADING"),
  "OTA-05": ("H", "Rút điện giữa SWITCHING"), "OTA-06": ("I", "Rút mạng giữa download"),
  "OTA-07": ("I", "Digest sai → không start"), "OTA-08": ("I", "Lệnh quá hạn → rejected"),
  "OTA-09": ("I", "Staged rollout dừng khi wave fail"), "OTA-10": ("I", "Deploy chồng → từ chối"),
  "OTA-11": ("H", "Disk đầy → fail sạch"), "OTA-12": ("H", "Ma trận Jetson+Pi đủ OTA-01→05"),
  "OTA-13": ("I", "Thiếu/sai chữ ký cosign → không start"), "OTA-14": ("I", "kill -9 giữa các pha → bản cũ chạy"),
  "OTA-15": ("I", "Docker daemon chết giữa health → rollback khi lên"), "OTA-16": ("I", "Đĩa đầy giả lập → fail sạch"),
  "OTA-17": ("I", "Rollback thủ công một lệnh"),
  "OTA-18": ("I", "Rollback thủ công sau replaces → gói bị thay chạy lại"),
  "OTA-19": ("U", "Bản build mặc định không có công tắc hw-fault"),
  "OTA-20": ("I", "Deployment kẹt không chặn deployment mới"),
  "OTA-21": ("I", "Dashboard hiện trạng thái wave của deployment"),
  "CFG-01": ("I", "Desired → reported cùng version"), "CFG-02": ("I", "Offline chỉ nhận bản mới nhất"),
  "CFG-03": ("I", "Sai schema → 400, không publish"), "CFG-04": ("I", "Áp lỗi → hiện lệch + lỗi"),
  "PKG-01": ("I", "Webhook provider ký HMAC"), "PKG-02": ("I", "Provider timeout → wave dừng"),
  "PKG-03": ("I", "Secret provider không lộ"), "PKG-04": ("I", "Chặn URL provider nội bộ"),
  # P. Điều phối — robotics-backend (ADR-0020, ADR-0024, RBE-0001)
  "SVC-01": ("U", "Test vector api/ qua kiểu typify"), "SVC-02": ("I", "Thiếu cert/sai CN → từ chối"),
  "SVC-03": ("I", "status retained online + LWT offline"), "SVC-04": ("U", "ttl ngoài 500–5000 → không khởi động"),
  "SVC-07": ("I", "--client-ca gộp CA gói gốc → nhận cert gói 3 tầng"),
  "LDR-01": ("I", "Hai instance → một chỉ huy, epoch +1"), "LDR-02": ("I", "Mất PG → ngừng lease ≤ ttl/2"),
  "LDR-03": ("I", "Instance dự phòng không phát lease"),
  "EVB-01": ("I", "seq liên tục qua đổi chỉ huy"), "EVB-02": ("I", "Broker mất 10 s → phát lại đúng thứ tự"),
  "EVB-03": ("I", "Snapshot trả seq watermark khớp outbox"), "EVB-04": ("I", "Sự kiện quá cỡ → append từ chối, rollback"),
  "TAK-01": ("I", "Idempotency-Key trùng → kết quả cũ/409"), "TAK-02": ("I", "Thiếu Idempotency-Key/If-Match → 428"),
  "TAK-03": ("I", "Cancel version cũ/task xong → 412/409"), "TAK-04": ("U", "Chuyển trạng thái task sai bị từ chối"),
  "TAK-05": ("I", "params sai schema → 400 chỉ rõ field"), "TAK-06": ("I", "Thêm task-type chỉ bằng cấu hình"),
  "TAK-07": ("I", "Tenant lạ/khác → 404 không lộ tồn tại"), "TAK-08": ("I", "Body > 64 KB → 413"),
  "CMP-01": ("I", "Bản đồ trùng nội dung → cùng digest"), "CMP-02": ("I", "Tải theo uri khớp sha256"),
  "CMP-03": ("I", "Version mới có sự kiện, bản cũ không đổi"),
  "CMP-04": ("I", "Bản đồ tenant khác / không có → cùng 404"),
  "CMP-05": ("I", "Nạp bản đồ sai → từ chối, không ghi gì"),
  "CMP-06": ("I", "Bản đồ kèm graph.json, tải theo graph.uri"),
  "CMP-07": ("I", "Gói mapping nạp bản đồ qua Package API"), "CMP-08": ("I", "Nạp đồng thời cùng mapId → version liên tiếp"),
  "FLT-01": ("I", "Không coord → vật cản, không lease"), "FLT-02": ("I", "Device gỡ/thu hồi → nhả lease, giữ đoạn"), "FLT-03": ("I", "File sổ robot hỏng → giữ sổ cũ"), "FLT-04": ("I", "Device lạ → bỏ qua"), "FLT-05": ("I", "Fencing khi ghi sổ robot"), "FLT-06": ("I", "File thiếu tenant giữ sổ cũ"),
  "TRF-01": ("U", "Cùng đoạn đồng thời → một được cấp"), "TRF-02": ("I", "Ngã tư 100 ms + tin trùng → một grant"),
  "TRF-03": ("U", "Robot unreachable vẫn chặn đoạn"),
  "TRF-04": ("U", "graph.json sai ngữ nghĩa → từ chối, chỉ rõ phần tử"),
  "TRF-05": ("I", "File vật cản tĩnh áp theo digest, hỏng giữ bản cũ"),
  "TRF-06": ("I", "traffic clear gỡ đặt chỗ, chỉ huy đọc lại"), "TRF-07": ("I", "requestId quá hạn giữ → dọn"), "TRF-08": ("I", "traffic clear kiểm tham số"),
  "LSE-01": ("I", "Grant: expiry, không retained, epoch/seq/id"), "LSE-02": ("I", "Gia hạn trước ttl/2"),
  "LSE-03": ("I", "Ack rejected → không gửi lại mù quáng"), "LSE-04": ("I", "Mất progress → unreachable, ngừng gia hạn"),
  "LSE-05": ("I", "Có mạng lại → chỉ grant mới"),
  "LSE-06": ("I", "Unreachable gỡ tuyến → plan không giữ lease cũ"),
  "LSE-07": ("I", "Holding không thử đặt chỗ mỗi progress; nhả → cấp ngay"), "LSE-08": ("I", "Robot báo lại thì nhả các đoạn không đứng trên"), "LSE-09": ("I", "Robot chờ đặt chỗ đầu có kế hoạch holding"), "LSE-10": ("I", "Nhả từ ngoài đánh thức robot chờ"), "LSE-11": ("I", "Robot có lại giữ đoạn đang đứng"), "LSE-12": ("I", "Robot đỗ ở đích giữ đoạn đang đứng"), "LSE-13": ("I", "Đoạn đang đứng giữ tới khi sang cửa sổ mới"), "LSE-14": ("I", "Robot holding giữ đoạn đang đứng"), "LSE-15": ("I", "Gỡ kẹt hai robot chờ nhau bằng đường vòng"), "LSE-16": ("I", "Robot rảnh chưa từng có tuyến giữ đoạn đang đứng"),
  "LSE-17": ("I", "Huỷ task → đoạn đang đứng không lúc nào trống"),
  "LSE-18": ("I", "Kho lỗi lúc hết tuyến → không nhả đoạn có xe"),
  "ALC-01": ("I", "Task mới → robot rảnh gần nhất"), "ALC-02": ("I", "Không robot rảnh → task pending"),
  "ALC-03": ("I", "Robot được giao rớt mạng → failed/giao lại"),
  "ALC-04": ("I", "Đi hết tuyến → running → done, nhận task kế"), "ALC-05": ("I", "Huỷ task đang chạy → release lease"),
  "ALC-06": ("I", "Kill -9 sau assigned → không phân công lần hai"), "ALC-07": ("I", "Điểm lạ / không đường → từ chối lúc tạo"), "ALC-08": ("I", "Bản đồ chưa nạp → tạo task, thử nạp lại có nhịp"),
  "ALC-09": ("I", "Kho lỗi lúc ghi done → không kẹt running"),
  "ALC-10": ("I", "Kho lỗi lúc ghi failed → không thành done"),
  "PLN-01": ("I", "Gia hạn không phát sự kiện plan"), "PLN-02": ("I", "Kế hoạch robot hiện đoạn bị chặn"), "PLN-03": ("I", "Kế hoạch hiện đoạn giữ thêm khi leased"), "PRF-01": ("I", "200 robot × 10 Hz p99 < 200 ms"),
  # Q. Điều phối E2E (ADR-0020, 10 kịch bản)
  "COE-01": ("I", "Backend chết → robot dừng ≤ ttl"), "COE-02": ("I", "Hai instance → chỉ theo epoch cao nhất"),
  "COE-03": ("I", "Ngã tư: đúng một robot được cấp"), "COE-04": ("I", "Rớt mạng 30 s → dừng, không tự chạy lại"),
  "COE-05": ("I", "Hủy lúc đang giao → cancelled"), "COE-06": ("I", "Agent N-1 bị coi là vật cản"),
  "COE-07": ("I", "Thêm loại task, không commit platform"), "COE-08": ("I", "Platform restart → bắt hụt seq, tải lại"),
  "COE-09": ("I", "E-stop ≤ 1 s không qua backend"), "COE-10": ("I", "Tải 200 robot × 10 Hz p99 < 200 ms"),
  # R. Gói tính năng (ADR-0025)
  "APP-01": ("I", "Manifest gói sai → không vào Kho"), "APP-02": ("I", "Robot thiếu requires bị loại khỏi đích"),
  "APP-03": ("I", "Xung đột topic → không cho bật"), "APP-04": ("I", "Đổi chế độ, gói lỗi → rollback"),
  "APP-05": ("I", "Robot giữ task → chặn đổi chế độ"), "APP-06": ("I", "Gói fleet trên edge: cert + ACL riêng"),
  "APP-07": ("I", "Gỡ gói đang được cần → chặn"), "APP-08": ("I", "slam-2d → bản đồ vào backend + 3D"),
  "APP-09": ("I", "Gói nhiều container, giới hạn tài nguyên, rollback cả gói"), "APP-10": ("I", "inventory kind edge, chạy gói không cần probe"),
  "APP-11": ("I", "replaces: gói mới lỗi → gói cũ chạy lại"),
  "APP-12": ("I", "Agent xin hộ cert gói, gắn chỉ đọc vào container"),
  "APP-13": ("I", "Platform chỉ ký cert gói cho agent là đích deployment"),
  "APP-14": ("I", "Bật gói exclusive thứ hai = thay thế, seq liên tiếp"),
  "APP-15": ("U", "Manifest OTA mang đủ cấu hình thành phần của gói"),
  "APP-16": ("U", "Agent thêm MECHOPS_DEVICE_ID vào container"), "APP-17": ("U", "Cert gói ký bằng CA trung gian theo tenant"), "APP-18": ("U", "Agent gắn tenant-ca.pem cho container gói"), "APP-19": ("U", "Chỗ giữ ${config.…}/${tenant}/${backend.url} trong env"), "APP-20": ("U", "Bật gói kèm config kiểm theo schema"), "APP-21": ("I", "Cấu hình gói còn sau đổi chế độ/bị thay/gỡ rồi bật lại"), "APP-22": ("U", "init-ca bị ngắt giữa chừng → chạy lại tự phục hồi"),
  "APP-23": ("I", "Form cấu hình gói dựng từ khối config của manifest"),
  # S. Sự kiện device của platform (ADR-0024, WEB-0005)
  "PEV-01": ("I", "1000 thay đổi + restart → seq liền"), "PEV-02": ("I", "Broker mất 10s → phát lại đủ, đúng thứ tự"),
  "PEV-03": ("I", "Ảnh + sự kiện sau watermark = trạng thái thật"), "PEV-04": ("I", "Cert service ngoài quyền → bị ngắt"),
  "PEV-05": ("I", "Ảnh chỉ của tenant mình; CN lạ/thu hồi → 403"), "PEV-06": ("I", "Hai instance service cùng nhận một dãy seq"),
  "PEV-07": ("I", "Thu hồi service đang nối → ngắt, renew 403"), "PEV-08": ("I", "Sự kiện >65KB → từ chối, không tốn seq"),
  "PEV-09": ("I", "capabilities từ inventory → lưu, ảnh, sự kiện khi đổi"),
  # T. Robotics-backend bản 2: kernel + gói (ADR-0029)
  "EXT-01": ("I", "Gói đăng ký → interface, loại task hiện ngay"), "EXT-02": ("I", "Cert không phải pkg-* → 403"), "EXT-03": ("I", "pkg-a đăng ký cho b → 403"),
  "EXT-04": ("I", "Gói chưa bật → 403 package_not_enabled"), "EXT-05": ("I", "Interface ngoài provides → 403"), "EXT-06": ("I", "Interface sai major → 409, không đăng ký gì"),
  "EXT-07": ("I", "Tên loại task sai tiền tố/trùng → 400/409"), "EXT-08": ("I", "Đăng ký nguyên khối: một lỗi → không gì"), "EXT-09": ("I", "Đăng ký lại y hệt idempotent"),
  "EXT-10": ("I", "Đổi schema: task cũ giữ phiên bản cũ"), "EXT-11": ("I", "Bỏ loại task: pending → failed type_removed"), "EXT-12": ("I", "Slot traffic đã có chủ → 409 slot_taken"),
  "EXT-13": ("I", "Đổi gói giao thông khi robot chạy, không cấp trùng"), "EXT-14": ("I", "Chủ traffic epoch cũ bị bỏ qua"), "EXT-15": ("I", "Chủ traffic chết → robot dừng ở cuối đoạn đã cấp"),
  "EXT-16": ("I", "Chủ traffic lên lại → đọc trạng thái, không đâm"), "EXT-17": ("I", "Thiếu allocation → task pending capability_missing"), "EXT-18": ("I", "Thiếu traffic → 503, kernel vẫn phục vụ"),
  "EXT-19": ("I", "Mất heartbeat → available false, 503"), "EXT-20": ("I", "Handler chết quá ân hạn → failed handler_gone"), "EXT-21": ("I", "Gói sống lại trong ân hạn giữ claim"),
  "EXT-22": ("I", "Gỡ gói → như chết, ngay lập tức"), "EXT-23": ("I", "Ranh giới TTL không nhấp nháy"), "EXT-24": ("I", "Hai bản sao claim → một thắng"),
  "EXT-25": ("I", "Claim loại không phải của mình → 403"), "EXT-26": ("I", "Chuyển trạng thái sai → 409"), "EXT-27": ("I", "Huỷ khi handler chạy → task_cancelled"),
  "EXT-28": ("I", "Transition idempotencyKey"), "EXT-29": ("I", "Đổi lãnh đạo kernel giữa claim, epoch cũ bị từ chối"), "EXT-30": ("I", "Giữ robot của handler khác → 409"),
  "EXT-31": ("I", "Chặng cho robot không giữ → 403"), "EXT-32": ("I", "Chặng không có đường → 422"), "EXT-33": ("I", "Robot rớt giữa chặng → leg.failed"),
  "EXT-34": ("I", "Thay gói tính tuyến, kernel giữ digest"), "EXT-35": ("I", "Thay gói phân công, kernel giữ digest"), "EXT-36": ("I", "Giữ đoạn trống → granted, không lease"),
  "EXT-37": ("I", "Giữ đoạn có robot → pending"), "EXT-38": ("I", "Giữ tài nguyên chưa khai → 403"), "EXT-39": ("I", "Hold hết TTL tự nhả"),
  "EXT-40": ("I", "Giữ bộ đoạn nguyên khối, không vòng chờ"), "EXT-41": ("I", "Giữ segment không có traffic → 503"), "EXT-42": ("I", "Kernel không phụ thuộc crate điều phối"),
  "EXT-43": ("I", "Nhóm P xanh trên kernel + gói mặc định"), "EXT-44": ("I", "E2E bật/đổi/gỡ gói từ giao diện"), "EXT-45": ("I", "Cách ly tenant giữa các gói"), "EXT-46": ("I", "E2E bật/đổi/gỡ gói qua API"), "EXT-47": ("I", "Kernel nhận danh sách gói từ kênh B platform"),
  # U. Pipeline bản đồ SLAM (ADR-0032)
  "SLM-01": ("I", "Một robot quét → 2D + glb lên giao diện"), "SLM-02": ("I", "Ba robot một môi trường → một bản đồ ghép"),
  "SLM-03": ("I", "Quét thêm vào bản đồ cũ → version mới"), "SLM-04": ("I", "Không vùng chồng → no_overlap, giữ bản cũ"),
  "SLM-05": ("I", "Đứt mạng robot-edge giữa phiên"), "SLM-06": ("I", "Zenoh từ chối tenant khác, cert sai"),
  "SLM-07": ("I", "Tắt gói giữa phiên → huỷ, bridge dừng"), "SLM-08": ("I", "Phiên thứ hai cùng mapId → session_busy"),
  "SLM-09": ("I", "Dữ liệu suy biến → insufficient_data"), "SLM-10": ("I", "Pose realtime ≤3s, lệch ≤0,5 m"),
  "SLM-11": ("I", "Băng thông, ba robot theo kịp thời gian thực"), "SLM-12": ("I", "Mesh quá cỡ → giảm hoặc chỉ nạp 2D"),
  "SLM-13": ("I", "Edge chết giữa phiên → lỗi sạch, mở lại được"),
  "SLM-14": ("U", "Bộ xuất: lưới 2D ros-occupancy, cùng digest"), "SLM-15": ("U", "Bộ xuất: mesh glb Poisson ≤ trần tam giác"),
  "SLM-16": ("U", "Mesh quá trần cỡ → chỉ 2D, mesh_too_large"), "SLM-17": ("U", "Ghép FGR+ICP hai đám mây chồng nhau"),
  "SLM-18": ("U", "Không chồng lấn → no_overlap, không ghi file"), "SLM-19": ("U", "Quá ít dữ liệu → insufficient_data"),
  "SLM-20": ("U", "Bộ nạp maps-source@1 qua mTLS cert gói"), "SLM-21": ("U", "Bộ nạp: 4xx không thử lại, 5xx thử có hạn, log sạch"),
  "SLM-22": ("U", "Manifest slam-mapping + kiểm giấy phép chặn phát hành"), "SLM-23": ("I", "Contract test image graph_slam trên bag"),
  "SLM-24": ("U", "Đóng phiên: lưu, xuất, nạp; lỗi thì failed"), "SLM-25": ("U", "Khởi động lại khi còn phiên: failed component_restarted"),
  "SLM-26": ("U", "Huỷ phiên hoặc SIGTERM: cancelled, không xuất"), "SLM-27": ("U", "Kho merged.pcd theo version, làm previous lần sau"),
  "SLM-28": ("U", "Khởi động bridge zenoh theo vai, namespace deviceId, cert agent gắn"), "SLM-29": ("I", "Cặp bridge zenoh mTLS chỉ chở topic allowlist dưới namespace"), "SLM-30": ("I", "Bag → bridge → phiên quét → mapper → robotics-backend thật: 2D + glb version 1"), "SLM-31": ("I", "slam và mapper ghi chung volume data (bug quyền ghi)"), "SLM-32": ("U", "mapper nhận cấu hình gói theo tenant qua env SLAM_MAPPING_CONFIG_JSON"),
  "SLM-33": ("I", "Cùng LAN cùng domain: dữ liệu robot không đi vòng qua mTLS"), "SLM-34": ("U", "slam: vị trí lidar từ /tf_static từng robot"),
  # V. Khám phá nhiều robot, bản đồ đang dùng (ADR-0037)
  "EXP-01": ("I", "E2E: 3 robot tự khám phá, bản đồ lưu và có bản sao"), "EXP-02": ("I", "E2E: xem trước ≤10 s, vị trí ≤2 s cùng frame"), "EXP-16": ("I", "E2E: phiên quét thứ hai, vị trí ≤0,3 m suốt phiên"),
  "EXP-03": ("I", "rbe: API phiên quét, một phiên mở mỗi tenant"), "EXP-04": ("I", "rbe: coord/scan start/stop có ack, gửi lại"),
  "EXP-05": ("U", "agent: chuyển coord/scan, coord/map cho probe"), "EXP-06": ("U", "probe ros2: pose frame mapId, bật/tắt khám phá"),
  "EXP-07": ("U", "explore-maps: xem trước 5 s, nạp bản cuối"), "EXP-08": ("I", "rbe: ảnh xem trước chỉ giữ bản mới nhất"),
  "EXP-09": ("U", "platform: API phiên quét admin, event lên SSE"), "EXP-10": ("U", "dashboard: nút quét, ảnh xem trước"), "EXP-11": ("U", "probe ros2: scan start khi đang định vị → tắt AMCL, SLAM mới"), "EXP-12": ("I", "probe/ros2 với ROS 2 Jazzy thật (ros2-client)"), "EXP-14": ("U", "dashboard: khung nhìn ảnh xem trước khi quét"), "EXP-15": ("U", "dashboard: /map lúc quét không hiện 'chưa có bản đồ'"), "EXP-13": ("U", "explore-maps: phân công frontier cho từng robot"),
  "AMP-01": ("I", "rbe: bản đồ đang dùng, map.activated"), "AMP-02": ("U", "Settings: Dùng bản đồ này, /map mở bản đang dùng"),
  "AMP-03": ("I", "rbe: coord/map khi đổi và khi robot nối lại"), "AMP-04": ("U", "probe ros2: đổi sang AMCL khi digest khớp"),
  "AMP-05": ("I", "E2E: bật lại bản đồ cũ, 3 robot định vị đúng"),
  "AMP-06": ("I", "Gói đọc và tải file bản đồ đang dùng"),
  "AMP-07": ("U", "explore-maps phát bản đồ đang dùng lên ROS"),
  "AMP-08": ("U", "probe ros2: không gọi AMCL cập nhật không chuyển động; không báo pose khi nạp bản đồ"),
  # F. Alert
  "ALT-01": ("I", "Offline → notify ≤60s"), "ALT-02": ("I", "Raised/cleared không spam"),
  "ALT-03": ("I", "50 robot offline → gộp tin"), "ALT-04": ("I", "Webhook chết → retry giới hạn"),
  # G. Terminal
  "TRM-01": ("I", "PTY + audit log đầy đủ"), "TRM-02": ("I", "Viewer bị chặn terminal"),
  "TRM-03": ("I", "Rớt mạng → phiên đóng sạch"), "TRM-04": ("I", "Log tail tự tắt theo TTL"),
  # H. White-label & Installer
  "WLB-01": ("I", "Theming không cần rebuild"), "INS-01": ("H", "Người ngoài cài <30 phút"),
  "INS-02": ("I", "install.sh idempotent"), "INS-03": ("I", "Backup/restore Postgres"), "INS-04": ("I", "Sao lưu/khôi phục giữ CA gói gốc"),
  # I. Load
  "LOD-01": ("I", "50 agent 72h không mất QoS1"), "LOD-02": ("I", "Bão reconnect có backpressure"),
  "LOD-03": ("H", "30 ngày fleet thật, 0 brick"),
}

# Tiền tố ID lấy từ CATALOG — không gõ tay danh sách thứ hai: gõ tay từng làm test APP xanh
# mà tracker không thấy, vì nhóm APP vào catalog nhưng quên vào regex.
_PREFIXES = sorted({tid.split("-", 1)[0] for tid in CATALOG})
ID_RE = re.compile(rf"({'|'.join(_PREFIXES)})-?(\d{{2}})(?!\d)")
# E2E Rust (ADR-0030): tên test snake_case `ext46_mo_ta`; ID phải đứng đầu một đoạn.
RS_ID_RE = re.compile(rf"(?<![a-z0-9])({'|'.join(x.lower() for x in _PREFIXES)})[-_]?(\d{{2}})(?!\d)")
# Dòng kết quả của libtest — định dạng ổn định, không cần `--format json` (nightly).
CARGO_LINE_RE = re.compile(r"^test (\S+) \.\.\. (ok|FAILED|ignored)\b")

# Milestone của từng nhóm ID. Nguồn: tiêu đề nhóm trong docs/product/05-test-catalog.md
# ("## A. Provisioning & danh tính (M1)"). trace.py kiểm map này KHỚP tiêu đề đó —
# nếu ai đó dời một nhóm sang milestone khác mà quên chỗ này, CI báo lỗi.
MILESTONE = {
    "PRV": "M1", "ACL": "M1", "TEL": "M1–M2", "PRB": "M2", "DSH": "M2", "RBT": "M2", "MAP": "M2", "OTA": "M3",
    "CFG": "M3", "PKG": "M3", "CRD": "M3",
    # P: SVC..CMP thuộc M2b, FLT..PRF thuộc M3 (catalog ghi ở tiêu đề nhóm); một nhóm chỉ
    # có một milestone trong trace, nên cả nhóm ghi M2–M3 như TEL.
    "SVC": "M2–M3", "LDR": "M2–M3", "EVB": "M2–M3", "TAK": "M2–M3", "CMP": "M2–M3",
    "FLT": "M2–M3", "TRF": "M2–M3", "LSE": "M2–M3", "ALC": "M2–M3", "PLN": "M2–M3", "PRF": "M2–M3",
    "COE": "M3", "APP": "M3", "PEV": "M2–M3", "EXT": "M3", "SLM": "M3", "EXP": "M3", "AMP": "M3",
    "ALT": "M4", "TRM": "M4–M5", "WLB": "M5", "INS": "M5", "LOD": "M6",
}


def milestone_of(tid):
    return MILESTONE[tid.split("-")[0]]


def milestone_num(ms):
    """'M1–M2' -> 1. Dùng để xếp thứ tự và gom nhóm theo milestone bắt đầu."""
    return int(re.match(r"M(\d)", ms).group(1))


def open_milestone(tests):
    """Milestone đang mở = milestone thấp nhất còn test chưa pass.

    Trả về (số milestone, danh sách ID thuộc milestone đó). Toàn bộ xanh -> (None, []).
    """
    pending = [t for t in CATALOG if tests[t]["status"] != "pass"]
    if not pending:
        return None, []
    n = min(milestone_num(milestone_of(t)) for t in pending)
    return n, [t for t in CATALOG if milestone_num(milestone_of(t)) == n]


GROUPS = [("A · Provisioning", "PRV"), ("B · ACL cách ly", "ACL"), ("C · Telemetry/offline", "TEL"),
          ("D · Probe API", "PRB"), ("J · Dashboard", "DSH"),
          ("K · Quản lý robot", "RBT"), ("L · Bản đồ 3D", "MAP"), ("E · OTA ⭐", "OTA"),
          ("M · Cấu hình robot", "CFG"), ("N · Cài gói ngoài", "PKG"), ("O · Điều phối (agent)", "CRD"),
          ("P · Điều phối (robotics-backend)", ("SVC", "LDR", "EVB", "TAK", "CMP", "FLT", "TRF", "LSE", "ALC", "PLN", "PRF")),
          ("Q · Điều phối E2E", "COE"), ("S · Sự kiện device", "PEV"), ("T · Kernel + gói (bản 2)", "EXT"),
          ("U · Bản đồ SLAM", "SLM"), ("V · Khám phá nhiều robot", ("EXP", "AMP")),
          ("F · Alert", "ALT"),
          ("G · Terminal/log", "TRM"), ("H · White-label/Installer", ("WLB", "INS")),
          ("I · Tải & bền bỉ", "LOD")]

ICON = {"pending": "⬜", "pass": "✅", "fail": "❌", "stale": "⚠️"}


def now():
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def git_commit():
    r = subprocess.run(["git", "rev-parse", "--short", "HEAD"], capture_output=True, text=True)
    return r.stdout.strip() or "nogit"


def load():
    if os.path.exists(STATUS_JSON):
        with open(STATUS_JSON) as f:
            state = json.load(f)
    else:
        state = {"updated": None, "commit": None, "tests": {}}
    fill_catalog(state)
    return state


def fill_catalog(state):
    """ID có trong CATALOG mà .json chưa có (catalog vừa thêm nhóm) -> pending.

    Catalog chỉ phình ra (quy tắc #3), nên .json cũ luôn có thể thiếu ID mới. Trả về
    danh sách ID vừa thêm để main() ghi lại .json một lần.
    """
    added = []
    for tid, (tier, desc) in CATALOG.items():
        if tid not in state["tests"]:
            state["tests"][tid] = {"status": "pending", "tier": tier, "desc": desc,
                                   "lastRun": None, "commit": None, "evidence": None, "runs": 0}
            added.append(tid)
    state["_added"] = added
    return added


def save(state):
    os.makedirs(os.path.dirname(STATUS_JSON), exist_ok=True)
    state.pop("_added", None)
    state["updated"], state["commit"] = now(), git_commit()
    with open(STATUS_JSON, "w") as f:
        json.dump(state, f, indent=2, ensure_ascii=False)
    render(state)


def norm_id(name):
    m = ID_RE.search(name)
    return f"{m.group(1)}-{m.group(2)}" if m else None


def ingest_go_json(state, stream):
    """Parse `go test -json`. Một test Go có thể cover nhiều ID (ghi trong tên hoặc subtests)."""
    ts = now()
    # Đọc hết vào bộ nhớ TRƯỚC khi tạo thư mục evidence. Tạo trước rồi mới biết có
    # ID nào khớp không thì mỗi lần chạy khi repo chưa có test sẽ để lại một thư mục
    # rỗng — suốt M0 là hàng chục cái, và docs/evidence/ci/ hết duyệt được.
    lines, results = [], {}
    for line in stream:
        lines.append(line if line.endswith("\n") else line + "\n")
        try:
            ev = json.loads(line)
        except json.JSONDecodeError:
            continue
        if ev.get("Action") not in ("pass", "fail") or "Test" not in ev:
            continue
        tid = norm_id(ev["Test"])
        if tid and tid in CATALOG:
            # fail thắng pass nếu nhiều subtest cùng ID
            results[tid] = "fail" if results.get(tid) == "fail" else ev["Action"]

    if not results:
        return []                       # không có gì để chứng minh -> không sinh evidence

    ev_dir = os.path.join(EVIDENCE_DIR, f"{ts.replace(':', '')}-{git_commit()}")
    os.makedirs(ev_dir, exist_ok=True)
    raw_path = os.path.join(ev_dir, "raw.jsonl")
    with open(raw_path, "w") as raw:
        raw.writelines(lines)
    rel = os.path.relpath(raw_path, ROOT)
    changed = []
    for tid, res in results.items():
        t = state["tests"][tid]
        t.update(status=res, lastRun=now(), commit=git_commit(), evidence=rel,
                 runs=t["runs"] + 1)
        changed.append((tid, res))
    return changed


def norm_id_rs(name):
    """ID trong tên test Rust: chỉ nhìn đoạn cuối của đường dẫn `mod::tests::ten_test`."""
    m = RS_ID_RE.search(name.rsplit("::", 1)[-1].lower())
    return f"{m.group(1).upper()}-{m.group(2)}" if m else None


def ingest_cargo(state, stream):
    """Parse output thường của `cargo test` (E2E Rust, ADR-0030). `ignored` tính là fail: test có
    ID mà bị `#[ignore]` là test đỏ bị giấu (cùng lý do cấm t.Skip)."""
    ts = now()
    lines, results = [], {}
    for line in stream:
        lines.append(line if line.endswith("\n") else line + "\n")
        m = CARGO_LINE_RE.match(line.strip())
        if not m:
            continue
        tid = norm_id_rs(m.group(1))
        if tid and tid in CATALOG:
            res = "pass" if m.group(2) == "ok" else "fail"
            results[tid] = "fail" if results.get(tid) == "fail" else res
    if not results:
        return []
    ev_dir = os.path.join(EVIDENCE_DIR, f"{ts.replace(':', '')}-{git_commit()}")
    os.makedirs(ev_dir, exist_ok=True)
    raw_path = os.path.join(ev_dir, "raw.txt")
    with open(raw_path, "w") as raw:
        raw.writelines(lines)
    rel = os.path.relpath(raw_path, ROOT)
    changed = []
    for tid, res in results.items():
        t = state["tests"][tid]
        t.update(status=res, lastRun=now(), commit=git_commit(), evidence=rel,
                 runs=t["runs"] + 1)
        changed.append((tid, res))
    return changed


def set_hw(state, tid, result, evidence):
    if tid not in CATALOG:
        sys.exit(f"ID không có trong catalog: {tid}")
    if CATALOG[tid][0] != "H":
        sys.exit(f"{tid} không phải test [H] — dùng đường go-json")
    if not os.path.exists(os.path.join(ROOT, evidence)):
        sys.exit(f"Không tick khi thiếu file evidence: {evidence}")
    t = state["tests"][tid]
    t.update(status=result, lastRun=now(), commit=git_commit(),
             evidence=evidence, runs=t["runs"] + 1)
    return [(tid, result)]


def render(state):
    tests = state["tests"]
    total = len(tests)
    done = sum(1 for t in tests.values() if t["status"] == "pass")
    lines = [
        "# MechOps — Test Status",
        "",
        f"> ⚙️ File này do `tools/testtrack/track.py` sinh — **không sửa tay**.",
        f"> Cập nhật: {state['updated']} · commit `{state['commit']}` · "
        f"**{done}/{total} ✅** ({100 * done // total}%)",
        "",
    ]

    # Khối "việc tiếp theo" — lý do file này tồn tại là để trả lời đúng câu hỏi đó.
    # Agent đọc dòng này ở đầu phiên (hook SessionStart) thay vì phải suy từ 3 file.
    mnum, mids = open_milestone(tests)
    if mnum is None:
        lines += ["> **Toàn bộ catalog đã xanh.** Không còn milestone nào mở.", ""]
    else:
        mdone = sum(1 for i in mids if tests[i]["status"] == "pass")
        nxt = next((i for i in mids if tests[i]["status"] != "pass"), None)
        nxt_txt = (
            f"`{nxt}` [{tests[nxt]['tier']}] {tests[nxt]['desc']}" if nxt else "—"
        )
        lines += [
            f"> **Milestone đang mở: M{mnum}** — {mdone}/{len(mids)} ✅ · "
            f"Việc tiếp theo: {nxt_txt}",
            "",
        ]

    for gname, prefix in GROUPS:
        prefixes = prefix if isinstance(prefix, tuple) else (prefix,)
        ids = [i for i in CATALOG if i.split("-")[0] in prefixes]
        gdone = sum(1 for i in ids if tests[i]["status"] == "pass")
        bar = "█" * gdone + "░" * (len(ids) - gdone)
        ms = MILESTONE[prefixes[0]]
        lines += [f"## {gname} · {ms} — {gdone}/{len(ids)} `{bar}`", "",
                  "| | ID | Tầng | Mô tả | Lần cuối | Evidence |",
                  "|---|---|---|---|---|---|"]
        for i in ids:
            t = tests[i]
            ev = f"[log]({t['evidence']})" if t["evidence"] else "—"
            last = f"{t['lastRun'][:10]} `{t['commit']}`" if t["lastRun"] else "—"
            lines.append(f"| {ICON[t['status']]} | {i} | [{t['tier']}] | {t['desc']} | {last} | {ev} |")
        lines.append("")
    with open(STATUS_MD, "w") as f:
        f.write("\n".join(lines))


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--go-json", help="file jsonl từ `go test -json`, hoặc - cho stdin")
    p.add_argument("--cargo", help="output `cargo test` (E2E), hoặc - cho stdin")
    p.add_argument("--hw", help="ID test phần cứng, ví dụ OTA-04")
    p.add_argument("--result", choices=["pass", "fail"])
    p.add_argument("--evidence", help="đường dẫn biên bản evidence (bắt buộc với --hw)")
    p.add_argument("--render", action="store_true", help="chỉ render lại md")
    a = p.parse_args()

    state = load()
    changed = []
    if a.cargo:
        stream = sys.stdin if a.cargo == "-" else open(a.cargo)
        changed = ingest_cargo(state, stream)
    elif a.go_json:
        stream = sys.stdin if a.go_json == "-" else open(a.go_json)
        changed = ingest_go_json(state, stream)
    elif a.hw:
        if not (a.result and a.evidence):
            sys.exit("--hw cần cả --result và --evidence")
        changed = set_hw(state, a.hw, a.result, a.evidence)
    # Ghi .json CHỈ khi có ID thật sự đổi trạng thái (hoặc lần đầu chưa có file).
    # Trước đây mọi lần chạy đều save(), mà save() đặt updated/commit mới — nên một
    # `./mo verify` không tick gì vẫn để lại diff rỗng nghĩa, rồi người ta commit nó
    # theo phản xạ và lịch sử git đầy commit "cập nhật tracker" không mang nội dung.
    # Hệ quả có chủ đích: `updated` nghĩa là "lần cuối tracker ĐỔI", không phải "lần
    # cuối chạy test". Không script nào đọc trường đó, chỉ người đọc.
    # Catalog vừa thêm ID: ghi .json một lần để .md (CI so bằng --render) có đủ ID.
    if changed or state.get("_added") or not os.path.exists(STATUS_JSON):
        save(state)
    elif a.render:
        # `--render` = vẽ lại .md TỪ .json, không đụng .json. Bước "Tracker không bị
        # sửa tay" của CI dùng chính lệnh này để chứng minh .md khớp .json, nên nó
        # phải idempotent — nếu không CI đỏ oan ngay PR đầu tiên và người ta sẽ học
        # cách bỏ qua nó.
        render(state)
    for tid, res in changed:
        print(f"{ICON[res]} {tid} → {res}")
    if not changed and not a.render:
        print("Không có ID nào khớp trong output — kiểm tra naming TestXXX##_...")


if __name__ == "__main__":
    main()
