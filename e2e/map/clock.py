"""SLM-30 test scaffolding: /clock on the edge from the stamps of /amr_01/imu/data after the bridge.

The bag's time is days old; `slam` runs with use_sim_time and this node gives it the robot's time.
Real robots stamp with wall time and need none of this. Writes the number of IMU messages seen to
the file given as argv[1] (the test's proof that sensor data reached the edge).
"""

import os
import sys

import rclpy
from rclpy.executors import ExternalShutdownException
from rclpy.node import Node
from rclpy.qos import qos_profile_sensor_data
from rosgraph_msgs.msg import Clock
from sensor_msgs.msg import Imu


class ClockFromImu(Node):
    def __init__(self, out):
        super().__init__("e2e_clock_from_imu")
        self.out, self.seen, self.last = out, 0, None
        self.pub = self.create_publisher(Clock, "/clock", 10)
        self.create_subscription(Imu, "/amr_01/imu/data", self.on_imu, qos_profile_sensor_data)
        self.create_timer(1.0, self.flush)

    def on_imu(self, msg):
        self.seen += 1
        t = msg.header.stamp
        if self.last is None or (t.sec, t.nanosec) > self.last:
            self.last = (t.sec, t.nanosec)
            self.pub.publish(Clock(clock=t))

    def flush(self):
        with open(self.out + ".tmp", "w") as f:
            f.write(str(self.seen))
        os.replace(self.out + ".tmp", self.out)


def main():
    rclpy.init()
    try:
        rclpy.spin(ClockFromImu(sys.argv[1]))
    except (KeyboardInterrupt, ExternalShutdownException):
        pass  # the test stops this helper with SIGTERM when the session is over


if __name__ == "__main__":
    main()
