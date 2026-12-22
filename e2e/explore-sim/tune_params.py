"""Sinh nav2_light.yaml từ tham số nhiều robot của Nav2: giảm tần số để 3 robot vừa máy dev (ADR-0037)."""
import yaml, sys
src, dst = sys.argv[1], sys.argv[2]
p = yaml.safe_load(open(src))
def rp(node): return p.setdefault(node, {}).setdefault("ros__parameters", {})
rp("controller_server")["controller_frequency"] = 10.0
lc = rp("local_costmap")["local_costmap"]["ros__parameters"] if "local_costmap" in rp("local_costmap") else rp("local_costmap")
for name, upd, pub in (("local_costmap", 2.0, 1.0), ("global_costmap", 0.5, 0.5)):
    c = p[name][name]["ros__parameters"]
    c["update_frequency"], c["publish_frequency"], c["transform_tolerance"] = upd, pub, 1.0
rp("bt_navigator")["transform_tolerance"] = 1.0
if "velocity_smoother" in p: rp("velocity_smoother")["smoothing_frequency"] = 10.0
if "collision_monitor" in p: rp("collision_monitor")["transform_tolerance"] = 1.0
st = rp("slam_toolbox")
st.update({"transform_publish_period": 0.05, "map_update_interval": 2.0, "minimum_travel_distance": 0.1,
           "minimum_travel_heading": 0.1, "throttle_scans": 1, "transform_timeout": 0.5,
           "tf_buffer_duration": 30.0})
yaml.safe_dump(p, open(dst, "w"), sort_keys=False)
print("ok", st.get("solver_plugin"), p["controller_server"]["ros__parameters"]["controller_frequency"])
