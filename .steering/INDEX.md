# .steering — mục lục

> ⚙️ Sinh bởi `tools/steering/steer.py` — **không sửa tay**. Luật và format: `.steering/README.md`.
> 5 plan · 100 mục nhật ký · 19 chưa đóng · attempt 1 · decision 16 · discovery 5 · risky 70 · wrong 8

## Plan đang mở

| Plan | Milestone | Trạng thái | Covers | ADR | Bị thay bởi | Nhật ký |
|---|---|---|---|---|---|---|
| [explore-e2e](plans/explore-e2e/) | M3 | 4/4 chốt | EXP-01, EXP-02, AMP-05 | 0037, 0038 | — | [8 mục](plans/explore-e2e/JOURNAL.md) |
| [slam-live-sim-e2e](plans/slam-live-sim-e2e/) | M3 | 1/4 chốt | SLM-01 | 0031, 0032, 0034 | — | [6 mục](plans/slam-live-sim-e2e/JOURNAL.md) |

## Plan đã đóng — giữ nguyên, không xoá

> `frozen` = feature xong. `abandoned` = bỏ giữa đường — lý do ở `why_closed:` trong `spec.md` và ở mục nhật ký cùng plan.

| Plan | Milestone | Trạng thái | Covers | ADR | Bị thay bởi | Nhật ký |
|---|---|---|---|---|---|---|
| [m1-contract-v01](plans/m1-contract-v01/) | M1 | **abandoned** · 2026-11-09 | TEL-01, TEL-07 | 0001 | — | [5 mục](plans/m1-contract-v01/JOURNAL.md) |
| [slam-e2e-headless](plans/slam-e2e-headless/) | M3 | **frozen** · 2026-12-17 | SLM-30 | 0032, 0030 | — | [3 mục](plans/slam-e2e-headless/JOURNAL.md) |
| [v2-e2e](plans/v2-e2e/) | M3 | **frozen** · 2026-12-15 | EXT-46 | 0030 | — | [1 mục](plans/v2-e2e/JOURNAL.md) |

## ⚠️ Chưa đóng — nợ chưa trả

| id | Loại | Tầng | Tiêu đề |
|---|---|---|---|
| [S0101](entries/2026-12-22T151654Z-S0101-wrong-tra-slamtoolbox-ve-02-m-02-rad-nguong-01-n.md) | wrong | infra | Trả slam_toolbox về 0,2 m / 0,2 rad: ngưỡng 0,1 nghi làm SLAM khớp vòng sai |
| [S0100](entries/2026-12-22T150739Z-S0100-decision-adr-0045-khong-giao-hai-cum-sat-nhau-do-da.md) | decision | infra | ADR-0045: không giao hai cụm sát nhau; độ dài cụm theo mép chưa biết |
| [S0099](entries/2026-12-22T145554Z-S0099-decision-exp-02-do-do-tre-anh-xem-truoc-sau-khi-ban.md) | decision | infra | EXP-02 đo độ trễ ảnh xem trước sau khi bản đồ đổi, không đo khoảng giữa hai ảnh |
| [S0098](entries/2026-12-22T123031Z-S0098-decision-adr-0043-cam-cum-som-hon-de-ban-do-khong-d.md) | decision | infra | ADR-0043: cấm cụm sớm hơn để bản đồ không đứng yên quá 10 s |
| [S0096](entries/2026-12-22T120928Z-S0096-decision-adr-0042-cam-cum-frontier-khi-robot-dung-y.md) | decision | infra | ADR-0042: cấm cụm frontier khi robot đứng yên 20 s |
| [S0095](entries/2026-12-22T114450Z-S0095-decision-phan-cong-frontier-giua-cac-robot-trong-go.md) | decision | infra | Phân công frontier giữa các robot trong gói explore-maps (ADR-0041) |
| [S0093](entries/2026-12-22T100428Z-S0093-attempt-luot-11-amp-05-con-lech-103-m-sau-adr-0040.md) | attempt | infra | Lượt 11: AMP-05 còn lệch 1,03 m sau ADR-0040; test ghi log kịch bản ra file và đo lệch theo từng chặng |
| [S0092](entries/2026-12-22T094214Z-S0092-decision-luot-89-hai-loi-san-pham-tu-e2e-rbe-gui-ma.md) | decision | infra | Lượt 8–9: hai lỗi sản phẩm từ E2E (rbe gửi map giữa phiên quét; probe coi lifecycle quá hạn là lỗi); e2e.sh giữ log cả lượt |
| [S0091](entries/2026-12-22T091353Z-S0091-wrong-test-amp-05-khai-vi-tri-spawn-cho-phien-kh.md) | wrong | infra | Test AMP-05 khai vị trí spawn cho phiên kho-2: khung kho-2 lệch quãng robot đã đi |
| [S0090](entries/2026-12-22T090115Z-S0090-wrong-sim-e2e-slamtoolbox-cua-mot-robot-dung-o-i.md) | wrong | infra | Sim E2E: slam_toolbox của một robot đứng ở inactive, explore_lite không có TF world→base_link |
| [S0089](entries/2026-12-22T085649Z-S0089-wrong-test-e2e-explore-doc-sai-platform-mapid-ri.md) | wrong | infra | Test E2E explore đọc sai platform: mapId riêng, map.robot là applied; p90 không phải tiêu chí |
| [S0088](entries/2026-12-22T083227Z-S0088-discovery-e2e-3-robot-claude-code-dung-lenh-nen-khi.md) | discovery | infra | E2E 3 robot: Claude Code dừng lệnh nền khi RAM Windows thấp; WSL 8 GB + dropcache |
| [S0087](entries/2026-12-22T080822Z-S0087-discovery-o-c-day-lam-wsl-loi-io-giua-luc-build-imag.md) | discovery | infra | Ổ C đầy làm WSL lỗi I/O giữa lúc build image ROS |
| [S0086](entries/2026-12-22T080811Z-S0086-discovery-vi-tri-that-cua-sim-world-headless-khong-p.md) | discovery | infra | Vị trí thật của sim: world headless không phát vị trí, cầu ros_gz mất tên model |
| [S0082](entries/2026-12-20T065140Z-S0082-discovery-goi-slam-mapping-khong-nhan-vi-tri-gan-lid.md) | discovery | infra | Goi slam-mapping khong nhan vi tri gan lidar cua tung robot |
| [S0064](entries/2026-12-16T153556Z-S0064-risky-cd-cusersnguyenvdworkspacemechops-platform.md) | risky | infra | cd /c/Users/NguyenVD/workspace/mechops-platform && docker compose -f d |
| [S0056](entries/2026-12-13T192003Z-S0056-risky-msysnopathconv1-wsl--e-bash--lc-cd-mntcuse.md) | risky | infra | MSYS_NO_PATHCONV=1 wsl -e bash -lc cd /mnt/c/Users/NguyenVD/workspace |
| [S0055](entries/2026-12-13T191933Z-S0055-risky-msysnopathconv1-wsl--e-bash--lc-cd-mntcuse.md) | risky | infra | MSYS_NO_PATHCONV=1 wsl -e bash -lc cd /mnt/c/Users/NguyenVD/workspace |
| [S0054](entries/2026-12-13T071255Z-S0054-risky-msysnopathconv1-wsl--e-bash--lc-cd-mntcuse.md) | risky | infra | MSYS_NO_PATHCONV=1 wsl -e bash -lc cd /mnt/c/Users/NguyenVD/workspace |

## M3

| id | Ngày | Loại | Kết cục | Tầng | Test ID | Đã nâng thành | Tiêu đề |
|---|---|---|---|---|---|---|---|
| [S0093](entries/2026-12-22T100428Z-S0093-attempt-luot-11-amp-05-con-lech-103-m-sau-adr-0040.md) | 2026-12-22 | attempt | open | infra | AMP-05 | — | Lượt 11: AMP-05 còn lệch 1,03 m sau ADR-0040; test ghi log kịch bản ra file và đo lệch theo từng chặng |
| [S0092](entries/2026-12-22T094214Z-S0092-decision-luot-89-hai-loi-san-pham-tu-e2e-rbe-gui-ma.md) | 2026-12-22 | decision | open | infra | AMP-05, AMP-03, AMP-04 | — | Lượt 8–9: hai lỗi sản phẩm từ E2E (rbe gửi map giữa phiên quét; probe coi lifecycle quá hạn là lỗi); e2e.sh giữ log cả lượt |
| [S0091](entries/2026-12-22T091353Z-S0091-wrong-test-amp-05-khai-vi-tri-spawn-cho-phien-kh.md) | 2026-12-22 | wrong | open | infra | AMP-05 | — | Test AMP-05 khai vị trí spawn cho phiên kho-2: khung kho-2 lệch quãng robot đã đi |
| [S0090](entries/2026-12-22T090115Z-S0090-wrong-sim-e2e-slamtoolbox-cua-mot-robot-dung-o-i.md) | 2026-12-22 | wrong | open | infra | EXP-01 | — | Sim E2E: slam_toolbox của một robot đứng ở inactive, explore_lite không có TF world→base_link |
| [S0089](entries/2026-12-22T085649Z-S0089-wrong-test-e2e-explore-doc-sai-platform-mapid-ri.md) | 2026-12-22 | wrong | open | infra | EXP-01, AMP-05 | — | Test E2E explore đọc sai platform: mapId riêng, map.robot là applied; p90 không phải tiêu chí |
| [S0088](entries/2026-12-22T083227Z-S0088-discovery-e2e-3-robot-claude-code-dung-lenh-nen-khi.md) | 2026-12-22 | discovery | open | infra | EXP-01 | — | E2E 3 robot: Claude Code dừng lệnh nền khi RAM Windows thấp; WSL 8 GB + dropcache |
| [S0087](entries/2026-12-22T080822Z-S0087-discovery-o-c-day-lam-wsl-loi-io-giua-luc-build-imag.md) | 2026-12-22 | discovery | open | infra | EXP-01 | — | Ổ C đầy làm WSL lỗi I/O giữa lúc build image ROS |
| [S0086](entries/2026-12-22T080811Z-S0086-discovery-vi-tri-that-cua-sim-world-headless-khong-p.md) | 2026-12-22 | discovery | open | infra | EXP-01, EXP-02, AMP-05 | — | Vị trí thật của sim: world headless không phát vị trí, cầu ros_gz mất tên model |
| [S0084](entries/2026-12-22T063543Z-S0084-risky-scusersnguyenvdappdatalocaltempclaudebb657.md) | 2026-12-22 | risky | kept | infra | — | none | S=C:/Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f691 |
| [S0083](entries/2026-12-22T023829Z-S0083-risky-sleep-45-wsl--d-ubuntu-2404--u-root--e-bas.md) | 2026-12-22 | risky | kept | infra | — | none | sleep 45; wsl -d Ubuntu-24.04 -u root -e bash -c sync; echo 3 > /proc |
| [S0082](entries/2026-12-20T065140Z-S0082-discovery-goi-slam-mapping-khong-nhan-vi-tri-gan-lid.md) | 2026-12-20 | discovery | open | infra | SLM-01 | — | Goi slam-mapping khong nhan vi tri gan lidar cua tung robot |
| [S0081](entries/2026-12-20T062036Z-S0081-risky-cd-cusersnguyenvdworkspacemechops-packages.md) | 2026-12-20 | risky | kept | infra | — | none | cd /c/Users/NguyenVD/workspace/mechops-packages/packages/slam-mapping; |
| [S0080](entries/2026-12-20T055311Z-S0080-risky-cd-cusersnguyenvdworkspacemechops-packages.md) | 2026-12-20 | risky | kept | infra | — | none | cd /c/Users/NguyenVD/workspace/mechops-packages; F=packages/slam-mappi |
| [S0079](entries/2026-12-20T055140Z-S0079-risky-cd-cusersnguyenvdworkspacemechops-platform.md) | 2026-12-20 | risky | kept | infra | — | none | cd /c/Users/NguyenVD/workspace/mechops-platform; W=/tmp/form; rm -rf $ |
| [S0076](entries/2026-12-17T192743Z-S0076-risky-cd-cusersnguyenvdworkspacemechops-mdocker.md) | 2026-12-17 | risky | kept | infra | — | SLM-30 | cd /c/Users/NguyenVD/workspace/MechOps; M=(docker compose -f e2e/compo |
| [S0075](entries/2026-12-17T192554Z-S0075-decision-slam-e2e-headless-gian-compose-python-can.md) | 2026-12-17 | decision | kept | infra | SLM-30 | SLM-30, ADR-0035 | slam-e2e-headless: giàn compose + Python cần ADR-0035; thứ tự test khác testcases |
| [S0074](entries/2026-12-17T192146Z-S0074-risky-cd-cusersnguyenvdworkspacemechops-packages.md) | 2026-12-17 | risky | kept | infra | — | SLM-31 | cd /c/Users/NguyenVD/workspace/mechops-packages; cp packages/slam-mapp |
| [S0058](entries/2026-12-15T185623Z-S0058-decision-v2-e2e-khung-e2e-rust-dau-tien-o-repo-chin.md) | 2026-12-15 | decision | kept | infra | EXT-46 | EXT-46 | v2-e2e: khung E2E Rust đầu tiên ở repo chính và bài EXT-46 (ADR-0030 bước 1) |

## M1

| id | Ngày | Loại | Kết cục | Tầng | Test ID | Đã nâng thành | Tiêu đề |
|---|---|---|---|---|---|---|---|
| [S0101](entries/2026-12-22T151654Z-S0101-wrong-tra-slamtoolbox-ve-02-m-02-rad-nguong-01-n.md) | 2026-12-22 | wrong | open | infra | EXP-02, AMP-05 | — | Trả slam_toolbox về 0,2 m / 0,2 rad: ngưỡng 0,1 nghi làm SLAM khớp vòng sai |
| [S0100](entries/2026-12-22T150739Z-S0100-decision-adr-0045-khong-giao-hai-cum-sat-nhau-do-da.md) | 2026-12-22 | decision | open | infra | EXP-13, AMP-05 | — | ADR-0045: không giao hai cụm sát nhau; độ dài cụm theo mép chưa biết |
| [S0099](entries/2026-12-22T145554Z-S0099-decision-exp-02-do-do-tre-anh-xem-truoc-sau-khi-ban.md) | 2026-12-22 | decision | open | infra | EXP-02 | — | EXP-02 đo độ trễ ảnh xem trước sau khi bản đồ đổi, không đo khoảng giữa hai ảnh |
| [S0098](entries/2026-12-22T123031Z-S0098-decision-adr-0043-cam-cum-som-hon-de-ban-do-khong-d.md) | 2026-12-22 | decision | open | infra | EXP-13, EXP-02 | — | ADR-0043: cấm cụm sớm hơn để bản đồ không đứng yên quá 10 s |
| [S0097](entries/2026-12-22T121401Z-S0097-risky-cd-cusersnguyenvdworkspacemechops-export-m.md) | 2026-12-22 | risky | kept | infra | — | none | cd /c/Users/NguyenVD/workspace/MechOps; export MSYS_NO_PATHCONV=1; doc |
| [S0096](entries/2026-12-22T120928Z-S0096-decision-adr-0042-cam-cum-frontier-khi-robot-dung-y.md) | 2026-12-22 | decision | open | infra | EXP-13 | — | ADR-0042: cấm cụm frontier khi robot đứng yên 20 s |
| [S0095](entries/2026-12-22T114450Z-S0095-decision-phan-cong-frontier-giua-cac-robot-trong-go.md) | 2026-12-22 | decision | open | infra | EXP-13, EXP-01, EXP-02, AMP-05 | — | Phân công frontier giữa các robot trong gói explore-maps (ADR-0041) |
| [S0094](entries/2026-12-22T110017Z-S0094-risky-cd-cusersnguyenvdworkspacemechops-git-reve.md) | 2026-12-22 | risky | kept | infra | — | none | cd /c/Users/NguyenVD/workspace/MechOps; git revert --no-edit ca55d4e > |
| [S0085](entries/2026-12-22T075311Z-S0085-risky-cd-cusersnguyenvdworkspacemechopse2e-expor.md) | 2026-12-22 | risky | kept | infra | — | none | cd /c/Users/NguyenVD/workspace/MechOps/e2e; export MSYS_NO_PATHCONV=1; |
| [S0078](entries/2026-12-18T193414Z-S0078-risky-cd-cusersnguyenvdworkspacemechops-packages.md) | 2026-12-18 | risky | kept | infra | — | none | cd /c/Users/NguyenVD/workspace/mechops-packages && cat tools/testtrack |
| [S0077](entries/2026-12-18T031553Z-S0077-risky-cd-cusersnguyenvdworkspacemechops-packages.md) | 2026-12-18 | risky | kept | infra | — | none | cd /c/Users/NguyenVD/workspace/mechops-packages/packages/slam-mapping/ |
| [S0073](entries/2026-12-17T182533Z-S0073-risky-cd-cusersnguyenvdworkspacemechops-packages.md) | 2026-12-17 | risky | kept | infra | — | none | cd /c/Users/NguyenVD/workspace/mechops-packages; git add docs/test-sta |
| [S0072](entries/2026-12-17T181634Z-S0072-risky-cd-cusersnguyenvdworkspacemechops-packages.md) | 2026-12-17 | risky | kept | infra | — | SLM-29 | cd /c/Users/NguyenVD/workspace/mechops-packages; sed -i '/Keep retryin |
| [S0071](entries/2026-12-17T181603Z-S0071-risky-cd-cusersnguyenvdworkspacemechops-packages.md) | 2026-12-17 | risky | kept | infra | — | SLM-29 | cd /c/Users/NguyenVD/workspace/mechops-packages; perl -0pi -e 's/( ech |
| [S0070](entries/2026-12-17T151726Z-S0070-decision-adr-0033-o-e2e-ext-46-theo-goi-mau-sample.md) | 2026-12-17 | decision | kept | flow | EXT-46 | none | ADR-0033 ở e2e/: EXT-46 theo gói mẫu sample-task-handler, định danh e2e sang tiếng Anh |
| [S0069](entries/2026-12-17T140039Z-S0069-wrong-adr-0033-noi-tracker-khop-theo-tien-to-id.md) | 2026-12-17 | wrong | kept | flow | — | none | ADR-0033 nói tracker khớp theo tiền tố ID — sai ở mechops-agent |
| [S0068](entries/2026-12-17T131121Z-S0068-risky-cd-cusersnguyenvdworkspacemechops-packages.md) | 2026-12-17 | risky | kept | infra | — | none | cd /c/Users/NguyenVD/workspace/mechops-packages/packages/slam-mapping/ |
| [S0067](entries/2026-12-17T125526Z-S0067-risky-sc-usersnguyenvdappdatalocaltempclaudebb65.md) | 2026-12-17 | risky | kept | infra | — | none | S=C /Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f69 |
| [S0066](entries/2026-12-17T123937Z-S0066-decision-quy-uoc-ten-tieng-anh-cho-moi-thanh-phan-u.md) | 2026-12-17 | decision | kept | flow | SLM-14, SLM-22 | none | Quy ước tên tiếng Anh cho mọi thành phần ứng dụng; gói ban-do-slam đổi id thành slam-mapping |
| [S0065](entries/2026-12-16T183032Z-S0065-decision-graphslam-dev-rieng-goi-ban-do-slam-dung-i.md) | 2026-12-16 | decision | kept | flow | SLM-01, SLM-02, SLM-03, SLM-04 | ADR-0032 | graph_slam dev riêng; gói ban-do-slam dùng image ghim digest, giao diện theo semver của graph_slam |
| [S0064](entries/2026-12-16T153556Z-S0064-risky-cd-cusersnguyenvdworkspacemechops-platform.md) | 2026-12-16 | risky | open | infra | — | — | cd /c/Users/NguyenVD/workspace/mechops-platform && docker compose -f d |
| [S0063](entries/2026-12-16T153024Z-S0063-risky-cd-cusersnguyenvdworkspacemechops-platform.md) | 2026-12-16 | risky | kept | infra | — | none | cd /c/Users/NguyenVD/workspace/mechops-platform && docker compose -f d |
| [S0062](entries/2026-12-16T152406Z-S0062-risky-cd-cusersnguyenvdworkspacemechops-platform.md) | 2026-12-16 | risky | kept | infra | — | none | cd /c/Users/NguyenVD/workspace/mechops-platform && t=/tmp/tmp.qHIgpvzJrC && g |
| [S0061](entries/2026-12-16T151140Z-S0061-risky-msysnopathconv1-timeout-300-wsl--e-bash--c.md) | 2026-12-16 | risky | kept | infra | — | none | MSYS_NO_PATHCONV=1 timeout 300 wsl -e bash -c 'docker rm 02a5e9e3c8ae |
| [S0060](entries/2026-12-16T062303Z-S0060-risky-rm--rf-targettmpplan-git-add-agent-docker.md) | 2026-12-16 | risky | kept | infra | — | none | rm -rf target/tmp/plan && git add agent/ docker-compose.dev.yml docs/p |
| [S0059](entries/2026-12-16T060446Z-S0059-wrong-adr-0031-viet-context-tu-ban-develop-cu-cu.md) | 2026-12-16 | wrong | kept | infra | EXT-44 | none | ADR-0031 viết Context từ bản develop cũ của platform ở máy |
| [S0057](entries/2026-12-14T095259Z-S0057-risky-grep--n-pub-async-fn-clean--a20-cratesrbe.md) | 2026-12-14 | risky | kept | infra | — | none | grep -n pub async fn clean -A20 crates/rbe-service/tests/common/pkg. |
| [S0056](entries/2026-12-13T192003Z-S0056-risky-msysnopathconv1-wsl--e-bash--lc-cd-mntcuse.md) | 2026-12-13 | risky | open | infra | — | — | MSYS_NO_PATHCONV=1 wsl -e bash -lc cd /mnt/c/Users/NguyenVD/workspace |
| [S0055](entries/2026-12-13T191933Z-S0055-risky-msysnopathconv1-wsl--e-bash--lc-cd-mntcuse.md) | 2026-12-13 | risky | open | infra | — | — | MSYS_NO_PATHCONV=1 wsl -e bash -lc cd /mnt/c/Users/NguyenVD/workspace |
| [S0054](entries/2026-12-13T071255Z-S0054-risky-msysnopathconv1-wsl--e-bash--lc-cd-mntcuse.md) | 2026-12-13 | risky | open | infra | — | — | MSYS_NO_PATHCONV=1 wsl -e bash -lc cd /mnt/c/Users/NguyenVD/workspace |
| [S0053](entries/2026-12-12T154651Z-S0053-risky-git-push--q---force-with-lease-origin-docs.md) | 2026-12-12 | risky | kept | infra | — | none | git push -q --force-with-lease origin docs/catalog-pln02 2>&1 | grep - |
| [S0052](entries/2026-12-12T154602Z-S0052-risky-git-stash--u--q-git-rebase-origindevelop-2.md) | 2026-12-12 | risky | kept | infra | — | none | git stash -u -q && git rebase origin/develop 2>&1 | tail -3; git diff |
| [S0051](entries/2026-12-12T154551Z-S0051-risky-git-fetch--q-origin-git-log---oneline--3-o.md) | 2026-12-12 | risky | kept | infra | — | none | git fetch -q origin && git log --oneline -3 origin/develop && git reba |
| [S0050](entries/2026-12-10T141020Z-S0050-risky-for-d-in-2026-12-10t133554z-c7ab026-2026-1.md) | 2026-12-10 | risky | kept | infra | — | none | for d in 2026-12-10T133554Z-c7ab026 2026-12-10T133608Z-c7ab026 2026-12 |
| [S0049](entries/2026-12-10T093057Z-S0049-risky-cd-c-usersnguyenvdappdatalocaltempclaudebb.md) | 2026-12-10 | risky | kept | infra | — | none | cd C /Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f69 |
| [S0048](entries/2026-12-10T051937Z-S0048-risky-rm--rf-docsevidenceci2026-12-10t051146z-84.md) | 2026-12-10 | risky | kept | infra | — | none | rm -rf docs/evidence/ci/2026-12-10T051146Z-84b06dd; timeout 900 docker |
| [S0047](entries/2026-12-09T153037Z-S0047-risky-sed--i-scargo-test---workspace---locked.md) | 2026-12-09 | risky | kept | infra | — | none | sed -i 's/cargo test --workspace --locked --features integration 2>&1/ |
| [S0046](entries/2026-12-09T143652Z-S0046-risky-git-fetch--q-origin-git-switch--q-chorefre.md) | 2026-12-09 | risky | kept | infra | — | none | git fetch -q origin && git switch -q chore/freeze-m3-coord-lease && gi |
| [S0045](entries/2026-12-09T125240Z-S0045-risky-cd-cusersnguyenvdworkspace-test--e-mechops.md) | 2026-12-09 | risky | kept | infra | — | none | cd /c/Users/NguyenVD/workspace && test ! -e mechops-packages && mkdir |
| [S0044](entries/2026-12-09T120323Z-S0044-risky-rm--rf-docsevidenceci2026-12-09t115935z-15.md) | 2026-12-09 | risky | kept | infra | — | none | rm -rf docs/evidence/ci/2026-12-09T115935Z-151d366 docs/evidence/ci/20 |
| [S0043](entries/2026-12-09T034416Z-S0043-risky-wagent-steer-try-git-worktree-add--q---det.md) | 2026-12-09 | risky | kept | infra | — | none | W=../agent-steer-try && git worktree add -q --detach  HEAD && cp too |
| [S0042](entries/2026-12-08T191025Z-S0042-risky-cd-cusersnguyenvdworkspacemechops-robotics.md) | 2026-12-08 | risky | kept | infra | — | none | cd /c/Users/NguyenVD/workspace/mechops-robotics-backend && export PATH |
| [S0041](entries/2026-12-07T204958Z-S0041-risky-git-status---short-mkdir--p-tmpapicopy-git.md) | 2026-12-07 | risky | kept | infra | — | none | git status --short; mkdir -p /tmp/apicopy && git archive contract/coor |
| [S0040](entries/2026-12-07T204359Z-S0040-risky-wcusersnguyenvdappdatalocaltempclaudebb657.md) | 2026-12-07 | risky | kept | infra | — | none | W=C:/Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f691 |
| [S0039](entries/2026-12-07T204328Z-S0039-risky-wcusersnguyenvdappdatalocaltempclaudebb657.md) | 2026-12-07 | risky | reverted | infra | — | none | W=C:/Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f691 |
| [S0038](entries/2026-12-07T203626Z-S0038-risky-cd-cusersnguyenvdworkspacemechops-robotics.md) | 2026-12-07 | risky | kept | infra | — | none | cd /c/Users/NguyenVD/workspace/mechops-robotics-backend && git worktre |
| [S0037](entries/2026-12-07T203222Z-S0037-risky-cd-cusersnguyenvdworkspacemechops-robotics.md) | 2026-12-07 | risky | kept | infra | — | none | cd /c/Users/NguyenVD/workspace/mechops-robotics-backend && rm -rf .car |
| [S0036](entries/2026-12-07T192701Z-S0036-risky-ls-docsevidenceci2026-12-07t192547z-5bed42.md) | 2026-12-07 | risky | kept | infra | — | none | ls docs/evidence/ci/2026-12-07T192547Z-5bed42a/ && rm -rf docs/evidenc |
| [S0035](entries/2026-12-05T103936Z-S0035-risky-source-tmpdxash-dxa-cargo-test--p-mechops.md) | 2026-12-05 | risky | kept | infra | — | none | source /tmp/dxa.sh; dxa cargo test -p mechops-agent --test crd_coord |
| [S0034](entries/2026-12-05T103103Z-S0034-risky-source-tmpdxash-dxa-rm--rf-tmpmut-mkdir-tm.md) | 2026-12-05 | risky | kept | infra | — | none | source /tmp/dxa.sh; dxa 'rm -rf /tmp/mut && mkdir /tmp/mut && cp -r /w |
| [S0033](entries/2026-12-05T061323Z-S0033-risky-cd-cusersnguyenvdworkspacemechops-platform.md) | 2026-12-05 | risky | kept | infra | — | none | cd /c/Users/NguyenVD/workspace/mechops-platform; rm -rf docs/evidence/ |
| [S0032](entries/2026-12-05T061307Z-S0032-risky-cd-cusersnguyenvdworkspacemechops-platform.md) | 2026-12-05 | risky | kept | infra | — | none | cd /c/Users/NguyenVD/workspace/mechops-platform; source /tmp/dxp.sh; d |
| [S0031](entries/2026-12-05T060709Z-S0031-risky-cd-cusersnguyenvdworkspacewt-nightly-git-m.md) | 2026-12-05 | risky | kept | infra | — | none | cd /c/Users/NguyenVD/workspace/wt-nightly; git merge --abort; cd ../me |
| [S0030](entries/2026-12-03T203519Z-S0030-risky-cd-cusersnguyenvdworkspacemechops-platform.md) | 2026-12-03 | risky | kept | infra | — | none | cd /c/Users/NguyenVD/workspace/mechops-platform; gh pr merge 7 --squas |
| [S0029](entries/2026-12-03T201428Z-S0029-risky-cd-cusersnguyenvdworkspacemechops-platform.md) | 2026-12-03 | risky | kept | infra | — | none | cd /c/Users/NguyenVD/workspace/mechops-platform; grep -n analyze mo |
| [S0028](entries/2026-12-03T195159Z-S0028-risky-cd-cusersnguyenvdworkspacemechops-platform.md) | 2026-12-03 | risky | kept | infra | — | none | cd /c/Users/NguyenVD/workspace/mechops-platform; grep -o 2026-12-03T1 |
| [S0027](entries/2026-12-02T162200Z-S0027-risky-docker-compose--f-docker-composedevyml---p.md) | 2026-12-02 | risky | kept | infra | — | PRV-01 | docker compose -f docker-compose.dev.yml --profile it rm -sfv postgres |
| [S0026](entries/2026-12-01T144542Z-S0026-risky-git-checkout--q-docstest-statusjson-docste.md) | 2026-12-01 | risky | kept | infra | — | none | git checkout -q docs/test-status.json docs/test-status.md 2>/dev/null; |
| [S0025](entries/2026-11-10T142655Z-S0025-risky-gh-pr-merge-7---squash---delete-branchfals.md) | 2026-11-10 | risky | kept | infra | — | none | gh pr merge 7 --squash --delete-branch=false 2>&1 | tail -1; gh pr vie |
| [S0024](entries/2026-11-09T171513Z-S0024-risky-pcusersnguyenvdappdatalocaltempclaudebb657.md) | 2026-11-09 | risky | kept | infra | — | none | P=C:/Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f69 |
| [S0023](entries/2026-11-09T080304Z-S0023-decision-bo-plan-m1-contract-v01.md) | 2026-11-09 | decision | kept | flow | — | ADR-0019 | Bo plan m1-contract-v01 |
| [S0022](entries/2026-11-09T075228Z-S0022-risky-set--e-scusersnguyenvdappdatalocaltempclau.md) | 2026-11-09 | risky | kept | infra | — | none | set -e; S=/c/Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187 |
| [S0021](entries/2026-11-08T155204Z-S0021-risky-mo-check-commit---range-origindevelophead.md) | 2026-11-08 | risky | kept | infra | — | none | ./mo check-commit --range origin/develop..HEAD 2>&1 | tail -2; git wor |
| [S0020](entries/2026-11-08T155123Z-S0020-risky-wmechops-verify-rm--rf-git-worktree-add--q.md) | 2026-11-08 | risky | kept | infra | — | none | W=../mechops-verify && rm -rf  && git worktree add -q  HEAD && cd |
| [S0019](entries/2026-11-08T052155Z-S0019-risky-scusersnguyenvdappdatalocaltempclaudebb657.md) | 2026-11-08 | risky | kept | infra | — | none | S=C:/Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f69 |
| [S0018](entries/2026-11-08T052132Z-S0018-risky-scusersnguyenvdappdatalocaltempclaudebb657.md) | 2026-11-08 | risky | kept | infra | — | dòng CLAUDE.md cấm ghi công AI + tools/checks/commit_msg.py | S=C:/Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f69 |
| [S0017](entries/2026-11-08T052059Z-S0017-risky-scusersnguyenvdappdatalocaltempclaudebb657.md) | 2026-11-08 | risky | reverted | infra | — | none | S=C:/Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f69 |
| [S0016](entries/2026-11-08T052008Z-S0016-risky-set--e-bcusersnguyenvdwsl-backup-mkdir--p.md) | 2026-11-08 | risky | kept | infra | — | none | set -e; B=/c/Users/NguyenVD/wsl-backup; mkdir -p  && cd  && rm -rf |
| [S0014](entries/2026-09-01T062319Z-S0014-decision-dev-moi-vibe-khong-chan-phien-chan-ba-lo-c.md) | 2026-09-01 | decision | kept | flow | — | Makefile check-merge + trace.py check_no_skip + trace.py check_deleted_plans + session-start.sh tu bat hook | Dev moi vibe: khong chan phien, chan ba lo cu the |
| [S0013](entries/2026-09-01T035545Z-S0013-risky-git-checkout----docstest-statusjson-docste.md) | 2026-09-01 | risky | reverted | infra | — | none — hook bao dung, day la rm -rf that | git checkout -- docs/test-status.json docs/test-status.md && rm -rf d |
| [S0012](entries/2026-08-25T194921Z-S0012-risky-cd-cusersanhnd0904workspacemechops-docker.md) | 2026-08-25 | risky | kept | infra | — | trace.py check_exec_bits() — MUST_EXEC phai la 100755 | cd /c/Users/AnhND0904/workspace/MechOps ; docker compose -f docker-com |
| [S0011](entries/2026-08-25T193404Z-S0011-risky-cd-cusersanhnd0904workspacemechops-bash-mo.md) | 2026-08-25 | risky | reverted | infra | — | record-risky.sh: bo gia tri --why/--title/--promoted/-m... ; ma tran 24 ca | cd /c/Users/AnhND0904/workspace/MechOps ; bash ./mo steer close S0010 |
| [S0010](entries/2026-08-25T193137Z-S0010-risky-cd-cusersanhnd0904workspacemechops-git-add.md) | 2026-08-25 | risky | reverted | infra | — | record-risky.sh: scan=${cmd%%<<*} + _lib.sh json_str xu ly dau escape; ma tran 20 ca trong scratchpad | cd /c/Users/AnhND0904/workspace/MechOps ; git add -A ; git commit -F - |
| [S0009](entries/2026-08-25T191339Z-S0009-decision-contract-noi-plan-vao-specs-bang-thu-may-k.md) | 2026-08-25 | decision | kept | specs | — | tools/checks/contract_touch.py + buoc CI 'specs/ doi phai co plan khai truoc' | contract: noi plan vao specs bang thu may kiem duoc |
| [S0008](entries/2026-08-25T184817Z-S0008-decision-bo-sung-format-quyet-dinh-dong-bo-nhieu-nh.md) | 2026-08-25 | decision | kept | flow | — | trace.py: enum + decision bat buoc; next.py: pha CAN NGUOI QUYET; pr.yml: chot chan .steering khong lech | Bo sung format quyet dinh, dong bo nhieu nhanh, va triage plan treo |
| [S0007](entries/2026-08-25T182903Z-S0007-wrong-xoa-plan-m1-provisioning-mot-phien-plan-bi.md) | 2026-08-25 | wrong | kept | flow | — | ./mo steer plan abandon + trace: supersedes phai tro plan co that + CLAUDE.md cam xoa thu muc plan | Xoa plan m1-provisioning — mot phien plan bien mat khong dau vet |
| [S0006](entries/2026-08-25T182805Z-S0006-risky-cd-cusersanhnd0904workspacemechops-docker.md) | 2026-08-25 | risky | kept | infra | — | none | cd /c/Users/AnhND0904/workspace/MechOps ; docker compose -f docker-com |
| [S0005](entries/2026-08-25T182714Z-S0005-risky-cd-cusersanhnd0904workspacemechops-docker.md) | 2026-08-25 | risky | kept | infra | — | none — test trong ban sao, khong co gi de nang len | cd /c/Users/AnhND0904/workspace/MechOps ; docker compose -f docker-com |
| [S0004](entries/2026-08-25T181248Z-S0004-decision-ten-file-steering-gan-moc-thoi-gian-utc-o.md) | 2026-08-25 | decision | kept | flow | — | trace.py: moc trong ten file phai khop date: — CI do neu doi ten tay | Ten file steering gan moc thoi gian UTC o dau |
| [S0003](entries/2026-08-23T085925Z-S0003-risky-cd-cusersanhnd0904workspacemechopsnrm--rf.md) | 2026-08-23 | risky | reverted | infra | — | none — tracker da co hook chan ghi tay, day chi la don du lieu gia lap | cd /c/Users/AnhND0904/workspace/MechOps/nrm -rf docs/evidence/ci/2026- |
| [S0002](entries/2026-08-23T063717Z-S0002-discovery-4-skill-co-frontmatter-yaml-khong-hop-le-m.md) | 2026-08-23 | discovery | kept | flow | — | trace.py check_frontmatter() — CI bat thay vi dua vao may man | 4 skill co frontmatter YAML khong hop le ma van chay |
| [S0001](entries/2026-08-23T063715Z-S0001-wrong-golangci-lint-chay-duoc-voi-trong-gowork.md) | 2026-08-23 | wrong | reverted | infra | — | none — da co chu thich canh GO_PKGS trong Makefile:8 | golangci-lint chay duoc voi ./... trong go.work |
