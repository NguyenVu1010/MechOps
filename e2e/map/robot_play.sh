#!/usr/bin/env bash
# SLM-30: the "robot" amr-01 (ROS domain 11, robot bridge's network namespace). Waits for the test's
# signal, then plays the recorded bag's sensor topics un-namespaced, as a robot publishes them; the
# robot bridge adds /amr_01. No /clock: it is not a sensor topic and does not cross the bridge.
. /opt/ros/jazzy/setup.bash  # before set -u: ROS setup reads unset variables
set -uo pipefail
until [ -f /signal/play ]; do sleep 1; done
ros2 bag play /bag --playback-duration "${PLAY_S:-60}" --disable-keyboard-controls \
  --topics /lidar/points /imu/data /wheel/odom /gnss/fix > /signal/play.log 2>&1
echo $? > /signal/played.tmp && mv /signal/played.tmp /signal/played
exec sleep infinity
