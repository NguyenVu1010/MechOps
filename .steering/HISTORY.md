# .steering — dòng thời gian

> ⚙️ Sinh bởi `tools/steering/steer.py` — **không sửa tay**. Trạng thái hiện tại: `INDEX.md`.
> 292 sự việc · plan · cổng chốt · mục nhật ký · ADR, mới nhất trên đầu

| Mốc (UTC) | Loại | Việc |
|---|---|---|
| `2026-12-30T09:08:23Z` | risky | đóng [S0111](entries/2026-12-30T090801Z-S0111-risky-cd-cusersnguyenvdworkspacemechops-export-m.md) **kept** → none |
| `2026-12-30T09:08:01Z` | risky | mở [S0111](entries/2026-12-30T090801Z-S0111-risky-cd-cusersnguyenvdworkspacemechops-export-m.md) — cd /c/Users/NguyenVD/workspace/MechOps; export MSYS_NO_PATHCONV=1; doc |
| `2026-12-30T08:43:32Z` | decision | đóng [S0110](entries/2026-12-30T082842Z-S0110-decision-amp-05-bat-lai-ban-do-bang-giao-dien-setti.md) **kept** → AMP-05 |
| `2026-12-30T08:28:42Z` | decision | mở [S0110](entries/2026-12-30T082842Z-S0110-decision-amp-05-bat-lai-ban-do-bang-giao-dien-setti.md) — AMP-05 bật lại bản đồ bằng giao diện Settings, trình duyệt fantoccini theo ADR-0031 · **quyết định:** Không viết ADR mới: ADR-0031 (accepted) đã chọn fantoccini + Chromium headless + chromedriver cho E2E, chỉ trong e2e/. Bài AMP-05 đăng nhập dashboard thật (build từ bản clone platform, docker/dashboard.Dockerfile), vào Settings, bấm 'Dùng bản đồ này' ở dòng kho-1, chờ dấu 'Đang dùng', rồi /map phải chọn sẵn kho-1. Chromium + chromedriver chạy trong service riêng x-browser (Debian bookworm ghim digest) thay vì nhét vào image runner (image runner là dev.Dockerfile của robotics-backend); vẫn đúng công cụ ADR-0031 chọn. |
| `2026-12-30T06:56:33Z` | decision | đóng [S0109](entries/2026-12-30T062117Z-S0109-decision-giu-amcl-amp-05-do-sau-khi-robot-quay-tai.md) **kept** → AMP-05, AMP-08 |
| `2026-12-30T06:56:29Z` | decision | đóng [S0108](entries/2026-12-29T180110Z-S0108-decision-e2e-siet-theo-spec-guardian-truoc-pr-repo.md) **kept** → EXP-01, EXP-02, AMP-05 |
| `2026-12-30T06:21:17Z` | decision | mở [S0109](entries/2026-12-30T062117Z-S0109-decision-giu-amcl-amp-05-do-sau-khi-robot-quay-tai.md) — Giữ AMCL; AMP-05 đo sau khi robot quay tại chỗ một vòng · **quyết định:** Founder (2026-12-30): giữ AMCL, bỏ nomotion ở agent (AMP-08 còn phần chặn pose khi nạp); E2E AMP-05 cho mỗi robot quay tại chỗ một vòng (action spin của Nav2) trước khi đo, catalog ghi rõ. Thay AMCL bằng slam_toolbox localization (lưu pose graph từng robot) là ADR sau. |
| `2026-12-29T18:01:10Z` | decision | mở [S0108](entries/2026-12-29T180110Z-S0108-decision-e2e-siet-theo-spec-guardian-truoc-pr-repo.md) — E2E siết theo spec-guardian trước PR repo chính · **quyết định:** AMP-05: chờ SSE active-map coordMapId kho-1 version 1; GET /v1/active-map trước và sau khởi động lại so đúng trường. EXP-01: bản sao source coord, coordVersion 1; catalog ghi rõ trung vị (đúng clarify 8 của plan explore-e2e, không siết p90 vì p90 0,16 m với bản gộp đúng theo ADR-0037). EXP-02: POST /v1/scans phải trả frame, tin scan state mang đúng frame đó; vị trí đo từ pose đầu theo frame phiên, pose đó ≤ 20 s sau khi mở phiên (thêm vào catalog), thay cho bỏ mù 20 s. |
| `2026-12-29T17:55:29Z` | discovery | đóng [S0107](entries/2026-12-29T142708Z-S0107-discovery-e2e-luot-37-do-amp-05-vi-slam-troi-o-kho-2.md) **kept** → AMP-08 |
| `2026-12-29T14:27:08Z` | discovery | mở [S0107](entries/2026-12-29T142708Z-S0107-discovery-e2e-luot-37-do-amp-05-vi-slam-troi-o-kho-2.md) — E2E lượt 37 đỏ AMP-05 vì SLAM trôi ở kho-2, lần thứ ba · **quyết định:** Giống S0103: AMCL mồi tại vị trí SLAM cuối đã trôi, robot đứng yên nên AMCL không sửa. Không phải hồi quy. Chạy lại cùng mã một lần. Lần thứ ba (lượt 30, 35, 37) nên đề xuất founder sửa tận gốc: sau khi đổi bản đồ, probe gọi AMCL request_nomotion_update để định vị lại khi robot đứng yên, kèm test ID mới. |
| `2026-12-29T12:59:18Z` | risky | đóng [S0106](entries/2026-12-29T125905Z-S0106-risky-cd-cusersnguyenvdworkspacemechops-agent-ex.md) **kept** → none |
| `2026-12-29T12:59:05Z` | risky | mở [S0106](entries/2026-12-29T125905Z-S0106-risky-cd-cusersnguyenvdworkspacemechops-agent-ex.md) — cd /c/Users/NguyenVD/workspace/mechops-agent && export MSYS_NO_PATHCON |
| `2026-12-29T12:24:48Z` | decision | đóng [S0105](entries/2026-12-27T053104Z-S0105-decision-vong-sua-code-review-truoc-pr-vao-develop.md) **kept** → APP-13, EXP-04, EXP-11, APP-16 |
| `2026-12-27T05:31:04Z` | decision | mở [S0105](entries/2026-12-27T053104Z-S0105-decision-vong-sua-code-review-truoc-pr-vao-develop.md) — Vòng sửa code review trước PR vào develop: các điểm tự quyết · **quyết định:** Giữ S0024: bản đồ không có initialPose vẫn dùng vị trí cuối dù khác frame (các bản đồ cùng một khu), chỉ quên khi mất ROS hay đổi chế độ. Map tới lúc đang khám phá: tắt explore rồi chuyển, không trả busy (robot đang khám phá vẫn phải nhận được bản đồ khi kích hoạt hay nối lại). APP-16 ghi đè env chỉ thêm ghi chú phiên bản asyncapi, founder xác nhận trong PR. Cảnh báo khi gia hạn cert gói bị từ chối lặp lại: chưa thêm mã alarm (đụng specs), để founder. Platform từ chối gia hạn cho robot đã cài xong khi deployment failed/cancelled: bug thật, sửa thành vế APP-13 |
| `2026-12-27T04:57:17Z` | risky | đóng [S0104](entries/2026-12-27T045649Z-S0104-risky-cd-cusersnguyenvdworkspacemechops-grep--n.md) **kept** → none |
| `2026-12-27T04:56:49Z` | risky | mở [S0104](entries/2026-12-27T045649Z-S0104-risky-cd-cusersnguyenvdworkspacemechops-grep--n.md) — cd /c/Users/NguyenVD/workspace/MechOps; grep -n rm -rf tools/e2e.sh; |
| `2026-12-23T06:38:24Z` | triage | xem lại và **giữ** plan [explore-e2e](plans/explore-e2e/) — Không bị vượt: 6/6 task, 3/3 test ID (EXP-01, EXP-02, AMP-05) xanh ngay trong plan này, E2E lượt 36. Plan đóng khi founder mở PR feat/slam-e2e và merge; nhánh đã push, chưa PR theo quyết định 'Push ngay' (không PR, không merge). |
| `2026-12-23T06:37:04Z` | discovery | đóng [S0082](entries/2026-12-20T065140Z-S0082-discovery-goi-slam-mapping-khong-nhan-vi-tri-gan-lid.md) **kept** → ADR-0046, SLM-34 |
| `2026-12-23T00:00:00Z` | ADR | [ADR-0046: Gói slam-mapping lấy vị trí lidar so với IMU từ `/tf_static` của từng robot](../docs/adr/0046-vi-tri-lidar-tu-tf-static.md) · accepted |
| `2026-12-22T19:44:01Z` | discovery | đóng [S0103](entries/2026-12-22T194351Z-S0103-discovery-e2e-luot-35-do-vi-slam-troi-trong-mo-phong.md) **kept** → none |
| `2026-12-22T19:43:51Z` | discovery | mở [S0103](entries/2026-12-22T194351Z-S0103-discovery-e2e-luot-35-do-vi-slam-troi-trong-mo-phong.md) — E2E lượt 35 đỏ vì SLAM trôi trong mô phỏng, không phải probe S0038 · **quyết định:** Chạy lại cùng mã: lượt 36 xanh cả ba. Lượt 35 tường dày p90 0,16 m (kho-1) và 0,29 m (kho-2), lượt 36 chỉ 0,05 m; lệch xuất phát kho-2 bằng vị trí SLAM cuối kho-1 vì AMCL mồi tại đó và robot đứng yên. Ghi nhận E2E nhạy với SLAM trôi (như lượt 30); chưa đổi ngưỡng |
| `2026-12-22T18:50:55Z` | risky | đóng [S0102](entries/2026-12-22T182807Z-S0102-risky-cd-cusersnguyenvdworkspacemechops-export-m.md) **kept** → none |
| `2026-12-22T18:28:07Z` | risky | mở [S0102](entries/2026-12-22T182807Z-S0102-risky-cd-cusersnguyenvdworkspacemechops-export-m.md) — cd /c/Users/NguyenVD/workspace/MechOps; export MSYS_NO_PATHCONV=1; X= |
| `2026-12-22T15:25:26Z` | wrong | đóng [S0101](entries/2026-12-22T151654Z-S0101-wrong-tra-slamtoolbox-ve-02-m-02-rad-nguong-01-n.md) **kept** → none |
| `2026-12-22T15:25:20Z` | decision | đóng [S0100](entries/2026-12-22T150739Z-S0100-decision-adr-0045-khong-giao-hai-cum-sat-nhau-do-da.md) **kept** → ADR-0045 |
| `2026-12-22T15:25:13Z` | decision | đóng [S0099](entries/2026-12-22T145554Z-S0099-decision-exp-02-do-do-tre-anh-xem-truoc-sau-khi-ban.md) **kept** → EXP-02 |
| `2026-12-22T15:25:07Z` | decision | đóng [S0098](entries/2026-12-22T123031Z-S0098-decision-adr-0043-cam-cum-som-hon-de-ban-do-khong-d.md) **kept** → ADR-0043 |
| `2026-12-22T15:24:58Z` | decision | đóng [S0096](entries/2026-12-22T120928Z-S0096-decision-adr-0042-cam-cum-frontier-khi-robot-dung-y.md) **kept** → ADR-0042 |
| `2026-12-22T15:24:52Z` | decision | đóng [S0095](entries/2026-12-22T114450Z-S0095-decision-phan-cong-frontier-giua-cac-robot-trong-go.md) **kept** → ADR-0041 |
| `2026-12-22T15:24:46Z` | attempt | đóng [S0093](entries/2026-12-22T100428Z-S0093-attempt-luot-11-amp-05-con-lech-103-m-sau-adr-0040.md) **superseded** → ADR-0040 |
| `2026-12-22T15:24:37Z` | decision | đóng [S0092](entries/2026-12-22T094214Z-S0092-decision-luot-89-hai-loi-san-pham-tu-e2e-rbe-gui-ma.md) **kept** → EXP-01 |
| `2026-12-22T15:24:29Z` | wrong | đóng [S0091](entries/2026-12-22T091353Z-S0091-wrong-test-amp-05-khai-vi-tri-spawn-cho-phien-kh.md) **kept** → AMP-05 |
| `2026-12-22T15:24:23Z` | wrong | đóng [S0090](entries/2026-12-22T090115Z-S0090-wrong-sim-e2e-slamtoolbox-cua-mot-robot-dung-o-i.md) **kept** → EXP-01 |
| `2026-12-22T15:24:17Z` | wrong | đóng [S0089](entries/2026-12-22T085649Z-S0089-wrong-test-e2e-explore-doc-sai-platform-mapid-ri.md) **kept** → EXP-01 |
| `2026-12-22T15:24:11Z` | discovery | đóng [S0088](entries/2026-12-22T083227Z-S0088-discovery-e2e-3-robot-claude-code-dung-lenh-nen-khi.md) **kept** → none |
| `2026-12-22T15:24:06Z` | discovery | đóng [S0087](entries/2026-12-22T080822Z-S0087-discovery-o-c-day-lam-wsl-loi-io-giua-luc-build-imag.md) **kept** → none |
| `2026-12-22T15:24:00Z` | discovery | đóng [S0086](entries/2026-12-22T080811Z-S0086-discovery-vi-tri-that-cua-sim-world-headless-khong-p.md) **kept** → none |
| `2026-12-22T15:23:54Z` | risky | đóng [S0064](entries/2026-12-16T153556Z-S0064-risky-cd-cusersnguyenvdworkspacemechops-platform.md) **kept** → none |
| `2026-12-22T15:23:48Z` | risky | đóng [S0056](entries/2026-12-13T192003Z-S0056-risky-msysnopathconv1-wsl--e-bash--lc-cd-mntcuse.md) **kept** → none |
| `2026-12-22T15:23:43Z` | risky | đóng [S0055](entries/2026-12-13T191933Z-S0055-risky-msysnopathconv1-wsl--e-bash--lc-cd-mntcuse.md) **kept** → none |
| `2026-12-22T15:23:38Z` | risky | đóng [S0054](entries/2026-12-13T071255Z-S0054-risky-msysnopathconv1-wsl--e-bash--lc-cd-mntcuse.md) **kept** → none |
| `2026-12-22T15:16:54Z` | wrong | mở [S0101](entries/2026-12-22T151654Z-S0101-wrong-tra-slamtoolbox-ve-02-m-02-rad-nguong-01-n.md) — Trả slam_toolbox về 0,2 m / 0,2 rad: ngưỡng 0,1 nghi làm SLAM khớp vòng sai |
| `2026-12-22T15:07:39Z` | decision | mở [S0100](entries/2026-12-22T150739Z-S0100-decision-adr-0045-khong-giao-hai-cum-sat-nhau-do-da.md) — ADR-0045: không giao hai cụm sát nhau; độ dài cụm theo mép chưa biết · **quyết định:** Gói explore-maps: cụm cách cụm của robot khác ≤ 1 m không giao; độ dài cụm = ô chưa biết kề cụm |
| `2026-12-22T14:55:54Z` | decision | mở [S0099](entries/2026-12-22T145554Z-S0099-decision-exp-02-do-do-tre-anh-xem-truoc-sau-khi-ban.md) — EXP-02 đo độ trễ ảnh xem trước sau khi bản đồ đổi, không đo khoảng giữa hai ảnh · **quyết định:** Founder chọn (AskUserQuestion): bản đồ đổi (robot đi xa ≥ 0,3 m khỏi chỗ đứng lúc có ảnh trước) → ảnh mới ≤ 10 s; mọi robot cùng đứng thì không bắt có ảnh |
| `2026-12-22T12:30:31Z` | decision | mở [S0098](entries/2026-12-22T123031Z-S0098-decision-adr-0043-cam-cum-som-hon-de-ban-do-khong-d.md) — ADR-0043: cấm cụm sớm hơn để bản đồ không đứng yên quá 10 s · **quyết định:** Gói explore-maps: 10 s đứng yên hoặc 3 s đứng sát cụm còn → cấm cụm; không nới EXP-02 |
| `2026-12-22T12:14:13Z` | risky | đóng [S0097](entries/2026-12-22T121401Z-S0097-risky-cd-cusersnguyenvdworkspacemechops-export-m.md) **kept** → none |
| `2026-12-22T12:14:01Z` | risky | mở [S0097](entries/2026-12-22T121401Z-S0097-risky-cd-cusersnguyenvdworkspacemechops-export-m.md) — cd /c/Users/NguyenVD/workspace/MechOps; export MSYS_NO_PATHCONV=1; doc |
| `2026-12-22T12:09:28Z` | decision | mở [S0096](entries/2026-12-22T120928Z-S0096-decision-adr-0042-cam-cum-frontier-khi-robot-dung-y.md) — ADR-0042: cấm cụm frontier khi robot đứng yên 20 s · **quyết định:** Gói explore-maps cấm cụm với robot giữ nó 20 s mà đi < 0,3 m; robot không biết vị trí không được giao |
| `2026-12-22T11:44:50Z` | decision | mở [S0095](entries/2026-12-22T114450Z-S0095-decision-phan-cong-frontier-giua-cac-robot-trong-go.md) — Phân công frontier giữa các robot trong gói explore-maps (ADR-0041) · **quyết định:** Phương án C: gói giao cụm frontier cho từng robot, che frontier của robot khác trong /<ns>/explore_map; explore_lite vẫn dẫn đường |
| `2026-12-22T11:02:06Z` | risky | đóng [S0094](entries/2026-12-22T110017Z-S0094-risky-cd-cusersnguyenvdworkspacemechops-git-reve.md) **kept** → none |
| `2026-12-22T11:00:17Z` | risky | mở [S0094](entries/2026-12-22T110017Z-S0094-risky-cd-cusersnguyenvdworkspacemechops-git-reve.md) — cd /c/Users/NguyenVD/workspace/MechOps; git revert --no-edit ca55d4e > |
| `2026-12-22T10:04:28Z` | attempt | mở [S0093](entries/2026-12-22T100428Z-S0093-attempt-luot-11-amp-05-con-lech-103-m-sau-adr-0040.md) — Lượt 11: AMP-05 còn lệch 1,03 m sau ADR-0040; test ghi log kịch bản ra file và đo lệch theo từng chặng |
| `2026-12-22T09:42:14Z` | decision | mở [S0092](entries/2026-12-22T094214Z-S0092-decision-luot-89-hai-loi-san-pham-tu-e2e-rbe-gui-ma.md) — Lượt 8–9: hai lỗi sản phẩm từ E2E (rbe gửi map giữa phiên quét; probe coi lifecycle quá hạn là lỗi); e2e.sh giữ log cả lượt · **quyết định:** Sửa ở repo đội rồi chạy lại E2E; giữ tiêu chí ảnh xem trước 10 s, đo thêm trước khi bàn nới |
| `2026-12-22T09:13:53Z` | wrong | mở [S0091](entries/2026-12-22T091353Z-S0091-wrong-test-amp-05-khai-vi-tri-spawn-cho-phien-kh.md) — Test AMP-05 khai vị trí spawn cho phiên kho-2: khung kho-2 lệch quãng robot đã đi |
| `2026-12-22T09:01:15Z` | wrong | mở [S0090](entries/2026-12-22T090115Z-S0090-wrong-sim-e2e-slamtoolbox-cua-mot-robot-dung-o-i.md) — Sim E2E: slam_toolbox của một robot đứng ở inactive, explore_lite không có TF world→base_link |
| `2026-12-22T08:56:49Z` | wrong | mở [S0089](entries/2026-12-22T085649Z-S0089-wrong-test-e2e-explore-doc-sai-platform-mapid-ri.md) — Test E2E explore đọc sai platform: mapId riêng, map.robot là applied; p90 không phải tiêu chí |
| `2026-12-22T08:32:27Z` | discovery | mở [S0088](entries/2026-12-22T083227Z-S0088-discovery-e2e-3-robot-claude-code-dung-lenh-nen-khi.md) — E2E 3 robot: Claude Code dừng lệnh nền khi RAM Windows thấp; WSL 8 GB + dropcache |
| `2026-12-22T08:08:22Z` | discovery | mở [S0087](entries/2026-12-22T080822Z-S0087-discovery-o-c-day-lam-wsl-loi-io-giua-luc-build-imag.md) — Ổ C đầy làm WSL lỗi I/O giữa lúc build image ROS |
| `2026-12-22T08:08:11Z` | discovery | mở [S0086](entries/2026-12-22T080811Z-S0086-discovery-vi-tri-that-cua-sim-world-headless-khong-p.md) — Vị trí thật của sim: world headless không phát vị trí, cầu ros_gz mất tên model |
| `2026-12-22T08:07:51Z` | risky | đóng [S0085](entries/2026-12-22T075311Z-S0085-risky-cd-cusersnguyenvdworkspacemechopse2e-expor.md) **kept** → none |
| `2026-12-22T07:53:11Z` | risky | mở [S0085](entries/2026-12-22T075311Z-S0085-risky-cd-cusersnguyenvdworkspacemechopse2e-expor.md) — cd /c/Users/NguyenVD/workspace/MechOps/e2e; export MSYS_NO_PATHCONV=1; |
| `2026-12-22T07:15:10Z` | cổng | chốt `tasks.md` của [explore-e2e](plans/explore-e2e/) |
| `2026-12-22T07:15:07Z` | cổng | chốt `testcases.md` của [explore-e2e](plans/explore-e2e/) |
| `2026-12-22T07:15:03Z` | cổng | chốt `plan.md` của [explore-e2e](plans/explore-e2e/) |
| `2026-12-22T07:14:59Z` | GATE NGƯỜI | founder trả lời 10 câu clarify của [explore-e2e](plans/explore-e2e/) |
| `2026-12-22T07:14:59Z` | cổng | chốt `spec.md` của [explore-e2e](plans/explore-e2e/) |
| `2026-12-22T07:13:25Z` | plan | mở plan **[explore-e2e](plans/explore-e2e/)** · M3 · covers [EXP-01, EXP-02, AMP-05] |
| `2026-12-22T06:54:32Z` | risky | đóng [S0084](entries/2026-12-22T063543Z-S0084-risky-scusersnguyenvdappdatalocaltempclaudebb657.md) **kept** → none |
| `2026-12-22T06:35:43Z` | risky | mở [S0084](entries/2026-12-22T063543Z-S0084-risky-scusersnguyenvdappdatalocaltempclaudebb657.md) — S=C:/Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f691 |
| `2026-12-22T02:47:42Z` | risky | đóng [S0083](entries/2026-12-22T023829Z-S0083-risky-sleep-45-wsl--d-ubuntu-2404--u-root--e-bas.md) **kept** → none |
| `2026-12-22T02:38:29Z` | risky | mở [S0083](entries/2026-12-22T023829Z-S0083-risky-sleep-45-wsl--d-ubuntu-2404--u-root--e-bas.md) — sleep 45; wsl -d Ubuntu-24.04 -u root -e bash -c sync; echo 3 > /proc |
| `2026-12-22T00:00:00Z` | ADR | [ADR-0037: Nhiều robot tự khám phá và quét bản đồ mới; bản đồ đang dùng của tenant](../docs/adr/0037-kham-pha-tu-dong-nhieu-robot.md) · accepted; |
| `2026-12-22T00:00:00Z` | ADR | [ADR-0038: probe ros2 viết bằng Rust với `ros2-client` (thay ADR-0013)](../docs/adr/0038-probe-ros2-bang-rust.md) · accepted |
| `2026-12-22T00:00:00Z` | ADR | [ADR-0039: Gói explore-maps tự ghép bản đồ các robot theo vị trí xuất phát, bỏ map_merge](../docs/adr/0039-explore-maps-tu-ghep-ban-do.md) · accepted; |
| `2026-12-22T00:00:00Z` | ADR | [ADR-0040: Đặt bản đồ của robot theo cả vị trí của robot trong bản đồ SLAM lúc mở phiên](../docs/adr/0040-dat-ban-do-robot-theo-vi-tri-trong-ban-do-slam.md) · accepted |
| `2026-12-22T00:00:00Z` | ADR | [ADR-0041: Gói explore-maps phân công frontier cho từng robot, explore_lite chỉ thấy phần của mình](../docs/adr/0041-phan-cong-frontier-giua-cac-robot.md) · accepted; |
| `2026-12-22T00:00:00Z` | ADR | [ADR-0042: Robot đứng yên trên cụm frontier được giao thì cấm cụm đó với robot ấy](../docs/adr/0042-cam-cum-frontier-khi-robot-dung-yen.md) · accepted; |
| `2026-12-22T00:00:00Z` | ADR | [ADR-0043: Cấm cụm sau 10 s đứng yên, hoặc sau 3 s đứng sát cụm mà cụm vẫn còn](../docs/adr/0043-cam-cum-som-hon-khi-robot-toi-cum-ma-cum-van-con.md) · accepted; |
| `2026-12-22T00:00:00Z` | ADR | [ADR-0044: Chỉ giao cụm robot đi tới được; không che ô chưa biết kề cụm được giữ](../docs/adr/0044-chi-giao-cum-robot-toi-duoc.md) · accepted |
| `2026-12-22T00:00:00Z` | ADR | [ADR-0045: Không giao hai cụm sát nhau cho hai robot; đo độ dài cụm theo mép chưa biết](../docs/adr/0045-cum-sat-nhau-va-do-cum-theo-mep-chua-biet.md) · accepted |
| `2026-12-20T06:51:40Z` | discovery | mở [S0082](entries/2026-12-20T065140Z-S0082-discovery-goi-slam-mapping-khong-nhan-vi-tri-gan-lid.md) — Goi slam-mapping khong nhan vi tri gan lidar cua tung robot |
| `2026-12-20T06:35:36Z` | risky | đóng [S0081](entries/2026-12-20T062036Z-S0081-risky-cd-cusersnguyenvdworkspacemechops-packages.md) **kept** → none |
| `2026-12-20T06:20:36Z` | risky | mở [S0081](entries/2026-12-20T062036Z-S0081-risky-cd-cusersnguyenvdworkspacemechops-packages.md) — cd /c/Users/NguyenVD/workspace/mechops-packages/packages/slam-mapping; |
| `2026-12-20T06:16:35Z` | risky | đóng [S0080](entries/2026-12-20T055311Z-S0080-risky-cd-cusersnguyenvdworkspacemechops-packages.md) **kept** → none |
| `2026-12-20T06:16:32Z` | risky | đóng [S0079](entries/2026-12-20T055140Z-S0079-risky-cd-cusersnguyenvdworkspacemechops-platform.md) **kept** → none |
| `2026-12-20T05:53:11Z` | risky | mở [S0080](entries/2026-12-20T055311Z-S0080-risky-cd-cusersnguyenvdworkspacemechops-packages.md) — cd /c/Users/NguyenVD/workspace/mechops-packages; F=packages/slam-mappi |
| `2026-12-20T05:51:40Z` | risky | mở [S0079](entries/2026-12-20T055140Z-S0079-risky-cd-cusersnguyenvdworkspacemechops-platform.md) — cd /c/Users/NguyenVD/workspace/mechops-platform; W=/tmp/form; rm -rf $ |
| `2026-12-20T05:45:47Z` | GATE NGƯỜI | founder trả lời 8 câu clarify của [slam-live-sim-e2e](plans/slam-live-sim-e2e/) |
| `2026-12-20T05:45:47Z` | cổng | chốt `spec.md` của [slam-live-sim-e2e](plans/slam-live-sim-e2e/) |
| `2026-12-20T05:45:43Z` | plan | mở plan **[slam-live-sim-e2e](plans/slam-live-sim-e2e/)** · M3 · covers [SLM-01] |
| `2026-12-20T00:00:00Z` | ADR | [ADR-0036: Kết nối robot của hãng: probe cho từng hãng, MiR100 là robot đầu tiên](../docs/adr/0036-ket-noi-robot-cua-hang-mir100.md) · accepted |
| `2026-12-18T19:35:13Z` | risky | đóng [S0078](entries/2026-12-18T193414Z-S0078-risky-cd-cusersnguyenvdworkspacemechops-packages.md) **kept** → none |
| `2026-12-18T19:34:14Z` | risky | mở [S0078](entries/2026-12-18T193414Z-S0078-risky-cd-cusersnguyenvdworkspacemechops-packages.md) — cd /c/Users/NguyenVD/workspace/mechops-packages && cat tools/testtrack |
| `2026-12-18T03:17:14Z` | risky | đóng [S0077](entries/2026-12-18T031553Z-S0077-risky-cd-cusersnguyenvdworkspacemechops-packages.md) **kept** → none |
| `2026-12-18T03:15:53Z` | risky | mở [S0077](entries/2026-12-18T031553Z-S0077-risky-cd-cusersnguyenvdworkspacemechops-packages.md) — cd /c/Users/NguyenVD/workspace/mechops-packages/packages/slam-mapping/ |
| `2026-12-18T00:00:00Z` | ADR | [ADR-0034: Cách ly tenant giữa thành phần gói bằng CA trung gian theo tenant; cấu hình gói theo tenant đi vào env của thành phần](../docs/adr/0034-cach-ly-tenant-va-cau-hinh-goi.md) · accepted |
| `2026-12-18T00:00:00Z` | ADR | [ADR-0035: E2E của gói chạy bằng image ROS: compose và test Python, cạnh harness Rust](../docs/adr/0035-e2e-goi-co-image-ros.md) · accepted |
| `2026-12-17T19:30:45Z` | plan | **frozen** plan [slam-e2e-headless](plans/slam-e2e-headless/) — SLM-30 xanh trên 93970ba; spec-guardian PASS vòng 2, test-auditor PASS phần code, evidence đã ghi |
| `2026-12-17T19:30:41Z` | decision | đóng [S0075](entries/2026-12-17T192554Z-S0075-decision-slam-e2e-headless-gian-compose-python-can.md) **kept** → SLM-30, ADR-0035 |
| `2026-12-17T19:28:23Z` | risky | đóng [S0076](entries/2026-12-17T192743Z-S0076-risky-cd-cusersnguyenvdworkspacemechops-mdocker.md) **kept** → SLM-30 |
| `2026-12-17T19:27:43Z` | risky | mở [S0076](entries/2026-12-17T192743Z-S0076-risky-cd-cusersnguyenvdworkspacemechops-mdocker.md) — cd /c/Users/NguyenVD/workspace/MechOps; M=(docker compose -f e2e/compo |
| `2026-12-17T19:25:54Z` | decision | mở [S0075](entries/2026-12-17T192554Z-S0075-decision-slam-e2e-headless-gian-compose-python-can.md) — slam-e2e-headless: giàn compose + Python cần ADR-0035; thứ tự test khác testcases · **quyết định:** Viết ADR-0035 (E2E gói có image: compose + pyunit). Thứ tự trong test là đúng; testcases.md mục Thao tác hiểu theo thứ tự này. Thêm kiểm map.yaml (image, resolution) và digest hai file so metadata |
| `2026-12-17T19:22:08Z` | risky | đóng [S0074](entries/2026-12-17T192146Z-S0074-risky-cd-cusersnguyenvdworkspacemechops-packages.md) **kept** → SLM-31 |
| `2026-12-17T19:21:46Z` | risky | mở [S0074](entries/2026-12-17T192146Z-S0074-risky-cd-cusersnguyenvdworkspacemechops-packages.md) — cd /c/Users/NguyenVD/workspace/mechops-packages; cp packages/slam-mapp |
| `2026-12-17T19:09:22Z` | cổng | chốt `tasks.md` của [slam-e2e-headless](plans/slam-e2e-headless/) |
| `2026-12-17T19:09:18Z` | cổng | chốt `testcases.md` của [slam-e2e-headless](plans/slam-e2e-headless/) |
| `2026-12-17T19:09:15Z` | cổng | chốt `plan.md` của [slam-e2e-headless](plans/slam-e2e-headless/) |
| `2026-12-17T19:09:11Z` | GATE NGƯỜI | founder trả lời 3 câu clarify của [slam-e2e-headless](plans/slam-e2e-headless/) |
| `2026-12-17T19:09:11Z` | cổng | chốt `spec.md` của [slam-e2e-headless](plans/slam-e2e-headless/) |
| `2026-12-17T19:08:37Z` | plan | mở plan **[slam-e2e-headless](plans/slam-e2e-headless/)** · M3 · covers [SLM-30] |
| `2026-12-17T18:25:46Z` | risky | đóng [S0073](entries/2026-12-17T182533Z-S0073-risky-cd-cusersnguyenvdworkspacemechops-packages.md) **kept** → none |
| `2026-12-17T18:25:33Z` | risky | mở [S0073](entries/2026-12-17T182533Z-S0073-risky-cd-cusersnguyenvdworkspacemechops-packages.md) — cd /c/Users/NguyenVD/workspace/mechops-packages; git add docs/test-sta |
| `2026-12-17T18:18:50Z` | risky | đóng [S0072](entries/2026-12-17T181634Z-S0072-risky-cd-cusersnguyenvdworkspacemechops-packages.md) **kept** → SLM-29 |
| `2026-12-17T18:18:48Z` | risky | đóng [S0071](entries/2026-12-17T181603Z-S0071-risky-cd-cusersnguyenvdworkspacemechops-packages.md) **kept** → SLM-29 |
| `2026-12-17T18:16:34Z` | risky | mở [S0072](entries/2026-12-17T181634Z-S0072-risky-cd-cusersnguyenvdworkspacemechops-packages.md) — cd /c/Users/NguyenVD/workspace/mechops-packages; sed -i '/Keep retryin |
| `2026-12-17T18:16:03Z` | risky | mở [S0071](entries/2026-12-17T181603Z-S0071-risky-cd-cusersnguyenvdworkspacemechops-packages.md) — cd /c/Users/NguyenVD/workspace/mechops-packages; perl -0pi -e 's/( ech |
| `2026-12-17T15:21:18Z` | decision | đóng [S0070](entries/2026-12-17T151726Z-S0070-decision-adr-0033-o-e2e-ext-46-theo-goi-mau-sample.md) **kept** → none |
| `2026-12-17T15:17:26Z` | decision | mở [S0070](entries/2026-12-17T151726Z-S0070-decision-adr-0033-o-e2e-ext-46-theo-goi-mau-sample.md) — ADR-0033 ở e2e/: EXT-46 theo gói mẫu sample-task-handler, định danh e2e sang tiếng Anh · **quyết định:** E2E đi theo tên mới: build.sh -p sample-task-handler, harness kiểm binary sample-task-handler, bài bật gói id sample-task-handler với cert pkg-sample-task-handler và loại sample-task-handler.go-to. Định danh tiếng Việt khác trong e2e/ đổi sang tiếng Anh. Chuỗi trên dây đổi được vì gói mẫu chưa phát hành, chỉ E2E nội bộ dùng. |
| `2026-12-17T14:00:44Z` | wrong | đóng [S0069](entries/2026-12-17T140039Z-S0069-wrong-adr-0033-noi-tracker-khop-theo-tien-to-id.md) **kept** → none |
| `2026-12-17T14:00:39Z` | wrong | mở [S0069](entries/2026-12-17T140039Z-S0069-wrong-adr-0033-noi-tracker-khop-theo-tien-to-id.md) — ADR-0033 nói tracker khớp theo tiền tố ID — sai ở mechops-agent |
| `2026-12-17T13:17:49Z` | risky | đóng [S0068](entries/2026-12-17T131121Z-S0068-risky-cd-cusersnguyenvdworkspacemechops-packages.md) **kept** → none |
| `2026-12-17T13:11:21Z` | risky | mở [S0068](entries/2026-12-17T131121Z-S0068-risky-cd-cusersnguyenvdworkspacemechops-packages.md) — cd /c/Users/NguyenVD/workspace/mechops-packages/packages/slam-mapping/ |
| `2026-12-17T12:59:47Z` | risky | đóng [S0067](entries/2026-12-17T125526Z-S0067-risky-sc-usersnguyenvdappdatalocaltempclaudebb65.md) **kept** → none |
| `2026-12-17T12:55:26Z` | risky | mở [S0067](entries/2026-12-17T125526Z-S0067-risky-sc-usersnguyenvdappdatalocaltempclaudebb65.md) — S=C /Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f69 |
| `2026-12-17T12:39:50Z` | decision | đóng [S0066](entries/2026-12-17T123937Z-S0066-decision-quy-uoc-ten-tieng-anh-cho-moi-thanh-phan-u.md) **kept** → none |
| `2026-12-17T12:39:37Z` | decision | mở [S0066](entries/2026-12-17T123937Z-S0066-decision-quy-uoc-ten-tieng-anh-cho-moi-thanh-phan-u.md) — Quy ước tên tiếng Anh cho mọi thành phần ứng dụng; gói ban-do-slam đổi id thành slam-mapping · **quyết định:** Mọi định danh trong ứng dụng dùng tiếng Anh: id gói, thành phần manifest, thư mục, module, file, hàm, biến, khoá cấu hình, mã lỗi, tên container/image, chuỗi log và thông báo lỗi người dùng thấy; tên test slmNN_<english>. Giữ tiếng Việt: tài liệu, plan/spec/clarify trong .steering, mục steering, commit message, mô tả test ID trong catalog; comment trong mã nên tiếng Anh. Gói của ADR-0032 (ban-do-slam) có id slam-mapping; ADR-0032 bất biến nên giữ tên cũ trong văn bản, catalog nhóm U ghi chú đổi tên. Nhánh mechops-packages feat/ban-do-slam đổi thành feat/slam-mapping; tên plan .steering ban-do-slam giữ (tài liệu, không xoá thư mục plan) |
| `2026-12-17T00:00:00Z` | ADR | [ADR-0032: Pipeline bản đồ — gói `ban-do-slam`: robot stream cảm biến qua zenoh, SLAM tập trung bằng `graph_slam` trên máy edge, bản đồ 2D + mesh `.glb` vào robotics-backend rồi lên giao diện](../docs/adr/0032-pipeline-ban-do-slam-tap-trung.md) · accepted |
| `2026-12-17T00:00:00Z` | ADR | [ADR-0033: Định danh trong mã bằng tiếng Anh, tài liệu vẫn tiếng Việt](../docs/adr/0033-dinh-danh-trong-ma-bang-tieng-anh.md) · accepted |
| `2026-12-16T18:30:38Z` | decision | đóng [S0065](entries/2026-12-16T183032Z-S0065-decision-graphslam-dev-rieng-goi-ban-do-slam-dung-i.md) **kept** → ADR-0032 |
| `2026-12-16T18:30:32Z` | decision | mở [S0065](entries/2026-12-16T183032Z-S0065-decision-graphslam-dev-rieng-goi-ban-do-slam-dung-i.md) — graph_slam dev riêng; gói ban-do-slam dùng image ghim digest, giao diện theo semver của graph_slam · **quyết định:** graph_slam (../graph_slam) không chứa mã hay khái niệm MechOps. MechOps dùng image runtime của nó ghim theo digest trong manifest gói ban-do-slam (mechops-packages). Giao diện: vào /lidar/points, /imu/data, /wheel/odom (/gnss/fix), namespace theo robot, overlay YAML; ra /mss/save → .pcd + quỹ đạo keyframe, frame map; đổi giao diện là major. Contract test ở mechops-packages chạy image đã ghim trên bag ghi sẵn. Ghép nhiều robot và quét thêm bản đồ cũ làm ở bộ xuất Open3D của gói tới khi graph_slam có multi-session (backlog L25). License graph_slam phải có trước khi phát hành gói |
| `2026-12-16T15:52:11Z` | risky | đóng [S0063](entries/2026-12-16T153024Z-S0063-risky-cd-cusersnguyenvdworkspacemechops-platform.md) **kept** → none |
| `2026-12-16T15:52:08Z` | risky | đóng [S0062](entries/2026-12-16T152406Z-S0062-risky-cd-cusersnguyenvdworkspacemechops-platform.md) **kept** → none |
| `2026-12-16T15:35:56Z` | risky | mở [S0064](entries/2026-12-16T153556Z-S0064-risky-cd-cusersnguyenvdworkspacemechops-platform.md) — cd /c/Users/NguyenVD/workspace/mechops-platform && docker compose -f d |
| `2026-12-16T15:30:24Z` | risky | mở [S0063](entries/2026-12-16T153024Z-S0063-risky-cd-cusersnguyenvdworkspacemechops-platform.md) — cd /c/Users/NguyenVD/workspace/mechops-platform && docker compose -f d |
| `2026-12-16T15:24:06Z` | risky | mở [S0062](entries/2026-12-16T152406Z-S0062-risky-cd-cusersnguyenvdworkspacemechops-platform.md) — cd /c/Users/NguyenVD/workspace/mechops-platform && t=/tmp/tmp.qHIgpvzJrC && g |
| `2026-12-16T15:12:23Z` | risky | đóng [S0061](entries/2026-12-16T151140Z-S0061-risky-msysnopathconv1-timeout-300-wsl--e-bash--c.md) **kept** → none |
| `2026-12-16T15:11:40Z` | risky | mở [S0061](entries/2026-12-16T151140Z-S0061-risky-msysnopathconv1-timeout-300-wsl--e-bash--c.md) — MSYS_NO_PATHCONV=1 timeout 300 wsl -e bash -c 'docker rm 02a5e9e3c8ae |
| `2026-12-16T06:26:04Z` | risky | đóng [S0060](entries/2026-12-16T062303Z-S0060-risky-rm--rf-targettmpplan-git-add-agent-docker.md) **kept** → none |
| `2026-12-16T06:23:03Z` | risky | mở [S0060](entries/2026-12-16T062303Z-S0060-risky-rm--rf-targettmpplan-git-add-agent-docker.md) — rm -rf target/tmp/plan && git add agent/ docker-compose.dev.yml docs/p |
| `2026-12-16T06:04:54Z` | wrong | đóng [S0059](entries/2026-12-16T060446Z-S0059-wrong-adr-0031-viet-context-tu-ban-develop-cu-cu.md) **kept** → none |
| `2026-12-16T06:04:46Z` | wrong | mở [S0059](entries/2026-12-16T060446Z-S0059-wrong-adr-0031-viet-context-tu-ban-develop-cu-cu.md) — ADR-0031 viết Context từ bản develop cũ của platform ở máy · **quyết định:** Sửa Context và bảng hợp đồng của ADR-0031 trước khi đẩy (chưa push, chưa ai đọc). Quy tắc: khảo sát repo đội luôn từ origin/<nhánh> sau git fetch. |
| `2026-12-16T00:00:00Z` | ADR | [ADR-0030: E2E ở repo chính — harness Rust điều phối tiến trình thật, làm hai bước (API trước, giao diện sau)](../docs/adr/0030-e2e-repo-chinh.md) · accepted |
| `2026-12-16T00:00:00Z` | ADR | [ADR-0031: E2E bước 2 — trọn chuỗi Kho gói → deployment → máy edge, cert gói do agent xin hộ, trình duyệt bằng fantoccini](../docs/adr/0031-e2e-buoc-2-tron-chuoi.md) · accepted |
| `2026-12-15T18:58:29Z` | plan | **frozen** plan [v2-e2e](plans/v2-e2e/) — bước 1 ADR-0030 xong: khung E2E + EXT-46 xanh |
| `2026-12-15T18:58:24Z` | decision | đóng [S0058](entries/2026-12-15T185623Z-S0058-decision-v2-e2e-khung-e2e-rust-dau-tien-o-repo-chin.md) **kept** → EXT-46 |
| `2026-12-15T18:56:23Z` | decision | mở [S0058](entries/2026-12-15T185623Z-S0058-decision-v2-e2e-khung-e2e-rust-dau-tien-o-repo-chin.md) — v2-e2e: khung E2E Rust đầu tiên ở repo chính và bài EXT-46 (ADR-0030 bước 1) · **quyết định:** (1) e2e/ là crate Rust riêng; runner dựng từ dev.Dockerfile robotics-backend, gắn robotics-backend ở /w (volume target dùng chung giữ đường dẫn tuyệt đối — gắn /rb làm cache vỡ), mechops-packages ở /pk; Postgres + EMQX (emqx.env của robotics-backend) trong compose mechops-e2e. ./mo e2e chạy tools/e2e.sh trên host; output vào track.py --cargo (port parser cargo từ robotics-backend; không --nocapture vì println chen vào dòng 'test ... ok'). (2) Bài ext46_bat_doi_go_goi_qua_api: tenant mới mỗi lượt (e2e<giây>) vì Postgres giữ dữ liệu và bản đồ phải là xuong-1@1; trước khi bật chờ log kernel package.not_enabled của goi-mau; robot-000 bước 300 ms đuổi robot-001 bước 700 ms để có tranh chấp thật (bản đầu cùng tốc độ: đột biến M2 sống); người quan sát lease theo luật EXT-13..16 cộng vị trí thật từ stdout sim-robot, vi phạm thì dừng ngay; kernel chỉ 'migrate xong' một lần. (3) LỆCH PLAN đã lock: spec ghi 'goi.di-toi' (gõ nhầm, đúng là goi-mau.di-toi); testcases ghi tenant 'e2e' (thực tế e2e<giây>); bỏ chờ /plan vì /plan không liệt kê robot rảnh (lượt đỏ đầu tiên là lỗi harness này). |
| `2026-12-15T18:31:05Z` | cổng | chốt `tasks.md` của [v2-e2e](plans/v2-e2e/) |
| `2026-12-15T18:31:03Z` | cổng | chốt `testcases.md` của [v2-e2e](plans/v2-e2e/) |
| `2026-12-15T18:31:00Z` | cổng | chốt `plan.md` của [v2-e2e](plans/v2-e2e/) |
| `2026-12-15T18:30:58Z` | GATE NGƯỜI | founder trả lời 3 câu clarify của [v2-e2e](plans/v2-e2e/) |
| `2026-12-15T18:30:58Z` | cổng | chốt `spec.md` của [v2-e2e](plans/v2-e2e/) |
| `2026-12-15T18:30:27Z` | plan | mở plan **[v2-e2e](plans/v2-e2e/)** · M3 · covers [EXT-46] |
| `2026-12-14T09:53:08Z` | risky | đóng [S0057](entries/2026-12-14T095259Z-S0057-risky-grep--n-pub-async-fn-clean--a20-cratesrbe.md) **kept** → none |
| `2026-12-14T09:52:59Z` | risky | mở [S0057](entries/2026-12-14T095259Z-S0057-risky-grep--n-pub-async-fn-clean--a20-cratesrbe.md) — grep -n pub async fn clean -A20 crates/rbe-service/tests/common/pkg. |
| `2026-12-13T19:20:03Z` | risky | mở [S0056](entries/2026-12-13T192003Z-S0056-risky-msysnopathconv1-wsl--e-bash--lc-cd-mntcuse.md) — MSYS_NO_PATHCONV=1 wsl -e bash -lc cd /mnt/c/Users/NguyenVD/workspace |
| `2026-12-13T19:19:33Z` | risky | mở [S0055](entries/2026-12-13T191933Z-S0055-risky-msysnopathconv1-wsl--e-bash--lc-cd-mntcuse.md) — MSYS_NO_PATHCONV=1 wsl -e bash -lc cd /mnt/c/Users/NguyenVD/workspace |
| `2026-12-13T07:12:55Z` | risky | mở [S0054](entries/2026-12-13T071255Z-S0054-risky-msysnopathconv1-wsl--e-bash--lc-cd-mntcuse.md) — MSYS_NO_PATHCONV=1 wsl -e bash -lc cd /mnt/c/Users/NguyenVD/workspace |
| `2026-12-13T00:00:00Z` | ADR | [ADR-0029: Robotics-backend bản 2 — kernel chỉ là interface, mọi chức năng (kể cả điều phối, điều hướng) là gói](../docs/adr/0029-package-api-robotics-backend.md) · accepted |
| `2026-12-12T15:47:01Z` | risky | đóng [S0053](entries/2026-12-12T154651Z-S0053-risky-git-push--q---force-with-lease-origin-docs.md) **kept** → none |
| `2026-12-12T15:46:51Z` | risky | mở [S0053](entries/2026-12-12T154651Z-S0053-risky-git-push--q---force-with-lease-origin-docs.md) — git push -q --force-with-lease origin docs/catalog-pln02 2>&1 | grep - |
| `2026-12-12T15:46:38Z` | risky | đóng [S0052](entries/2026-12-12T154602Z-S0052-risky-git-stash--u--q-git-rebase-origindevelop-2.md) **kept** → none |
| `2026-12-12T15:46:36Z` | risky | đóng [S0051](entries/2026-12-12T154551Z-S0051-risky-git-fetch--q-origin-git-log---oneline--3-o.md) **kept** → none |
| `2026-12-12T15:46:02Z` | risky | mở [S0052](entries/2026-12-12T154602Z-S0052-risky-git-stash--u--q-git-rebase-origindevelop-2.md) — git stash -u -q && git rebase origin/develop 2>&1 | tail -3; git diff |
| `2026-12-12T15:45:51Z` | risky | mở [S0051](entries/2026-12-12T154551Z-S0051-risky-git-fetch--q-origin-git-log---oneline--3-o.md) — git fetch -q origin && git log --oneline -3 origin/develop && git reba |
| `2026-12-10T14:10:29Z` | risky | đóng [S0050](entries/2026-12-10T141020Z-S0050-risky-for-d-in-2026-12-10t133554z-c7ab026-2026-1.md) **kept** → none |
| `2026-12-10T14:10:20Z` | risky | mở [S0050](entries/2026-12-10T141020Z-S0050-risky-for-d-in-2026-12-10t133554z-c7ab026-2026-1.md) — for d in 2026-12-10T133554Z-c7ab026 2026-12-10T133608Z-c7ab026 2026-12 |
| `2026-12-10T09:31:53Z` | risky | đóng [S0049](entries/2026-12-10T093057Z-S0049-risky-cd-c-usersnguyenvdappdatalocaltempclaudebb.md) **kept** → none |
| `2026-12-10T09:30:57Z` | risky | mở [S0049](entries/2026-12-10T093057Z-S0049-risky-cd-c-usersnguyenvdappdatalocaltempclaudebb.md) — cd C /Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f69 |
| `2026-12-10T05:21:00Z` | risky | đóng [S0048](entries/2026-12-10T051937Z-S0048-risky-rm--rf-docsevidenceci2026-12-10t051146z-84.md) **kept** → none |
| `2026-12-10T05:19:37Z` | risky | mở [S0048](entries/2026-12-10T051937Z-S0048-risky-rm--rf-docsevidenceci2026-12-10t051146z-84.md) — rm -rf docs/evidence/ci/2026-12-10T051146Z-84b06dd; timeout 900 docker |
| `2026-12-09T15:30:44Z` | risky | đóng [S0047](entries/2026-12-09T153037Z-S0047-risky-sed--i-scargo-test---workspace---locked.md) **kept** → none |
| `2026-12-09T15:30:37Z` | risky | mở [S0047](entries/2026-12-09T153037Z-S0047-risky-sed--i-scargo-test---workspace---locked.md) — sed -i 's/cargo test --workspace --locked --features integration 2>&1/ |
| `2026-12-09T14:37:16Z` | risky | đóng [S0046](entries/2026-12-09T143652Z-S0046-risky-git-fetch--q-origin-git-switch--q-chorefre.md) **kept** → none |
| `2026-12-09T14:36:52Z` | risky | mở [S0046](entries/2026-12-09T143652Z-S0046-risky-git-fetch--q-origin-git-switch--q-chorefre.md) — git fetch -q origin && git switch -q chore/freeze-m3-coord-lease && gi |
| `2026-12-09T12:54:59Z` | risky | đóng [S0045](entries/2026-12-09T125240Z-S0045-risky-cd-cusersnguyenvdworkspace-test--e-mechops.md) **kept** → none |
| `2026-12-09T12:52:40Z` | risky | mở [S0045](entries/2026-12-09T125240Z-S0045-risky-cd-cusersnguyenvdworkspace-test--e-mechops.md) — cd /c/Users/NguyenVD/workspace && test ! -e mechops-packages && mkdir |
| `2026-12-09T12:05:42Z` | risky | đóng [S0044](entries/2026-12-09T120323Z-S0044-risky-rm--rf-docsevidenceci2026-12-09t115935z-15.md) **kept** → none |
| `2026-12-09T12:03:23Z` | risky | mở [S0044](entries/2026-12-09T120323Z-S0044-risky-rm--rf-docsevidenceci2026-12-09t115935z-15.md) — rm -rf docs/evidence/ci/2026-12-09T115935Z-151d366 docs/evidence/ci/20 |
| `2026-12-09T03:44:26Z` | risky | đóng [S0043](entries/2026-12-09T034416Z-S0043-risky-wagent-steer-try-git-worktree-add--q---det.md) **kept** → none |
| `2026-12-09T03:44:16Z` | risky | mở [S0043](entries/2026-12-09T034416Z-S0043-risky-wagent-steer-try-git-worktree-add--q---det.md) — W=../agent-steer-try && git worktree add -q --detach  HEAD && cp too |
| `2026-12-09T00:00:00Z` | ADR | [ADR-0028: Mã nguồn gói tính năng nằm ở repo riêng `mechops-packages`](../docs/adr/0028-ma-nguon-goi-o-repo-mechops-packages.md) · accepted |
| `2026-12-08T19:10:42Z` | risky | đóng [S0042](entries/2026-12-08T191025Z-S0042-risky-cd-cusersnguyenvdworkspacemechops-robotics.md) **kept** → none |
| `2026-12-08T19:10:25Z` | risky | mở [S0042](entries/2026-12-08T191025Z-S0042-risky-cd-cusersnguyenvdworkspacemechops-robotics.md) — cd /c/Users/NguyenVD/workspace/mechops-robotics-backend && export PATH |
| `2026-12-08T00:00:00Z` | ADR | [ADR-0024: Robotics-backend lấy danh sách robot từ platform: ảnh trạng thái qua REST, sự kiện device qua kênh B](../docs/adr/0024-robotics-backend-nghe-su-kien-device-cua-platform.md) · accepted |
| `2026-12-08T00:00:00Z` | ADR | [ADR-0025: Gói tính năng và Kho gói — gói `fleet` chạy dưới agent trên máy edge](../docs/adr/0025-goi-tinh-nang-va-kho-goi.md) · accepted |
| `2026-12-08T00:00:00Z` | ADR | [ADR-0026: License gói tính năng — file ký số kiểm offline, dùng thử, ân hạn an toàn](../docs/adr/0026-license-goi-ky-so-offline.md) · accepted |
| `2026-12-08T00:00:00Z` | ADR | [ADR-0027: MechOps Hub — service riêng phía MechOps quản lý gói, danh mục, license](../docs/adr/0027-mechops-hub-quan-tri-goi-phia-mechops.md) · accepted |
| `2026-12-07T20:50:12Z` | risky | đóng [S0041](entries/2026-12-07T204958Z-S0041-risky-git-status---short-mkdir--p-tmpapicopy-git.md) **kept** → none |
| `2026-12-07T20:49:58Z` | risky | mở [S0041](entries/2026-12-07T204958Z-S0041-risky-git-status---short-mkdir--p-tmpapicopy-git.md) — git status --short; mkdir -p /tmp/apicopy && git archive contract/coor |
| `2026-12-07T20:44:34Z` | risky | đóng [S0040](entries/2026-12-07T204359Z-S0040-risky-wcusersnguyenvdappdatalocaltempclaudebb657.md) **kept** → none |
| `2026-12-07T20:44:29Z` | risky | đóng [S0039](entries/2026-12-07T204328Z-S0039-risky-wcusersnguyenvdappdatalocaltempclaudebb657.md) **reverted** → none |
| `2026-12-07T20:43:59Z` | risky | mở [S0040](entries/2026-12-07T204359Z-S0040-risky-wcusersnguyenvdappdatalocaltempclaudebb657.md) — W=C:/Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f691 |
| `2026-12-07T20:43:28Z` | risky | mở [S0039](entries/2026-12-07T204328Z-S0039-risky-wcusersnguyenvdappdatalocaltempclaudebb657.md) — W=C:/Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f691 |
| `2026-12-07T20:37:04Z` | risky | đóng [S0038](entries/2026-12-07T203626Z-S0038-risky-cd-cusersnguyenvdworkspacemechops-robotics.md) **kept** → none |
| `2026-12-07T20:37:01Z` | risky | đóng [S0037](entries/2026-12-07T203222Z-S0037-risky-cd-cusersnguyenvdworkspacemechops-robotics.md) **kept** → none |
| `2026-12-07T20:36:26Z` | risky | mở [S0038](entries/2026-12-07T203626Z-S0038-risky-cd-cusersnguyenvdworkspacemechops-robotics.md) — cd /c/Users/NguyenVD/workspace/mechops-robotics-backend && git worktre |
| `2026-12-07T20:32:22Z` | risky | mở [S0037](entries/2026-12-07T203222Z-S0037-risky-cd-cusersnguyenvdworkspacemechops-robotics.md) — cd /c/Users/NguyenVD/workspace/mechops-robotics-backend && rm -rf .car |
| `2026-12-07T19:27:12Z` | risky | đóng [S0036](entries/2026-12-07T192701Z-S0036-risky-ls-docsevidenceci2026-12-07t192547z-5bed42.md) **kept** → none |
| `2026-12-07T19:27:01Z` | risky | mở [S0036](entries/2026-12-07T192701Z-S0036-risky-ls-docsevidenceci2026-12-07t192547z-5bed42.md) — ls docs/evidence/ci/2026-12-07T192547Z-5bed42a/ && rm -rf docs/evidenc |
| `2026-12-05T10:53:32Z` | risky | đóng [S0035](entries/2026-12-05T103936Z-S0035-risky-source-tmpdxash-dxa-cargo-test--p-mechops.md) **kept** → none |
| `2026-12-05T10:39:36Z` | risky | mở [S0035](entries/2026-12-05T103936Z-S0035-risky-source-tmpdxash-dxa-cargo-test--p-mechops.md) — source /tmp/dxa.sh; dxa cargo test -p mechops-agent --test crd_coord |
| `2026-12-05T10:37:12Z` | risky | đóng [S0034](entries/2026-12-05T103103Z-S0034-risky-source-tmpdxash-dxa-rm--rf-tmpmut-mkdir-tm.md) **kept** → none |
| `2026-12-05T10:31:03Z` | risky | mở [S0034](entries/2026-12-05T103103Z-S0034-risky-source-tmpdxash-dxa-rm--rf-tmpmut-mkdir-tm.md) — source /tmp/dxa.sh; dxa 'rm -rf /tmp/mut && mkdir /tmp/mut && cp -r /w |
| `2026-12-05T06:13:40Z` | risky | đóng [S0033](entries/2026-12-05T061323Z-S0033-risky-cd-cusersnguyenvdworkspacemechops-platform.md) **kept** → none |
| `2026-12-05T06:13:38Z` | risky | đóng [S0032](entries/2026-12-05T061307Z-S0032-risky-cd-cusersnguyenvdworkspacemechops-platform.md) **kept** → none |
| `2026-12-05T06:13:35Z` | risky | đóng [S0031](entries/2026-12-05T060709Z-S0031-risky-cd-cusersnguyenvdworkspacewt-nightly-git-m.md) **kept** → none |
| `2026-12-05T06:13:23Z` | risky | mở [S0033](entries/2026-12-05T061323Z-S0033-risky-cd-cusersnguyenvdworkspacemechops-platform.md) — cd /c/Users/NguyenVD/workspace/mechops-platform; rm -rf docs/evidence/ |
| `2026-12-05T06:13:07Z` | risky | mở [S0032](entries/2026-12-05T061307Z-S0032-risky-cd-cusersnguyenvdworkspacemechops-platform.md) — cd /c/Users/NguyenVD/workspace/mechops-platform; source /tmp/dxp.sh; d |
| `2026-12-05T06:07:09Z` | risky | mở [S0031](entries/2026-12-05T060709Z-S0031-risky-cd-cusersnguyenvdworkspacewt-nightly-git-m.md) — cd /c/Users/NguyenVD/workspace/wt-nightly; git merge --abort; cd ../me |
| `2026-12-05T00:00:00Z` | ADR | [ADR-0022: Twin hình ảnh 3D ngay trong Phase 0 — three.js + urdf-loader trong dashboard](../docs/adr/0022-twin-hinh-anh-3d-trong-phase-0.md) · accepted; |
| `2026-12-05T00:00:00Z` | ADR | [ADR-0023: Cài gói cho robot qua hệ thống ngoài — platform điều phối, provider thực thi](../docs/adr/0023-trien-khai-goi-qua-he-thong-ngoai.md) · accepted |
| `2026-12-03T20:35:39Z` | risky | đóng [S0030](entries/2026-12-03T203519Z-S0030-risky-cd-cusersnguyenvdworkspacemechops-platform.md) **kept** → none |
| `2026-12-03T20:35:19Z` | risky | mở [S0030](entries/2026-12-03T203519Z-S0030-risky-cd-cusersnguyenvdworkspacemechops-platform.md) — cd /c/Users/NguyenVD/workspace/mechops-platform; gh pr merge 7 --squas |
| `2026-12-03T20:14:38Z` | risky | đóng [S0029](entries/2026-12-03T201428Z-S0029-risky-cd-cusersnguyenvdworkspacemechops-platform.md) **kept** → none |
| `2026-12-03T20:14:28Z` | risky | mở [S0029](entries/2026-12-03T201428Z-S0029-risky-cd-cusersnguyenvdworkspacemechops-platform.md) — cd /c/Users/NguyenVD/workspace/mechops-platform; grep -n analyze mo |
| `2026-12-03T19:52:14Z` | risky | đóng [S0028](entries/2026-12-03T195159Z-S0028-risky-cd-cusersnguyenvdworkspacemechops-platform.md) **kept** → none |
| `2026-12-03T19:51:59Z` | risky | mở [S0028](entries/2026-12-03T195159Z-S0028-risky-cd-cusersnguyenvdworkspacemechops-platform.md) — cd /c/Users/NguyenVD/workspace/mechops-platform; grep -o 2026-12-03T1 |
| `2026-12-02T16:23:35Z` | risky | đóng [S0027](entries/2026-12-02T162200Z-S0027-risky-docker-compose--f-docker-composedevyml---p.md) **kept** → PRV-01 |
| `2026-12-02T16:22:00Z` | risky | mở [S0027](entries/2026-12-02T162200Z-S0027-risky-docker-compose--f-docker-composedevyml---p.md) — docker compose -f docker-compose.dev.yml --profile it rm -sfv postgres |
| `2026-12-01T14:51:16Z` | risky | đóng [S0026](entries/2026-12-01T144542Z-S0026-risky-git-checkout--q-docstest-statusjson-docste.md) **kept** → none |
| `2026-12-01T14:45:42Z` | risky | mở [S0026](entries/2026-12-01T144542Z-S0026-risky-git-checkout--q-docstest-statusjson-docste.md) — git checkout -q docs/test-status.json docs/test-status.md 2>/dev/null; |
| `2026-12-01T00:00:00Z` | ADR | [ADR-0021: Rust cho server, thay Go](../docs/adr/0021-rust-cho-server.md) · accepted |
| `2026-11-10T14:27:33Z` | risky | đóng [S0025](entries/2026-11-10T142655Z-S0025-risky-gh-pr-merge-7---squash---delete-branchfals.md) **kept** → none |
| `2026-11-10T14:26:55Z` | risky | mở [S0025](entries/2026-11-10T142655Z-S0025-risky-gh-pr-merge-7---squash---delete-branchfals.md) — gh pr merge 7 --squash --delete-branch=false 2>&1 | tail -1; gh pr vie |
| `2026-11-10T00:00:00Z` | ADR | [ADR-0020: Hợp đồng giữa robotics-backend, platform và robot: lease qua MQTT, lệnh qua REST, không thêm giao thức](../docs/adr/0020-hop-dong-robotics-backend.md) · accepted |
| `2026-11-09T17:16:39Z` | risky | đóng [S0024](entries/2026-11-09T171513Z-S0024-risky-pcusersnguyenvdappdatalocaltempclaudebb657.md) **kept** → none |
| `2026-11-09T17:15:13Z` | risky | mở [S0024](entries/2026-11-09T171513Z-S0024-risky-pcusersnguyenvdappdatalocaltempclaudebb657.md) — P=C:/Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f69 |
| `2026-11-09T08:03:04Z` | plan | **abandoned** plan [m1-contract-v01](plans/m1-contract-v01/) — Tách repo (ADR-0019): specs/ đã chuyển sang mechops-agent, nên plan hợp đồng không còn làm được ở repo chính. Plan treo ở gate clarify từ 2026-08-24, chưa có câu trả lời nào. Việc hợp đồng v0.1 (TEL-01, TEL-07) làm tiếp bằng plan mới trong mechops-agent, từ tag spec-v0.1.0. |
| `2026-11-09T08:03:04Z` | decision | mở [S0023](entries/2026-11-09T080304Z-S0023-decision-bo-plan-m1-contract-v01.md) — Bo plan m1-contract-v01 · **quyết định:** Bỏ plan m1-contract-v01; thư mục giữ nguyên với status abandoned; việc chuyển sang ADR-0019 |
| `2026-11-09T08:03:04Z` | decision | đóng [S0023](entries/2026-11-09T080304Z-S0023-decision-bo-plan-m1-contract-v01.md) **kept** → ADR-0019 |
| `2026-11-09T08:00:14Z` | risky | đóng [S0022](entries/2026-11-09T075228Z-S0022-risky-set--e-scusersnguyenvdappdatalocaltempclau.md) **kept** → none |
| `2026-11-09T07:52:28Z` | risky | mở [S0022](entries/2026-11-09T075228Z-S0022-risky-set--e-scusersnguyenvdappdatalocaltempclau.md) — set -e; S=/c/Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187 |
| `2026-11-08T15:52:18Z` | risky | đóng [S0021](entries/2026-11-08T155204Z-S0021-risky-mo-check-commit---range-origindevelophead.md) **kept** → none |
| `2026-11-08T15:52:16Z` | risky | đóng [S0020](entries/2026-11-08T155123Z-S0020-risky-wmechops-verify-rm--rf-git-worktree-add--q.md) **kept** → none |
| `2026-11-08T15:52:04Z` | risky | mở [S0021](entries/2026-11-08T155204Z-S0021-risky-mo-check-commit---range-origindevelophead.md) — ./mo check-commit --range origin/develop..HEAD 2>&1 | tail -2; git wor |
| `2026-11-08T15:51:23Z` | risky | mở [S0020](entries/2026-11-08T155123Z-S0020-risky-wmechops-verify-rm--rf-git-worktree-add--q.md) — W=../mechops-verify && rm -rf  && git worktree add -q  HEAD && cd |
| `2026-11-08T05:22:57Z` | risky | đóng [S0019](entries/2026-11-08T052155Z-S0019-risky-scusersnguyenvdappdatalocaltempclaudebb657.md) **kept** → none |
| `2026-11-08T05:22:55Z` | risky | đóng [S0018](entries/2026-11-08T052132Z-S0018-risky-scusersnguyenvdappdatalocaltempclaudebb657.md) **kept** → dòng CLAUDE.md cấm ghi công AI + tools/checks/commit_msg.py |
| `2026-11-08T05:22:53Z` | risky | đóng [S0017](entries/2026-11-08T052059Z-S0017-risky-scusersnguyenvdappdatalocaltempclaudebb657.md) **reverted** → none |
| `2026-11-08T05:22:51Z` | risky | đóng [S0016](entries/2026-11-08T052008Z-S0016-risky-set--e-bcusersnguyenvdwsl-backup-mkdir--p.md) **kept** → none |
| `2026-11-08T05:21:55Z` | risky | mở [S0019](entries/2026-11-08T052155Z-S0019-risky-scusersnguyenvdappdatalocaltempclaudebb657.md) — S=C:/Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f69 |
| `2026-11-08T05:21:32Z` | risky | mở [S0018](entries/2026-11-08T052132Z-S0018-risky-scusersnguyenvdappdatalocaltempclaudebb657.md) — S=C:/Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f69 |
| `2026-11-08T05:20:59Z` | risky | mở [S0017](entries/2026-11-08T052059Z-S0017-risky-scusersnguyenvdappdatalocaltempclaudebb657.md) — S=C:/Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f69 |
| `2026-11-08T05:20:08Z` | risky | mở [S0016](entries/2026-11-08T052008Z-S0016-risky-set--e-bcusersnguyenvdwsl-backup-mkdir--p.md) — set -e; B=/c/Users/NguyenVD/wsl-backup; mkdir -p  && cd  && rm -rf |
| `2026-11-08T00:00:00Z` | ADR | [ADR-0019: Tách repo theo đội kỹ năng, repo chính là umbrella ghim submodule theo tag](../docs/adr/0019-tach-repo-theo-doi-umbrella-submodule.md) · accepted |
| `2026-10-22T00:00:00Z` | ADR | [ADR-0018: Môi trường mô phỏng ROS 2 trên máy dev = ROS 2 Jazzy native trong WSL Ubuntu 24.04 cho việc hằng ngày + container theo distro cho ma trận](../docs/adr/0018-moi-truong-mo-phong-ros2-wsl-container.md) · accepted |
| `2026-10-18T00:00:00Z` | ADR | [ADR-0012: Rust cho agent trên robot](../docs/adr/0012-rust-cho-agent.md) · accepted |
| `2026-10-18T00:00:00Z` | ADR | [ADR-0013: ros2-probe viết bằng C++ (rclcpp), không phải Python (rclpy)](../docs/adr/0013-probe-cpp-rclcpp.md) · superseded |
| `2026-10-18T00:00:00Z` | ADR | [ADR-0014: EMQX dưới BSL 1.1 — giữ cho kênh vendor một node, quyết lại trước SaaS](../docs/adr/0014-emqx-bsl-11-mot-node.md) · accepted |
| `2026-10-18T00:00:00Z` | ADR | [ADR-0015: OTA app-level tự xây, không wrap Mender / hawkBit / balena](../docs/adr/0015-ota-tu-xay-khong-wrap-mender.md) · accepted |
| `2026-10-18T00:00:00Z` | ADR | [ADR-0016: PKI thiết bị — CA nằm trong server, cert 90 ngày, enroll token một lần](../docs/adr/0016-pki-ca-trong-server.md) · accepted |
| `2026-10-18T00:00:00Z` | ADR | [ADR-0017: Next.js + TypeScript cho dashboard](../docs/adr/0017-nextjs-cho-dashboard.md) · accepted |
| `2026-09-01T06:23:20Z` | decision | đóng [S0014](entries/2026-09-01T062319Z-S0014-decision-dev-moi-vibe-khong-chan-phien-chan-ba-lo-c.md) **kept** → Makefile check-merge + trace.py check_no_skip + trace.py check_deleted_plans + session-start.sh tu bat hook |
| `2026-09-01T06:23:19Z` | decision | mở [S0014](entries/2026-09-01T062319Z-S0014-decision-dev-moi-vibe-khong-chan-phien-chan-ba-lo-c.md) — Dev moi vibe: khong chan phien, chan ba lo cu the · **quyết định:** Khong dat rao can nao truoc phien vibe. Thay vao do: session-start tu bat git hook, va ba luat chi-nam-trong-van-ban (conflict marker, t.Skip, xoa plan) tro thanh chot chan may. |
| `2026-09-01T03:56:53Z` | risky | đóng [S0013](entries/2026-09-01T035545Z-S0013-risky-git-checkout----docstest-statusjson-docste.md) **reverted** → none — hook bao dung, day la rm -rf that |
| `2026-09-01T03:55:45Z` | risky | mở [S0013](entries/2026-09-01T035545Z-S0013-risky-git-checkout----docstest-statusjson-docste.md) — git checkout -- docs/test-status.json docs/test-status.md && rm -rf d |
| `2026-08-25T19:51:53Z` | risky | đóng [S0012](entries/2026-08-25T194921Z-S0012-risky-cd-cusersanhnd0904workspacemechops-docker.md) **kept** → trace.py check_exec_bits() — MUST_EXEC phai la 100755 |
| `2026-08-25T19:49:21Z` | risky | mở [S0012](entries/2026-08-25T194921Z-S0012-risky-cd-cusersanhnd0904workspacemechops-docker.md) — cd /c/Users/AnhND0904/workspace/MechOps ; docker compose -f docker-com |
| `2026-08-25T19:35:07Z` | risky | đóng [S0011](entries/2026-08-25T193404Z-S0011-risky-cd-cusersanhnd0904workspacemechops-bash-mo.md) **reverted** → record-risky.sh: bo gia tri --why/--title/--promoted/-m... ; ma tran 24 ca |
| `2026-08-25T19:34:06Z` | risky | đóng [S0010](entries/2026-08-25T193137Z-S0010-risky-cd-cusersanhnd0904workspacemechops-git-add.md) **reverted** → record-risky.sh: scan=${cmd%%<<*} + _lib.sh json_str xu ly dau escape; ma tran 20 ca trong scratchpad |
| `2026-08-25T19:34:04Z` | risky | mở [S0011](entries/2026-08-25T193404Z-S0011-risky-cd-cusersanhnd0904workspacemechops-bash-mo.md) — cd /c/Users/AnhND0904/workspace/MechOps ; bash ./mo steer close S0010 |
| `2026-08-25T19:31:37Z` | risky | mở [S0010](entries/2026-08-25T193137Z-S0010-risky-cd-cusersanhnd0904workspacemechops-git-add.md) — cd /c/Users/AnhND0904/workspace/MechOps ; git add -A ; git commit -F - |
| `2026-08-25T19:13:40Z` | decision | đóng [S0009](entries/2026-08-25T191339Z-S0009-decision-contract-noi-plan-vao-specs-bang-thu-may-k.md) **kept** → tools/checks/contract_touch.py + buoc CI 'specs/ doi phai co plan khai truoc' |
| `2026-08-25T19:13:39Z` | decision | mở [S0009](entries/2026-08-25T191339Z-S0009-decision-contract-noi-plan-vao-specs-bang-thu-may-k.md) — contract: noi plan vao specs bang thu may kiem duoc · **quyết định:** spec.md khai contract: [file/thu muc trong specs/]; CI doi chieu diff specs/ voi danh sach do |
| `2026-08-25T18:48:19Z` | decision | đóng [S0008](entries/2026-08-25T184817Z-S0008-decision-bo-sung-format-quyet-dinh-dong-bo-nhieu-nh.md) **kept** → trace.py: enum + decision bat buoc; next.py: pha CAN NGUOI QUYET; pr.yml: chot chan .steering khong lech |
| `2026-08-25T18:48:17Z` | decision | mở [S0008](entries/2026-08-25T184817Z-S0008-decision-bo-sung-format-quyet-dinh-dong-bo-nhieu-nh.md) — Bo sung format quyet dinh, dong bo nhieu nhanh, va triage plan treo · **quyết định:** moi ban tin mang decision/reversible/deciders/revisit + muc Da can nhac; plan treo do ./mo steer plan triage hoi va chi tra loi bang keep/abandon · đảo lại: costly |
| `2026-08-25T18:29:04Z` | wrong | đóng [S0007](entries/2026-08-25T182903Z-S0007-wrong-xoa-plan-m1-provisioning-mot-phien-plan-bi.md) **kept** → ./mo steer plan abandon + trace: supersedes phai tro plan co that + CLAUDE.md cam xoa thu muc plan |
| `2026-08-25T18:29:03Z` | wrong | mở [S0007](entries/2026-08-25T182903Z-S0007-wrong-xoa-plan-m1-provisioning-mot-phien-plan-bi.md) — Xoa plan m1-provisioning — mot phien plan bien mat khong dau vet |
| `2026-08-25T18:28:38Z` | risky | đóng [S0006](entries/2026-08-25T182805Z-S0006-risky-cd-cusersanhnd0904workspacemechops-docker.md) **kept** → none |
| `2026-08-25T18:28:37Z` | risky | đóng [S0005](entries/2026-08-25T182714Z-S0005-risky-cd-cusersanhnd0904workspacemechops-docker.md) **kept** → none — test trong ban sao, khong co gi de nang len |
| `2026-08-25T18:28:05Z` | risky | mở [S0006](entries/2026-08-25T182805Z-S0006-risky-cd-cusersanhnd0904workspacemechops-docker.md) — cd /c/Users/AnhND0904/workspace/MechOps ; docker compose -f docker-com |
| `2026-08-25T18:27:14Z` | risky | mở [S0005](entries/2026-08-25T182714Z-S0005-risky-cd-cusersanhnd0904workspacemechops-docker.md) — cd /c/Users/AnhND0904/workspace/MechOps ; docker compose -f docker-com |
| `2026-08-25T18:12:58Z` | decision | đóng [S0004](entries/2026-08-25T181248Z-S0004-decision-ten-file-steering-gan-moc-thoi-gian-utc-o.md) **kept** → trace.py: moc trong ten file phai khop date: — CI do neu doi ten tay |
| `2026-08-25T18:12:48Z` | decision | mở [S0004](entries/2026-08-25T181248Z-S0004-decision-ten-file-steering-gan-moc-thoi-gian-utc-o.md) — Ten file steering gan moc thoi gian UTC o dau · **quyết định:** Ten file steering gan moc thoi gian UTC o dau |
| `2026-08-24T18:30:03Z` | plan | mở plan **[m1-contract-v01](plans/m1-contract-v01/)** · M1 · covers [TEL-01, TEL-07] |
| `2026-08-23T08:59:48Z` | risky | đóng [S0003](entries/2026-08-23T085925Z-S0003-risky-cd-cusersanhnd0904workspacemechopsnrm--rf.md) **reverted** → none — tracker da co hook chan ghi tay, day chi la don du lieu gia lap |
| `2026-08-23T08:59:25Z` | risky | mở [S0003](entries/2026-08-23T085925Z-S0003-risky-cd-cusersanhnd0904workspacemechopsnrm--rf.md) — cd /c/Users/AnhND0904/workspace/MechOps/nrm -rf docs/evidence/ci/2026- |
| `2026-08-23T06:37:18Z` | discovery | đóng [S0002](entries/2026-08-23T063717Z-S0002-discovery-4-skill-co-frontmatter-yaml-khong-hop-le-m.md) **kept** → trace.py check_frontmatter() — CI bat thay vi dua vao may man |
| `2026-08-23T06:37:17Z` | discovery | mở [S0002](entries/2026-08-23T063717Z-S0002-discovery-4-skill-co-frontmatter-yaml-khong-hop-le-m.md) — 4 skill co frontmatter YAML khong hop le ma van chay |
| `2026-08-23T06:37:16Z` | wrong | đóng [S0001](entries/2026-08-23T063715Z-S0001-wrong-golangci-lint-chay-duoc-voi-trong-gowork.md) **reverted** → none — da co chu thich canh GO_PKGS trong Makefile:8 |
| `2026-08-23T06:37:15Z` | wrong | mở [S0001](entries/2026-08-23T063715Z-S0001-wrong-golangci-lint-chay-duoc-voi-trong-gowork.md) — golangci-lint chay duoc voi ./... trong go.work |
| `2026-08-23T00:00:00Z` | ADR | [ADR-0010: Toolchain dev nằm trong Docker, `./mo` là entrypoint duy nhất](../docs/adr/0010-toolchain-trong-docker.md) · accepted |
| `2026-08-23T00:00:00Z` | ADR | [ADR-0011: Mỗi luật của repo phải có một chốt chặn máy kiểm, không chỉ một dòng văn bản](../docs/adr/0011-cuong-che-trong-ci-khong-trong-van-ban.md) · accepted |
| `2026-07-15T00:00:00Z` | ADR | [ADR-0002: Open-core — agent Apache 2.0, server closed](../docs/adr/0002-open-core-apache2-agent.md) · accepted |
| `2026-07-15T00:00:00Z` | ADR | [ADR-0003: EMQX làm broker, không dùng Mosquitto](../docs/adr/0003-emqx-over-mosquitto.md) · accepted |
| `2026-07-15T00:00:00Z` | ADR | [ADR-0004: Probe tách khỏi agent, nói chuyện qua Unix socket](../docs/adr/0004-probe-api-unix-socket.md) · accepted |
| `2026-07-15T00:00:00Z` | ADR | [ADR-0005: OTA rollback quyết định tại agent, không chờ server](../docs/adr/0005-ota-rollback-at-agent.md) · accepted |
| `2026-07-15T00:00:00Z` | ADR | [ADR-0006: PostgreSQL 16 + TimescaleDB, một database duy nhất](../docs/adr/0006-timescaledb-over-influx.md) · accepted |
| `2026-07-15T00:00:00Z` | ADR | [ADR-0007: Dashboard realtime qua SSE từ API server, không MQTT-over-WebSocket](../docs/adr/0007-sse-not-mqtt-websocket.md) · accepted |
| `2026-07-15T00:00:00Z` | ADR | [ADR-0008: `{tenant}` nằm trong topic từ ngày đầu, Phase 0 luôn là `default`](../docs/adr/0008-tenant-in-topic-from-day-one.md) · accepted |
| `2026-07-15T00:00:00Z` | ADR | [ADR-0009: Go cho server, không dùng C++](../docs/adr/0009-go-cho-server.md) · superseded |
| `2026-07-09T00:00:00Z` | ADR | [ADR-0001: MQTT làm transport, không tự xây trên TCP](../docs/adr/0001-mqtt-over-custom-tcp.md) · accepted |
