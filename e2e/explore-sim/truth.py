#!/usr/bin/env python3
"""Vị trí thật của từng robot trong Gazebo (frame thế giới), 5 Hz mỗi robot, nối vào /truth/poses.jsonl:
`{"t": <giây unix, đồng hồ máy>, "name", "x", "y", "yaw"}`. Test E2E so với `pose` của dashboard.

Đọc thẳng `/world/default/dynamic_pose/info` (gz.msgs.Pose_V, SceneBroadcaster) bằng gz-transport: cầu
ros_gz đổi sang TFMessage làm mất tên model. Model gốc trong Pose_V có vị trí theo thế giới.

    truth.py tb3_1 tb3_2 tb3_3
"""
import json
import math
import os
import sys
import threading
import time

from gz.msgs10.pose_v_pb2 import Pose_V
from gz.transport13 import Node

OUT = os.environ.get("TRUTH_DIR", "/truth")
TOPIC = "/world/default/dynamic_pose/info"


def main():
    robots = set(sys.argv[1:])
    os.makedirs(OUT, exist_ok=True)
    out = open(os.path.join(OUT, "poses.jsonl"), "a", buffering=1)
    last = {}

    def on_poses(m):
        now = time.time()
        for p in m.pose:
            if p.name not in robots or now - last.get(p.name, 0.0) < 0.2:
                continue
            last[p.name] = now
            q = p.orientation
            yaw = math.atan2(2 * (q.w * q.z + q.x * q.y), 1 - 2 * (q.y * q.y + q.z * q.z))
            out.write(json.dumps({"t": now, "name": p.name, "x": p.position.x,
                                  "y": p.position.y, "yaw": yaw}) + "\n")

    node = Node()
    if not node.subscribe(Pose_V, TOPIC, on_poses):
        sys.exit(f"không đăng ký được {TOPIC}")
    threading.Event().wait()


if __name__ == "__main__":
    main()
