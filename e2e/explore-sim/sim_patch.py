"""Bản phủ nav2_minimal_tb3_sim của lượt đo ADR-0037 và của E2E explore (vị trí thật). Hỏng nếu mẫu
không còn (gói apt đổi)."""
import re
import sys

share = sys.argv[1]
bridge = f"{share}/configs/turtlebot3_waffle_bridge.yaml"
s = open(bridge).read()
clock = re.compile(r'# replace clock_bridge\n- topic_name: "/clock"\n(?:  .*\n){3}\n')
s, n = clock.subn("", s)
assert n == 1, "khối /clock trong cầu của robot không còn như lúc đo"
open(bridge, "w").write(s)

world = f"{share}/worlds/tb3_sandbox.sdf.xacro"
s = open(world).read()
assert s.count("<max_step_size>0.003</max_step_size>") == 1, "bước vật lý không còn là 3 ms"
s = s.replace("<max_step_size>0.003</max_step_size>", "<max_step_size>0.005</max_step_size>")
# Vị trí thật cho test E2E: world headless bỏ SceneBroadcaster nên Gazebo không phát vị trí model.
# Nạp nó cả khi headless, vị trí động 10 Hz (/world/default/dynamic_pose/info), cảnh 1 Hz.
broadcaster = re.compile(r'  <xacro:unless value="\$\(arg headless\)">\n'
                         r'(    <plugin\n      filename="gz-sim-scene-broadcaster-system"\n'
                         r'      name="gz::sim::systems::SceneBroadcaster">\n)'
                         r'    </plugin>\n  </xacro:unless>\n')
s, n = broadcaster.subn(lambda m: m.group(1) + "      <dynamic_pose_hertz>10</dynamic_pose_hertz>\n"
                        "      <state_hertz>1</state_hertz>\n    </plugin>\n", s)
assert n == 1, "khối SceneBroadcaster của world không còn như lúc viết bản phủ"
open(world, "w").write(s)
print("sim_patch ok")
