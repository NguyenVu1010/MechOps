# explore-e2e — nhật ký hành động

> ⚙️ Sinh bởi `tools/steering/steer.py` — **không sửa tay**. Mục nhật ký nằm ở `../../entries/`.
> 8 mục · 0 chưa đóng

| id | Loại | Kết cục | Test ID | Đã nâng thành | Tiêu đề |
|---|---|---|---|---|---|
| [S0093](../../entries/2026-12-22T100428Z-S0093-attempt-luot-11-amp-05-con-lech-103-m-sau-adr-0040.md) | attempt | superseded | AMP-05 | ADR-0040 | Lượt 11: AMP-05 còn lệch 1,03 m sau ADR-0040; test ghi log kịch bản ra file và đo lệch theo từng chặng |
| [S0092](../../entries/2026-12-22T094214Z-S0092-decision-luot-89-hai-loi-san-pham-tu-e2e-rbe-gui-ma.md) | decision | kept | AMP-05, AMP-03, AMP-04 | EXP-01 | Lượt 8–9: hai lỗi sản phẩm từ E2E (rbe gửi map giữa phiên quét; probe coi lifecycle quá hạn là lỗi); e2e.sh giữ log cả lượt |
| [S0091](../../entries/2026-12-22T091353Z-S0091-wrong-test-amp-05-khai-vi-tri-spawn-cho-phien-kh.md) | wrong | kept | AMP-05 | AMP-05 | Test AMP-05 khai vị trí spawn cho phiên kho-2: khung kho-2 lệch quãng robot đã đi |
| [S0090](../../entries/2026-12-22T090115Z-S0090-wrong-sim-e2e-slamtoolbox-cua-mot-robot-dung-o-i.md) | wrong | kept | EXP-01 | EXP-01 | Sim E2E: slam_toolbox của một robot đứng ở inactive, explore_lite không có TF world→base_link |
| [S0089](../../entries/2026-12-22T085649Z-S0089-wrong-test-e2e-explore-doc-sai-platform-mapid-ri.md) | wrong | kept | EXP-01, AMP-05 | EXP-01 | Test E2E explore đọc sai platform: mapId riêng, map.robot là applied; p90 không phải tiêu chí |
| [S0088](../../entries/2026-12-22T083227Z-S0088-discovery-e2e-3-robot-claude-code-dung-lenh-nen-khi.md) | discovery | kept | EXP-01 | none | E2E 3 robot: Claude Code dừng lệnh nền khi RAM Windows thấp; WSL 8 GB + dropcache |
| [S0087](../../entries/2026-12-22T080822Z-S0087-discovery-o-c-day-lam-wsl-loi-io-giua-luc-build-imag.md) | discovery | kept | EXP-01 | none | Ổ C đầy làm WSL lỗi I/O giữa lúc build image ROS |
| [S0086](../../entries/2026-12-22T080811Z-S0086-discovery-vi-tri-that-cua-sim-world-headless-khong-p.md) | discovery | kept | EXP-01, EXP-02, AMP-05 | none | Vị trí thật của sim: world headless không phát vị trí, cầu ros_gz mất tên model |
