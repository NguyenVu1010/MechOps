---
id: S0068
date: 2026-12-17T13:11:21Z
kind: risky
outcome: kept
title: "cd /c/Users/NguyenVD/workspace/mechops-packages/packages/slam-mapping/"
decision: ""
reversible: yes
deciders: hook
revisit: 
area: infra
plan: 
milestone: M1
test_ids: []
supersedes: []
branch: "feat/ban-do-slam"
commit: 2e51b8f
evidence: "docs/evidence/ci/2026-12-15T185722Z-2f7b39f"
promoted_to: "none"
source: hook
---

# S0068 · cd /c/Users/NguyenVD/workspace/mechops-packages/packages/slam-mapping/

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
cd /c/Users/NguyenVD/workspace/mechops-packages/packages/slam-mapping/components/mapper && perl -0pi -e 's/# Test stage \(\.\/mo verify, \.\/mo test-integration\): \+ openssl CLI to mint throwaway test\n# certificates\. Not shipped\.\nFROM base AS test\nRUN apt-get update \\\n && apt-get install -y --no-install-recommends openssl \\\n && rm -rf \/var\/lib\/apt\/lists\/\*\n/# Test stage (.\/mo verify, .\/mo test-integration). The tests mint throwaway certificates with the\n# openssl CLI the python base image already ships. Not shipped itself.\nFROM base AS test\n/' Dockerfile && sed -n 22,35p Dockerfile; MSYS_NO_PATHCONV=1 wsl -d Ubuntu-24.04 -e bash /mnt/c/Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f6916-13db-489e-84a2-5e5a974fce72/scratchpad/qt.sh 25 8
```

## Kết luận
**kept** — Lệnh cd sang mechops-packages để chạy test gói slam-mapping; không phá gì

_Đóng 2026-12-17T13:17:49Z · commit `2e51b8f`_

## Đã nâng thành
none
