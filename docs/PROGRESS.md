# MechOps — Tiến độ

> ⚙️ Sinh bởi `tools/report/progress.py` từ `docs/test-status.json` — **không sửa tay**.
> Cập nhật: 2026-12-22T09:20:08Z · **3/322** (0%)

## Việc tiếp theo

Milestone đang mở: **M1**

| ID | Tầng | Mô tả |
|---|---|---|
| `PRV-01` | [I] | Enroll token hợp lệ |
| `PRV-02` | [I] | Token đã dùng/hết hạn |
| `PRV-03` | [I] | Cert tự gia hạn <30 ngày |
| `PRV-04` | [I] | Cert hết hạn hoàn toàn |
| `PRV-05` | [H] | Enroll Jetson+Pi <5 phút |

> Test [H] chỉ người tick (`./mo hw-test`). Test [U]/[I] là việc của agent.

## Burndown theo milestone

| Milestone | Xong | Tổng | | Nhóm |
|---|---|---|---|---|
| **M1** ← | 0 | 17 | `░░░░░░░░░░░░░░░░░░░░` | ACL, PRV, TEL |
| **M2** | 0 | 122 | `░░░░░░░░░░░░░░░░░░░░` | ALC, CMP, DSH, EVB, FLT, LDR, LSE, MAP, PEV, PLN, PRB, PRF, RBT, SVC, TAK, TRF |
| **M3** | 3 | 167 | `░░░░░░░░░░░░░░░░░░░░` | AMP, APP, CFG, COE, CRD, EXP, EXT, OTA, PKG, SLM |
| **M4** | 0 | 8 | `░░░░░░░░░░░░░░░░░░░░` | ALT, TRM |
| **M5** | 0 | 5 | `░░░░░░░░░░░░░░░░░░░░` | INS, WLB |
| **M6** | 0 | 3 | `░░░░░░░░░░░░░░░░░░░░` | LOD |

## Nhịp độ (test chuyển ✅ mỗi tuần)

| Tuần | Số test ✅ | |
|---|---|---|
| 2026-W51 | 2 | ▇▇ |
| 2026-W52 | 1 | ▇ |

Trung bình 1.5 test/tuần · còn 319 test · **~213 tuần nữa** theo nhịp hiện tại.

> Ước lượng thô: [H] cần phần cứng thật nên không đi theo nhịp [U]/[I].

## Đang đỏ / cũ

| ID | Trạng thái | Lần cuối | Evidence |
|---|---|---|---|
| `EXP-02` | fail | 2026-12-22 | [log](docs/evidence/ci/2026-12-22T092008Z-bf5f70f/raw.txt) |
| `AMP-05` | fail | 2026-12-22 | [log](docs/evidence/ci/2026-12-22T092008Z-bf5f70f/raw.txt) |

