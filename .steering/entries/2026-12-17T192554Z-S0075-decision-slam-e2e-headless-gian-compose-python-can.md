---
id: S0075
date: 2026-12-17T19:25:54Z
kind: decision
outcome: kept
title: "slam-e2e-headless: giàn compose + Python cần ADR-0035; thứ tự test khác testcases"
decision: "Viết ADR-0035 (E2E gói có image: compose + pyunit). Thứ tự trong test là đúng; testcases.md mục Thao tác hiểu theo thứ tự này. Thêm kiểm map.yaml (image, resolution) và digest hai file so metadata"
reversible: yes
deciders: agent
revisit: 
area: infra
plan: slam-e2e-headless
milestone: M3
test_ids: [SLM-30]
supersedes: []
branch: "feat/slam-e2e"
commit: 3e98d20
evidence: "docs/evidence/ci/2026-12-17T152100Z-548671a"
promoted_to: "SLM-30, ADR-0035"
source: agent
---

# S0075 · slam-e2e-headless: giàn compose + Python cần ADR-0035; thứ tự test khác testcases

## Vì sao đụng tới
spec-guardian: giàn đi ngược ADR-0030 Q4/Q5 (Rust), plan.md ghi không cần ADR. test-auditor: testcases ghi chờ IMU tới edge trước khi mở phiên

## Tin rằng
Robot chỉ phát sau tín hiệu, nên IMU chỉ tới edge sau khi phát; test mở phiên, phát, rồi kiểm số IMU qua bridge (>1000). Plan đã khoá nên ghi ở đây

## Đã cân nhắc
- Sửa plan.md đã khoá: cấm sau lock

## Đã làm
- <file / lệnh cụ thể>

## Bằng chứng
<quan sát đã kết luận: file:dòng, output lệnh, dòng log — không phải cảm nhận>

## Kết luận
**kept** — ADR-0035 viết; thứ tự test giữ (mở phiên, phát, kiểm IMU >1000 qua bridge); thêm kiểm map.yaml và digest; SLM-30 xanh trên 93970ba; spec-guardian PASS vòng 2

_Đóng 2026-12-17T19:30:41Z · commit `93970ba`_

## Đã nâng thành
SLM-30, ADR-0035
