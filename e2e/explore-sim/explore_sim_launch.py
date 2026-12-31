# Dựa trên cloned_multi_tb3_simulation_launch.py của Nav2:
# Copyright (c) 2023 LG Electronics. Copyright (c) 2024 Open Navigation LLC. Apache-2.0.
"""3 TurtleBot3 trong tb3_sandbox (Gazebo Harmonic, không giao diện), mỗi robot: Nav2 + slam_toolbox
(lifecycle `slam_toolbox`), amcl (lifecycle `amcl`, không ai quản, probe bật khi nạp bản đồ), explore_lite
đọc `/<ns>/explore_map` (frame `world`): bản ghép của phiên mà gói explore-maps chỉ để lại cụm frontier
giao cho robot đó (ADR-0041).

Hệ toạ độ của nơi đó = frame thế giới Gazebo = frame `world`. Mỗi robot có TF tĩnh `world → map` bằng vị
trí spawn (bản đồ SLAM của robot bắt đầu ở đó), để explore_lite đặt robot lên bản đồ chung.
"""
import os
import tempfile
from pathlib import Path

import yaml
from ament_index_python.packages import get_package_share_directory
from launch import LaunchDescription
from launch.actions import (AppendEnvironmentVariable, ExecuteProcess, GroupAction,
                            IncludeLaunchDescription, TimerAction)
from launch.launch_description_sources import PythonLaunchDescriptionSource
from launch_ros.actions import Node

# Phải khớp vị trí xuất phát test khai trong POST /v1/scans (e2e/tests/common/explore.rs).
ROBOTS = {"tb3_1": (-2.0, -0.5, 0.0), "tb3_2": (-2.0, 0.5, 0.0), "tb3_3": (0.55, 0.55, 0.0)}
PARAMS = "/sim/nav2_light.yaml"


def generate_launch_description():
    bringup = get_package_share_directory("nav2_bringup")
    sim = get_package_share_directory("nav2_minimal_tb3_sim")
    amcl = yaml.safe_load(open(PARAMS))["amcl"]["ros__parameters"]
    world_sdf = tempfile.mktemp(prefix="explore_", suffix=".sdf")
    ld = [
        AppendEnvironmentVariable("GZ_SIM_RESOURCE_PATH", os.path.join(sim, "models")),
        AppendEnvironmentVariable("GZ_SIM_RESOURCE_PATH", str(Path(sim).parent.resolve())),
        ExecuteProcess(cmd=["xacro", "-o", world_sdf, "headless:=True",
                            os.path.join(sim, "worlds", "tb3_sandbox.sdf.xacro")]),
        TimerAction(period=2.0, actions=[ExecuteProcess(cmd=["gz", "sim", "-r", "-s", world_sdf],
                                                        output="screen")]),
        # Một cầu /clock chung (cầu từng robot đã bỏ /clock, sim_patch.py).
        Node(package="ros_gz_bridge", executable="parameter_bridge", name="clock_bridge",
             arguments=["/clock@rosgraph_msgs/msg/Clock[gz.msgs.Clock"], output="screen"),
        # Vị trí thật của 3 robot, đọc thẳng từ gz-transport (truth.py).
        ExecuteProcess(cmd=["python3", "/sim/truth.py", *ROBOTS], name="truth", output="screen"),
    ]
    for i, (ns, (x, y, yaw)) in enumerate(ROBOTS.items()):
        tf = [("/tf", f"/{ns}/tf"), ("/tf_static", f"/{ns}/tf_static")]
        robot = GroupAction([
            IncludeLaunchDescription(
                PythonLaunchDescriptionSource(os.path.join(bringup, "launch", "tb3_simulation_launch.py")),
                launch_arguments={
                    "namespace": ns, "use_namespace": "True", "use_sim_time": "True",
                    "params_file": PARAMS, "autostart": "True", "slam": "True",
                    "map": os.path.join(bringup, "maps", "tb3_sandbox.yaml"),
                    "use_rviz": "False", "use_simulator": "False", "headless": "True",
                    "use_robot_state_pub": "True", "robot_name": ns,
                    "x_pose": str(x), "y_pose": str(y), "z_pose": "0.01",
                    "roll": "0.0", "pitch": "0.0", "yaw": str(yaw),
                }.items()),
            Node(package="tf2_ros", executable="static_transform_publisher", namespace=ns,
                 name="world_to_map", remappings=tf, parameters=[{"use_sim_time": True}],
                 arguments=["--x", str(x), "--y", str(y), "--yaw", str(yaw),
                            "--frame-id", "world", "--child-frame-id", "map"]),
            # AMCL: lifecycle không ai quản; probe configure/activate khi robot nạp bản đồ đang dùng.
            Node(package="nav2_amcl", executable="amcl", namespace=ns, name="amcl", remappings=tf,
                 parameters=[{**amcl, "use_sim_time": True}], output="screen"),
            # slam_toolbox phải active trước explore_lite (slam_watch.sh, S0090).
            TimerAction(period=12.0, actions=[ExecuteProcess(
                cmd=["bash", "/sim/slam_watch.sh", ns], name=f"slam_watch_{ns}", output="screen")]),
            TimerAction(period=20.0, actions=[
                Node(package="explore_lite", executable="explore", namespace=ns, name="explore",
                     remappings=tf, output="screen",
                     parameters=[{"use_sim_time": True, "robot_base_frame": "base_link",
                                  # Bản đồ riêng: chỉ còn cụm frontier gói giao cho robot này (ADR-0041).
                                  "costmap_topic": f"/{ns}/explore_map",
                                  "costmap_updates_topic": f"/{ns}/explore_map_updates",
                                  "visualize": False, "planner_frequency": 0.5,
                                  "progress_timeout": 30.0, "potential_scale": 3.0,
                                  "orientation_scale": 0.0, "gain_scale": 1.0,
                                  "transform_tolerance": 0.5, "min_frontier_size": 0.5,
                                  "return_to_init": False}]),
                # Robot đứng yên tới khi có phiên quét (probe gửi true khi mở phiên).
                TimerAction(period=5.0, actions=[ExecuteProcess(
                    cmd=["ros2", "topic", "pub", "--once", "-w", "1", f"/{ns}/explore/resume",
                         "std_msgs/msg/Bool", "{data: false}"])]),
            ]),
        ])
        # Robot cách nhau 8 s: khởi động cùng lúc thỉnh thoảng làm mất TF odom (ADR-0037).
        ld.append(TimerAction(period=5.0 + 8.0 * i, actions=[robot]))
    return LaunchDescription(ld)
