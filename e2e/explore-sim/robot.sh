#!/usr/bin/env bash
# explore-sim: 3 TB3 + Nav2 + slam_toolbox + amcl + explore_lite (explore_sim_launch.py).
set -eo pipefail
. /opt/ros/jazzy/setup.bash
. /ws/install/setup.bash
export PYTHONUNBUFFERED=1
# Binding Python của gz-transport/gz-msgs (gói vendor của ROS) cho truth.py.
export PYTHONPATH="/opt/ros/jazzy/opt/gz_transport_vendor/lib/python:/opt/ros/jazzy/opt/gz_msgs_vendor/lib/python:${PYTHONPATH:-}"
rm -f "${TRUTH_DIR:-/truth}/poses.jsonl"
exec ros2 launch /sim/explore_sim_launch.py
