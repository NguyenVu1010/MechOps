---
id: S0070
date: 2026-12-17T15:17:26Z
kind: decision
outcome: kept
title: "ADR-0033 ở e2e/: EXT-46 theo gói mẫu sample-task-handler, định danh e2e sang tiếng Anh"
decision: "E2E đi theo tên mới: build.sh -p sample-task-handler, harness kiểm binary sample-task-handler, bài bật gói id sample-task-handler với cert pkg-sample-task-handler và loại sample-task-handler.go-to. Định danh tiếng Việt khác trong e2e/ đổi sang tiếng Anh. Chuỗi trên dây đổi được vì gói mẫu chưa phát hành, chỉ E2E nội bộ dùng."
reversible: yes
deciders: founder
revisit: 
area: flow
plan: 
milestone: M1
test_ids: [EXT-46]
supersedes: []
branch: "chore/english-identifiers"
commit: 548671a
evidence: "docs/evidence/ci/2026-12-15T185722Z-2f7b39f"
promoted_to: "none"
source: agent
---

# S0070 · ADR-0033 ở e2e/: EXT-46 theo gói mẫu sample-task-handler, định danh e2e sang tiếng Anh

## Vì sao đụng tới
mechops-packages đổi gói mẫu goi-mau → sample-task-handler (packageId, binary, cert, loại task goi-mau.di-toi → sample-task-handler.go-to). E2E EXT-46 build thẳng từ bản clone ../mechops-packages nên phải đổi cùng lượt.

## Tin rằng
<điền ở thì tin-là-đúng: 'tưởng rằng ...'>

## Đã cân nhắc
- Sửa ADR-0030 cho tên mới: không, ADR accepted là lịch sử, giữ goi-mau
- Đổi testvectors package-event của platform và ví dụ goi-mau trong rbe-packages: không, đó là hợp đồng/ví dụ của repo khác, chuỗi chỉ là ví dụ, không ràng buộc gói thật

## Đã làm
- e2e/tests/ext46_goi_qua_api.rs → ext46_package_via_api.rs; test ext46_bat_doi_go_goi_qua_api → ext46_enable_swap_disable_package_via_api (tracker MechOps khớp tiền tố ID, norm_id_rs); LOAI → TASK_TYPE, tham số mau → sample, biến goi → pkg; mapId xuong-1 → factory-1 (tenant mới mỗi lượt)
- e2e/build.sh, e2e/tests/common/mod.rs, e2e/README.md
- docs/product/html/architecture.html dòng gói mẫu

## Bằng chứng
<quan sát đã kết luận: file:dòng, output lệnh, dòng log — không phải cảm nhận>

## Kết luận
**kept** — EXT-46 xanh trên 548671a (tracker 63f4a73, evidence docs/evidence/ci/2026-12-17T152100Z-548671a): ./mo e2e build mechops-packages 320f8da với -p sample-task-handler, kernel nhận đăng ký loại sample-task-handler.go-to, ext46_enable_swap_disable_package_via_api ok 17,8 s. Cố ý không đổi: ADR-0030 (accepted, lịch sử) giữ goi-mau; testvectors package-event của mechops-platform (api/testvectors, api/events.yaml) và ví dụ goi-mau trong rbe-packages/src/platform.rs giữ nguyên vì chỉ là ví dụ của hợp đồng repo khác; chuỗi log đã có (ví dụ 'migrate xong' của kernel); steering đã đóng, plan đã freeze, evidence cũ.

_Đóng 2026-12-17T15:21:18Z · commit `63f4a73`_

## Đã nâng thành
none
