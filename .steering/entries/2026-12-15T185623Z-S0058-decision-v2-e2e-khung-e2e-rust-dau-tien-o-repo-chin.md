---
id: S0058
date: 2026-12-15T18:56:23Z
kind: decision
outcome: kept
title: "v2-e2e: khung E2E Rust đầu tiên ở repo chính và bài EXT-46 (ADR-0030 bước 1)"
decision: "(1) e2e/ là crate Rust riêng; runner dựng từ dev.Dockerfile robotics-backend, gắn robotics-backend ở /w (volume target dùng chung giữ đường dẫn tuyệt đối — gắn /rb làm cache vỡ), mechops-packages ở /pk; Postgres + EMQX (emqx.env của robotics-backend) trong compose mechops-e2e. ./mo e2e chạy tools/e2e.sh trên host; output vào track.py --cargo (port parser cargo từ robotics-backend; không --nocapture vì println chen vào dòng 'test ... ok'). (2) Bài ext46_bat_doi_go_goi_qua_api: tenant mới mỗi lượt (e2e<giây>) vì Postgres giữ dữ liệu và bản đồ phải là xuong-1@1; trước khi bật chờ log kernel package.not_enabled của goi-mau; robot-000 bước 300 ms đuổi robot-001 bước 700 ms để có tranh chấp thật (bản đầu cùng tốc độ: đột biến M2 sống); người quan sát lease theo luật EXT-13..16 cộng vị trí thật từ stdout sim-robot, vi phạm thì dừng ngay; kernel chỉ 'migrate xong' một lần. (3) LỆCH PLAN đã lock: spec ghi 'goi.di-toi' (gõ nhầm, đúng là goi-mau.di-toi); testcases ghi tenant 'e2e' (thực tế e2e<giây>); bỏ chờ /plan vì /plan không liệt kê robot rảnh (lượt đỏ đầu tiên là lỗi harness này)."
reversible: yes
deciders: agent
revisit: 
area: infra
plan: v2-e2e
milestone: M3
test_ids: [EXT-46]
supersedes: []
branch: "feat/v2-e2e"
commit: b56cabf
evidence: "docs/evidence/ci/2026-12-15T183830Z-b56cabf"
promoted_to: "EXT-46"
source: agent
---

# S0058 · v2-e2e: khung E2E Rust đầu tiên ở repo chính và bài EXT-46 (ADR-0030 bước 1)

## Vì sao đụng tới
Founder chốt ADR-0030 (2026-12-16): E2E hai bước, bước 1 qua API không trình duyệt, robot giả độc lập, gói mẫu ở mechops-packages, harness Rust.

## Tin rằng
Bản 2 cần một kiểm tra đầu-cuối không chờ đội web: bật/đổi/gỡ gói với kernel chạy liên tục.

## Đã cân nhắc
- Toolchain Rust trong container dev repo chính: repo chính chỉ Python/Go, không mã sản phẩm
- Kiểm không đâm qua DB: DB là thứ kernel tự ghi, không phải thứ robot nhận
- Python/shell: thêm thư viện ngoài stack, không quan sát MQTT được

## Đã làm
- e2e/{Cargo.toml,Cargo.lock,clippy.toml,compose.yml,build.sh,run.sh,src/lib.rs,tests/common/mod.rs,tests/ext46_goi_qua_api.rs,.gitignore}; tools/e2e.sh; mo e2e, e2e-track; Makefile e2e-track; tools/testtrack/track.py --cargo

## Bằng chứng
Xanh 17.8 s: hai task done, robot ở đích (s19, s25), grant epoch tăng khi đổi chủ traffic@1, không vi phạm. Đột biến đều đỏ đúng chỗ: M1 goi-mau không finish → 'task không tới done'; M3 kernel không đọc lại file gói → 'bật gói mà loại không hiện'; M2 rbe-traffic bỏ loại trừ → 'robot-000 được cấp s6 khi robot-001 còn lease/đang đứng'. spec-guardian PASS, test-auditor PASS (góp ý đã áp: chờ từ chối đăng ký trước khi bật, epoch > epoch slot cũ, bỏ so pid, chụp bước sau đổi chủ, tranh chấp thật).

## Kết luận
**kept** — EXT-46 xanh ở 2f7b39f, ba đột biến đỏ đúng chỗ, hai audit PASS

_Đóng 2026-12-15T18:58:24Z · commit `2f7b39f`_

## Đã nâng thành
EXT-46
