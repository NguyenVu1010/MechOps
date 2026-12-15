#!/usr/bin/env bash
# ./mo e2e — E2E repo chính (ADR-0030, plan v2-e2e). Chạy trên host (cần docker).
#   1. Postgres; build binary repo đội + cert MQTT (runner); EMQX (dựng lại khi CA mới).
#   2. Test Rust trong e2e/; output vào e2e/out/last.txt rồi vào tracker (track.py --cargo).
# Biến: E2E_RB_DIR, E2E_PK_DIR (mặc định ../mechops-*, tính từ e2e/), E2E_CARGO_TARGET,
# E2E_CARGO_HOME (tên volume cargo; máy dev nên trỏ về volume của robotics-backend).
set -euo pipefail
cd "$(dirname "$0")/.."
C=(docker compose -f e2e/compose.yml)
info() { printf '\033[36m%s\033[0m\n' "$*" >&2; }

"${C[@]}" up -d --wait postgres
info "build binary repo đội (robotics-backend, mechops-packages)..."
"${C[@]}" run --rm -T runner bash /e2e/build.sh
if "${C[@]}" run --rm -T runner test -f /ca/fresh; then
  "${C[@]}" up -d --force-recreate emqx
  "${C[@]}" run --rm -T runner rm -f /ca/fresh
else
  "${C[@]}" up -d emqx
fi
info "đợi EMQX mở 8883..."
for _ in $(seq 1 60); do
  "${C[@]}" run --rm -T runner bash -c 'exec 3<>/dev/tcp/emqx/8883' 2>/dev/null && break
  sleep 1
done
mkdir -p e2e/out
set +e
"${C[@]}" run --rm -T runner bash /e2e/run.sh 2>&1 | tee e2e/out/last.txt
rc=${PIPESTATUS[0]}
set -e
./mo e2e-track
exit "$rc"
