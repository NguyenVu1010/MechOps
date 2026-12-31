# explore-e2e (EXP-01, EXP-02, AMP-05): 3 TurtleBot3 mô phỏng tự khám phá (ADR-0037 mục 1).
# Gazebo Harmonic không giao diện, thế giới tb3_sandbox, Nav2 tham số nhẹ, slam_toolbox, amcl, explore_lite.
# Theo lượt đo của ADR-0037: một cầu /clock chung, bước vật lý 5 ms, robot cách nhau 8 s.
FROM ros:jazzy-ros-base-noble@sha256:72ddfbf080e5aa3f12270626523dbfd8f38a2becb494ef19d40850196bf33adb
ARG M_EXPLORE_COMMIT=f86f33e6b6a92c30d19d76b482874ccb9c984d4b
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update -qq \
 && apt-get install -y -qq --no-install-recommends git \
      ros-jazzy-nav2-bringup ros-jazzy-nav2-minimal-tb3-sim ros-jazzy-slam-toolbox \
      ros-jazzy-nav2-amcl ros-jazzy-ros-gz-sim ros-jazzy-ros-gz-bridge python3-yaml \
 && rm -rf /var/lib/apt/lists/*
# explore_lite từ m-explore-ros2, cùng commit với gói explore-maps (chỉ gói explore).
RUN mkdir -p /ws/src && cd /ws/src \
 && git init -q m-explore && cd m-explore \
 && git fetch -q --depth 1 https://github.com/robo-friends/m-explore-ros2 "$M_EXPLORE_COMMIT" \
 && git checkout -q FETCH_HEAD && rm -rf map_merge .git \
 && cd /ws && apt-get update -qq && rosdep update -q && rosdep install -y -q --from-paths src --ignore-src \
 && . /opt/ros/jazzy/setup.sh && colcon build --merge-install --cmake-args -DCMAKE_BUILD_TYPE=Release \
 && rm -rf /var/lib/apt/lists/* build log
COPY sim_patch.py tune_params.py /sim/
# Bản phủ của lượt đo: bỏ /clock khỏi cầu từng robot, bước vật lý 5 ms; tham số Nav2 nhẹ.
RUN python3 /sim/sim_patch.py /opt/ros/jazzy/share/nav2_minimal_tb3_sim \
 && python3 /sim/tune_params.py /opt/ros/jazzy/share/nav2_bringup/params/nav2_multirobot_params_all.yaml \
      /sim/nav2_light.yaml
COPY explore_sim_launch.py truth.py robot.sh slam_watch.sh /sim/
ENTRYPOINT ["bash", "/sim/robot.sh"]
