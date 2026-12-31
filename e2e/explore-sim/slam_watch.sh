#!/usr/bin/env bash
# slam_watch.sh <ns>: slam_toolbox của robot <ns> phải ở active trước khi explore_lite chạy.
# Launch của slam_toolbox bật node theo chuỗi sự kiện (configure xong mới activate); máy tải nặng
# thì đôi khi lỡ sự kiện và node đứng ở inactive (E2E explore lượt 6, S0090). Robot thật có
# bringup riêng lo việc này; ở sim thì bước này lo. Hỏi tối đa 60 s.
ns=$1
for _ in $(seq 1 30); do
  state=$(timeout 8 ros2 lifecycle get "/$ns/slam_toolbox" 2>/dev/null | awk '{print $1}')
  case "$state" in
    active) echo "slam_watch $ns: active"; exit 0 ;;
    unconfigured) timeout 15 ros2 lifecycle set "/$ns/slam_toolbox" configure >/dev/null 2>&1 ;;
    inactive) echo "slam_watch $ns: inactive -> activate"
              timeout 15 ros2 lifecycle set "/$ns/slam_toolbox" activate >/dev/null 2>&1 ;;
  esac
  sleep 2
done
echo "slam_watch $ns: slam_toolbox chưa active sau 60 s" >&2
exit 1
