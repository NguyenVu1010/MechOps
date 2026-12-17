#!/usr/bin/env bash
# ./mo e2e — E2E repo chính (ADR-0030, plan v2-e2e). Chạy trên host (cần docker).
#   1. Postgres; build binary repo đội + cert MQTT (runner); EMQX (dựng lại khi CA mới).
#   2. Test Rust trong e2e/; output vào e2e/out/last.txt rồi vào tracker (track.py --cargo).
#   3. Bài bản đồ không giao diện (SLM-30, profile `map`): image thật của gói slam-mapping +
#      rbe-service; output nối vào e2e/out/last.txt. Service và volume của bài dọn sau khi chạy.
# E2E_SUITES: "rust map" (mặc định), hoặc một trong hai.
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
SUITES="${E2E_SUITES:-rust map}"
: > e2e/out/last.txt
rc=0
if [[ " $SUITES " == *" rust "* ]]; then
  set +e
  "${C[@]}" run --rm -T runner bash /e2e/run.sh 2>&1 | tee -a e2e/out/last.txt
  r=${PIPESTATUS[0]}
  set -e
  [ "$r" -eq 0 ] || rc=$r
fi
if [[ " $SUITES " == *" map "* ]]; then
  M=("${C[@]}" --profile map)
  MAP_SVC=(map-test map-robot-ros map-robot map-mapper map-slam map-kernel map-edge map-certs)
  map_clean() {
    "${M[@]}" rm -sfv "${MAP_SVC[@]}" >/dev/null 2>&1 || true
    docker volume rm mechops-e2e_map-signal mechops-e2e_map-data mechops-e2e_map-work \
      mechops-e2e_map-certs >/dev/null 2>&1 || true
  }
  map_clean
  info "bài bản đồ (SLM-30): build image gói..."
  "${M[@]}" build map-edge map-slam map-mapper
  set +e
  "${M[@]}" run --rm -T map-test 2>&1 | tee -a e2e/out/last.txt
  r=${PIPESTATUS[0]}
  set -e
  if [ "$r" -ne 0 ]; then
    "${M[@]}" logs --no-color --tail 60 map-kernel map-mapper map-slam map-edge map-robot map-robot-ros \
      > e2e/out/map-logs.txt 2>&1 || true
    info "log thành phần: e2e/out/map-logs.txt"
    rc=$r
  fi
  map_clean
else
  info "bỏ qua suite map (E2E_SUITES=\"$SUITES\"): SLM-30 không chạy lượt này (ADR-0035)"
fi
./mo e2e-track
exit "$rc"
