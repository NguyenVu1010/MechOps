# 14 — MechOps Hub: quản trị gói phía MechOps

> Quyết định đi kèm: ADR-0027. Dựa trên ADR-0025 (gói tính năng), ADR-0026 (license),
> `13-goi-tinh-nang.md` (phía khách).

## 0. Quyết định của founder ngày 2026-12-08

| Chủ đề | Quyết định |
|---|---|
| "Admin" quản lý gói | Là **phía công ty MechOps**, không phải admin trong bản cài của khách |
| Hub | Repo và service riêng `mechops-hub`, chỉ chạy ở MechOps |
| Nơi chạy | VPS/cloud của MechOps; khoá ký trong KMS hoặc máy ký riêng |
| Số robot đang dùng | Khách online gửi về Hub; khách offline báo khi gia hạn |
| Vai trò nội bộ | `owner`, `release`, `sales`, `support` |

## 1. Vị trí

```
MechOps Hub (nội bộ)
 ├── Registry gói (image + manifest đã ký)
 ├── Danh mục, giá, kênh phát hành
 ├── Khách hàng · bản cài · license · dùng thử
 └── Yêu cầu ký → KMS / máy ký (khoá license, khoá phát hành)
        │ online: platform tự đồng bộ
        │ offline: gói dữ liệu đã ký, mang vào bằng tay
        ▼
Platform của khách (on-prem) → robot
```

## 2. Màn hình

```
Hub
├── Tổng quan      doanh thu tháng · thử sắp hết · license sắp hết · phiên bản bị thu hồi còn chạy
├── Gói            danh sách gói · trang một gói: phiên bản, kênh, giá, khách đang dùng
├── Phát hành      hàng chờ duyệt: kết quả kiểm từng bước, nút Duyệt / Từ chối / Lên stable / Thu hồi
├── Khách hàng     danh sách khách · trang khách: bản cài, gói, license, lịch sử
├── License        cấp mới · gia hạn · nâng số robot · thu hồi · xuất file
├── Dùng thử       ai đang thử gì, còn bao ngày, gia hạn một lần (ghi lý do)
├── Báo cáo        doanh thu theo gói/khách · tỉ lệ thử → mua · phân bố phiên bản
└── Cài đặt        người dùng nội bộ và vai trò · khoá ký (owner) · audit
```

## 3. Luồng phát hành gói

1. CI của gói đẩy bản build lên Hub ở trạng thái **chờ duyệt**.
2. Hub tự chạy: kiểm manifest (ADR-0025), quét giấy phép mã nguồn, quét lỗ hổng image, chạy thử
   trên sim (ADR-0018). Bước nào đỏ thì không duyệt được.
3. `release` xem kết quả, bấm **Duyệt** → Hub gửi manifest đi ký bằng khoá phát hành → kênh `beta`.
4. `release` bấm **Lên stable** khi đủ tin cậy.
5. **Thu hồi phiên bản** (có lỗi): khách không cài mới được bản đó, nơi đã cài thấy cảnh báo. Không
   tự gỡ.

## 4. Luồng license

1. `sales` chọn khách → bản cài (`instanceId`) → gói → số robot → hạn (mặc định 1 năm).
2. Hub ký bằng khoá license → khách online nhận ở lần đồng bộ kế; khách offline nhận file.
3. Gia hạn, nâng số robot: cấp license mới thay license cũ (`licenseId` mới, ghi license thay thế).
4. Thu hồi: vào danh sách thu hồi, có hiệu lực khi bản cài đồng bộ.
5. Dùng thử: platform xin trial từ Hub (online) hoặc `sales` cấp file trial (offline). Mỗi gói một
   lần mỗi bản cài; gia hạn thử một lần, có lý do.
6. Nhắc `sales` trước 30 ngày khi license của khách sắp hết.

## 4b. Giá

Giá **cấu hình trong Hub** (founder 2026-12-08), mỗi gói một mức giá theo robot/tháng, tính theo
năm; Hub ghi giá vào license lúc cấp. Đổi giá chỉ áp cho license cấp sau đó. Giá mặc định khi tạo
gói (đề xuất theo mặt bằng `01-spec-v2.md` mục 2: thị trường $50–500/robot/tháng, đối thủ nội địa
$30–50 trọn gói):

| Nhóm | Gói | Giá mặc định (USD/robot/tháng) |
|---|---|---|
| Tiện ích | `docking`, `patrol`, `follow-me`, `markers`, `remote-video` | 5 |
| Đội và tích hợp | `charge-scheduler`, `zones`, `doors-elevators`, `wms-connector`, `opcua` | 10 |
| Nâng cao | `slam-3d`, `map-merge`, `vision-detect`, `shelf-inventory`, `vda5050` | 20 |

- Gói `fleet` tính theo số robot trong đội mà gói phục vụ.
- Chiết khấu mặc định: 10–49 robot −10 %, từ 50 robot −20 %. Cấu hình được theo khách.
- Tiền tệ hiển thị USD hoặc VND (tỉ giá đặt trong Hub).
- Dùng thử: 30 ngày, 3 robot (ADR-0026), cấu hình được theo gói.
- Gói mặc định luôn miễn phí.

## 5. Phân quyền

| Thao tác | owner | release | sales | support |
|---|---|---|---|---|
| Xem mọi trang | ✓ | ✓ | ✓ | ✓ |
| Duyệt, phát hành, chuyển kênh, thu hồi phiên bản | ✓ | ✓ | | |
| Giá, danh mục hiển thị cho khách | ✓ | | ✓ | |
| Khách hàng, cấp/gia hạn/thu hồi license, dùng thử | ✓ | | ✓ | |
| Người dùng nội bộ, vai trò | ✓ | | | |
| Xoay khoá ký (cần hai owner) | ✓ | | | |

2FA bắt buộc. Mọi thao tác ghi vào audit; thao tác ký ghi riêng kèm người yêu cầu và người duyệt.

## 6. Hợp đồng và dữ liệu

| Repo | Thêm |
|---|---|
| `mechops-hub` (mới, riêng tư) | Toàn bộ Hub |
| `mechops-platform` | `api/hub.yaml` (đồng bộ danh mục, license, thu hồi, báo số robot), client đồng bộ, kiểm chữ ký danh mục và manifest, nhập gói dữ liệu offline |
| Repo chính | ADR-0027, spec này, catalog HUB khi plan đầu dùng tới |

## 7. Test ID đề xuất (chưa vào catalog)

| ID | Tầng | Định nghĩa "xong" |
|---|---|---|
| HUB-01 | [I] | Bản build có bước kiểm đỏ (giấy phép, lỗ hổng, sim) → không duyệt được |
| HUB-02 | [I] | `support` gọi API cấp license / phát hành → 403 + audit |
| HUB-03 | [I] | Manifest hay danh mục bị sửa một byte sau khi ký → platform từ chối, audit |
| HUB-04 | [I] | Phiên bản bị thu hồi → platform không cho cài mới, nơi đã cài có cảnh báo, không tự gỡ |
| HUB-05 | [I] | License bị thu hồi → bản cài online nhận ở lần đồng bộ kế; deployment mới của gói bị chặn |
| HUB-06 | [I] | Hub không trả lời → platform chạy tiếp, gói đã cài không đổi, chỉ báo "không đồng bộ được" |
| HUB-07 | [I] | Gói dữ liệu offline đã ký nhập vào bản cài không internet → danh mục và license có hiệu lực |
| HUB-08 | [U] | Platform chấp nhận chữ ký bằng khoá kế tiếp đã nhúng (xoay khoá không cần nâng cấp) |
| HUB-09 | [I] | Xoay khoá ký với một owner → bị từ chối; hai owner → thành công, audit đủ hai người |
| HUB-10 | [I] | Dữ liệu đồng bộ gửi về Hub chỉ có số robot mỗi gói và phiên bản; không telemetry, không deviceId |

## 8. Thứ tự làm (đề xuất)

| Bước | Nội dung | Cần trước |
|---|---|---|
| 1 | Chọn KMS hoặc quy trình máy ký; công cụ ký dòng lệnh tối thiểu | — |
| 2 | Hub: registry gói, phát hành `beta`/`stable`, ký manifest | bước 1, M3b bước 3 (`13-goi-tinh-nang.md`) |
| 3 | Hub: khách hàng, license, dùng thử; platform kiểm license (ADR-0026) | bước 2 |
| 4 | Đồng bộ online + gói dữ liệu offline | bước 3 |
| 5 | Báo cáo, nhắc gia hạn | bước 4 |

Gói trả phí đầu tiên chỉ phát hành sau bước 3. Trước đó chỉ có gói mặc định (đi kèm bản cài, không
cần license).

## 9. Câu hỏi mở

| # | Câu hỏi | Ai quyết | Đề xuất |
|---|---|---|---|
| H1 | KMS nào (cloud KMS, YubiHSM, máy ký offline) | founder | **Đã chốt 2026-12-08:** cloud KMS trước; máy ký offline + YubiHSM khi có tiền |
| H2 | Hub đặt ở cloud nào, vùng nào | founder | **Đã chốt 2026-12-08:** gần khách (Singapore/Việt Nam) |
| H3 | Ai làm Hub: đội web hay người riêng | founder | **Đã chốt 2026-12-08:** đội web, sau M3b (M5) |
