---
id: S0042
date: 2026-12-08T19:10:25Z
kind: risky
outcome: kept
title: "cd /c/Users/NguyenVD/workspace/mechops-robotics-backend && export PATH"
decision: ""
reversible: yes
deciders: hook
revisit: 
area: infra
plan: 
milestone: M1
test_ids: []
supersedes: []
branch: "develop"
commit: 04228a6
evidence: "docs/evidence/ci/2026-07-14T193011Z-544e2a4"
promoted_to: "none"
source: hook
---

# S0042 · cd /c/Users/NguyenVD/workspace/mechops-robotics-backend && export PATH

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
cd /c/Users/NguyenVD/workspace/mechops-robotics-backend && export PATH="/c/Users/NguyenVD/tools/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin:/usr/games:/usr/local/games:/usr/lib/wsl/lib:/mnt/c/Program Files/Git/mingw64/bin:/mnt/c/Program Files/Git/usr/bin:/mnt/c/Users/NguyenVD/bin:/mnt/c/Program Files/Git/usr/bin:/mnt/c/Users/NguyenVD/AppData/Roaming/Code/User/globalStorage/github.copilot-chat/debugCommand:/mnt/c/Users/NguyenVD/AppData/Roaming/Code/User/globalStorage/github.copilot-chat/copilotCli:/mnt/c/Program Files/Eclipse Adoptium/jdk-21.0.12.101-hotspot/bin:/mnt/c/WINDOWS/system32:/mnt/c/WINDOWS:/mnt/c/WINDOWS/System32/Wbem:/mnt/c/WINDOWS/System32/WindowsPowerShell/v1.0:/mnt/c/WINDOWS/System32/OpenSSH:/mnt/c/Program Files/Git/cmd:/mnt/c/Program Files/Microsoft VS Code/bin:/mnt/c/Program Files/nodejs:/mnt/c/Program Files/WSL:/mnt/c/Users/NguyenVD/AppData/Local/Programs/Python/Python312/Scripts:/mnt/c/Users/NguyenVD/AppData/Local/Programs/Python/Python312:/mnt/c/Users/NguyenVD/AppData/Local/Programs/Python/Launcher:/mnt/c/WINDOWS/system32:/mnt/c/WINDOWS:/mnt/c/WINDOWS/System32/Wbem:/mnt/c/WINDOWS/System32/WindowsPowerShell/v1.0:/mnt/c/WINDOWS/System32/OpenSSH:/mnt/c/Program Files/Git/cmd:/mnt/c/Program Files/Microsoft VS Code/bin:/mnt/c/Users/NguyenVD/AppData/Roaming/Code/User/globalStorage/github.copilot-chat/debugCommand:/mnt/c/Users/NguyenVD/AppData/Roaming/Code/User/globalStorage/github.copilot-chat/copilotCli:/mnt/c/WINDOWS/system32:/mnt/c/WINDOWS:/mnt/c/WINDOWS/System32/Wbem:/mnt/c/WINDOWS/System32/WindowsPowerShell/v1.0:/mnt/c/WINDOWS/System32/OpenSSH:/mnt/c/Program Files/Git/cmd:/mnt/c/Users/NguyenVD/AppData/Local/Microsoft/WindowsApps:/mnt/c/Users/NguyenVD/.claude/bin:/mnt/c/Users/NguyenVD/.claude/bin:/mnt/c/Users/NguyenVD/.local/bin:/mnt/c/Users/NguyenVD/tools/gh/bin:/mnt/c/Users/NguyenVD/tools/bin" && git commit -q --amend -F - <<'EOF'\nHợp đồng: đồ thị đoạn đường, map-meta.graph, tải file bản đồ; mô tả cancel và seq\n\nTheo plan m2b-ban-do (clarify 4, 6), m3-do-thi-dat-cho (clarify 1, founder chốt 2026-12-08)\nvà m2b-coord-api-task (clarify 6, 13):\n- schemas/coord-graph.schema.json (mới): v, frame, nodes (id, x, y), segments (id, from, to,\n  lengthM > 0, zones), zones. Id theo pattern segmentId của coord-lease kênh C. Tập mở;\n  lỗi ngữ nghĩa do bên nạp kiểm. Chỉ  có tên, không if/then (typify sinh được).\n- map-meta: field tuỳ chọn graph (digest, uri, sizeBytes). Chỉ thêm.\n- coord.yaml: GET …/versions/{version}/file và …/versions/{version}/graph (cùng mTLS,\n  ETag = digest, Content-Length, 503 unavailable không trả bytes dở).\n- coord.yaml: cancelTask ghi thứ tự kiểm 428 → 400 → 404 → lặp key → 409 already_final →\n  412 version_mismatch (thêm response 400 bad_request); listTasks ghi watermark seq khi\n  phân trang (dùng seq của trang đầu). Chỉ thêm chữ, không đổi schema.\n- Vector coord-graph valid/invalid, map-meta có đồ thị; coord-event-map dùng mapId\n  xuong-1-layout cho glb để không che occupancy của xuong-1 (sửa ví dụ, không đổi schema).\n\nContract: api/ — thêm đồ thị đoạn đường, đường tải file bản đồ, mô tả cancel/seq (m2b-ban-do, m3-do-thi-dat-cho, m2b-coord-api-task)\nImplements: none\nEOF\ngit add api/testvectors/valid/error-*.json api/testvectors/valid/task-type-inspect.json && git commit -q -F - <<'EOF'\nHợp đồng: vector lỗi kênh A và task-type inspect (m2b-coord-api-task T9)\n\n- valid/error-thieu-idempotency-key, error-version-mismatch, error-already-final,\n  error-idempotency-conflict: body lỗi mà createTask/cancelTask sinh ra.\n- valid/task-type-inspect: loại thứ hai (schemaVersion 1) cho TAK-06, paramsSchema chỉ dùng\n  từ khoá dựng form mà hợp đồng liệt kê.\n\nContract: api/ — test vector cho lỗi kênh A và task-type (m2b-coord-api-task)\nImplements: none\nEOF\ngit add api/events.yaml api/README.md api/testvectors/valid/service-status-lwt-co-epoch.json && git commit -q -F - <<'EOF'\nHợp đồng: status chỉ huy và LWT có epoch, ACL ADR-0024, CN riêng cho cert MQTT\n\n- events.yaml coordStatus: chỉ instance chỉ huy kết nối; LWT mang epoch của nó; reason\n  thường gặp lwt/standby/shutdown (plan m2b-khung-service clarify 1). Không đổi schema.\n- events.yaml + README: quyền chỉ subscribe services/platform/events/# theo ADR-0024\n  (thay câu cũ services/platform/#); cert MQTT của robotics-backend có CN riêng vì EMQX\n  dùng CN làm client id (m2b-khung-service clarify 8).\n- README: bảng kênh thêm /file và /graph; điểm duyệt 6 (mapId riêng cho glb), 7 (graph.json).\n- Vector valid/service-status-lwt-co-epoch.\n\nContract: api/ — mô tả status/LWT, ACL ADR-0024, vector LWT có epoch (m2b-khung-service)\nImplements: none\nEOF\ngit status --short; git log --oneline -4 && git push -q origin contract/coord-v0.1.0-nhap && echo PUSHED
```

## Kết luận
**kept** — git commit --amend chỉ sửa message commit chưa push trên nhánh contract/coord-v0.1.0-nhap của robotics-backend; push thường (không force). Không mất gì.

_Đóng 2026-12-08T19:10:42Z · commit `04228a6`_

## Đã nâng thành
none
