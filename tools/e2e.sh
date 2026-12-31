#!/usr/bin/env bash
# ./mo e2e — E2E repo chính (ADR-0030, plan v2-e2e). Chạy trên host (cần docker).
#   1. Postgres; build binary repo đội + cert MQTT (runner); EMQX (dựng lại khi CA mới).
#   2. Test Rust trong e2e/; output vào e2e/out/last.txt rồi vào tracker (track.py --cargo).
#   3. Bài bản đồ không giao diện (SLM-30, profile `map`): image thật của gói slam-mapping +
#      rbe-service; output nối vào e2e/out/last.txt. Service và volume của bài dọn sau khi chạy.
# E2E_SUITES: "rust map" (mặc định), hoặc một phần; "explore" (EXP-01/02, AMP-05) chỉ chạy khi gọi tên.
# E2E_KEEP=1 giữ service của bài explore sau khi chạy để xem log.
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
if [[ " $SUITES " == *" explore "* ]]; then
  # EXP-01, EXP-02, AMP-05 (plan explore-e2e): binary debug của bản clone từng repo đội, image robot mô
  # phỏng và image gói explore-maps; test trong runner. Service và volume của bài dọn sau khi chạy.
  X=("${C[@]}" --profile explore)
  X_SVC=(x-test x-browser x-dash x-agent x-sim x-maps x-net x-rbe x-platform x-emqx x-init x-pg)
  x_clean() {
    "${X[@]}" rm -sfv "${X_SVC[@]}" >/dev/null 2>&1 || true
    docker volume rm mechops-e2e_x-state mechops-e2e_x-truth >/dev/null 2>&1 || true
  }
  dev_build() {  # <thư mục repo> <lệnh cargo...>
    # cd vào repo rồi dùng đường dẫn tương đối: docker qua shim WSL không hiểu đường dẫn /c/... .
    local d=$1; shift
    (cd "$d" && docker compose -f docker-compose.dev.yml up -d dev >/dev/null \
      && docker compose -f docker-compose.dev.yml exec -T dev "$@")
  }
  # Cùng gốc với compose: đường dẫn tính từ e2e/.
  PL_DIR="$(cd e2e && cd "${E2E_PLATFORM_DIR:-../../mechops-platform}" && pwd)"
  AG_DIR="$(cd e2e && cd "${E2E_AGENT_DIR:-../../mechops-agent}" && pwd)"
  RB_DIR="$(cd e2e && cd "${E2E_RB_DIR:-../../mechops-robotics-backend}" && pwd)"
  info "bài khám phá (EXP-01/02, AMP-05): build binary platform, agent, robotics-backend..."
  dev_build "$PL_DIR" cargo build --locked -p mechops-server
  dev_build "$AG_DIR" cargo build --locked -p mechops-agent -p ros2-probe
  dev_build "$RB_DIR" cargo build --locked -p rbe-service -p rbe-testkit --bins
  # Nhường RAM cho Gazebo + 3 Nav2: binary đã nằm trong volume target, container dev và broker/DB
  # của các suite khác không cần nữa (S0088).
  for d in "$PL_DIR" "$AG_DIR" "$RB_DIR"; do
    (cd "$d" && docker compose -f docker-compose.dev.yml --profile ros stop >/dev/null 2>&1) || true
  done
  "${C[@]}" stop emqx postgres >/dev/null 2>&1 || true
  info "build image robot mô phỏng, gói explore-maps, dashboard và trình duyệt (AMP-05 qua Settings, S0110)..."
  "${X[@]}" build x-sim x-maps x-dash x-browser
  # Evidence ghi bản mã của từng repo đội mà lượt này build (dashboard, binary, gói), kể cả có sửa chưa commit.
  PK_DIR="$(cd e2e && cd "${E2E_PK_DIR:-../../mechops-packages}" && pwd)"
  for d in "$PL_DIR" "$AG_DIR" "$RB_DIR" "$PK_DIR"; do
    # cd rồi gọi git: với MSYS_NO_PATHCONV=1, git.exe trên Windows không hiểu `git -C /c/...`.
    (cd "$d" && echo "bản mã $(basename "$d"): $(git rev-parse HEAD) ($(git branch --show-current))$( [ -n "$(git status --porcelain -uno)" ] && echo ', có sửa chưa commit')")
  done | tee -a e2e/out/last.txt
  x_clean
  # x-test chạy bằng root nên trên host Linux file của lượt trước thuộc root: xoá bằng chính container.
  rm -rf e2e/out/explore 2>/dev/null \
    || "${X[@]}" run --rm -T --no-deps --entrypoint rm x-test -rf /e2e/out/explore
  mkdir -p e2e/out/explore
  "${X[@]}" up -d --wait x-pg
  "${X[@]}" run --rm -T x-init
  "${X[@]}" up -d x-emqx x-platform x-rbe x-net x-maps x-sim x-agent x-dash x-browser
  set +e
  "${X[@]}" run --rm -T x-test > e2e/out/explore/test.txt 2>&1 &
  tpid=$!
  # AMP-05: test xin khởi động lại platform bằng file tín hiệu (runner không có docker).
  while kill -0 "$tpid" 2>/dev/null; do
    if [ -f e2e/out/explore/restart-platform ] && [ ! -f e2e/out/explore/restart-platform.done ]; then
      info "khởi động lại platform (AMP-05)..."
      "${X[@]}" restart x-platform >/dev/null 2>&1 && touch e2e/out/explore/restart-platform.done
    fi
    # AMP-05: sau khi bật lại bản đồ, mỗi robot quay tại chỗ một vòng (cmd_vel) để AMCL
    # khớp laser như robot thật khi chạy (S0108, founder giữ AMCL 2026-12-30).
    if [ -f e2e/out/explore/spin-robots ] && [ ! -f e2e/out/explore/spin-robots.done ]; then
      info "robot quay tại chỗ một vòng (AMP-05)..."
      # Script đi qua stdin: shim docker chạy `wsl.exe -- docker …` qua một lớp shell nên `$` và dấu
      # nháy trong tham số bị đọc lại (lượt 41: `$ns` thành rỗng, `//spin`). stdin đi nguyên vẹn.
      "${X[@]}" exec -T x-sim bash -s > e2e/out/explore/spin.txt 2>&1 <<'SPIN'
. /opt/ros/jazzy/setup.bash
# cmd_vel thẳng, không qua action spin của Nav2: spin hủy (703 COLLISION_AHEAD) khi robot đứng sát
# tường (lượt 42), còn TurtleBot tròn quay tại chỗ không chạm gì. 0,8 rad/s × 10 s ≈ 8 rad (> 2π, có dư
# cho lúc tăng tốc; test đòi ≥ 2π theo vị trí thật).
for ns in tb3_1 tb3_2 tb3_3; do
  ( timeout 25 ros2 topic pub -r 10 -t 100 "/$ns/cmd_vel" geometry_msgs/msg/Twist "{angular: {z: 0.8}}"
    timeout 10 ros2 topic pub -r 10 -t 5 "/$ns/cmd_vel" geometry_msgs/msg/Twist "{}" ) &
done
wait
SPIN
      touch e2e/out/explore/spin-robots.done
    fi
    sleep 2
  done
  wait "$tpid"
  r=$?
  set -e
  cat e2e/out/explore/test.txt | tee -a e2e/out/last.txt
  if [ "$r" -ne 0 ]; then
    # Cả lượt, không cắt đuôi: lỗi của lượt explore thường nằm giữa lượt (S0092). Bỏ cảnh báo
    # mạng của rustdds (hàng nghìn dòng mỗi phút khi broker DDS của sim tắt).
    "${X[@]}" logs --no-color x-agent x-maps x-rbe x-platform x-dash x-browser x-init 2>&1 | grep -v rustdds > e2e/out/explore/logs.txt || true
    "${X[@]}" logs --no-color x-sim > e2e/out/explore/sim.txt 2>&1 || true
    # Vị trí thật (Gazebo) của lượt đỏ: volume x-truth bị xoá khi dọn, mà thiếu nó thì không dựng lại
    # được robot đã đi đâu (S0112).
    "${X[@]}" run --rm -T --no-deps --entrypoint bash x-test -c 'cp -r /truth /e2e/out/explore/truth' \
      >/dev/null 2>&1 || true
    info "log thành phần: e2e/out/explore/logs.txt, sim.txt, truth/"
    rc=$r
  fi
  [ -n "${E2E_KEEP:-}" ] || x_clean
fi
./mo e2e-track
exit "$rc"
