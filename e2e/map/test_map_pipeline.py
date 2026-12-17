"""SLM-30 [I] (plan slam-e2e-headless): recorded bag on robot amr-01 -> zenoh bridge pair (mTLS) ->
scan session in the real `slam` image -> real `mapper` -> real robotics-backend. No agent, platform or
UI (that is SLM-01).

Runs in the edge network namespace, ROS domain 12, next to the session API (7400) and the kernel
(127.0.0.1:8443, Coord API with the platform certificate of this run).
"""

import hashlib
import http.client
import io
import json
import os
import ssl
import subprocess
import time
import unittest
import zipfile

TENANT = os.environ.get("MAP_TENANT", "acme-map")
API = "/mapwork/api"
SIGNAL = "/signal"
HERE = os.path.dirname(os.path.abspath(__file__))


def session(method, path, body=None):
    conn = http.client.HTTPConnection("127.0.0.1", 7400, timeout=30)
    try:
        conn.request(method, path, json.dumps(body) if body is not None else None,
                     {"Content-Type": "application/json"})
        r = conn.getresponse()
        return r.status, json.loads(r.read() or b"null")
    finally:
        conn.close()


def kernel(path):
    ctx = ssl.create_default_context(cafile=f"{API}/api-ca.pem")
    ctx.load_cert_chain(f"{API}/platform.pem", f"{API}/platform.key")
    conn = http.client.HTTPSConnection("localhost", 8443, context=ctx, timeout=30)
    try:
        conn.request("GET", path)
        r = conn.getresponse()
        return r.status, r.read()
    finally:
        conn.close()


def wait(what, check, within):
    deadline = time.monotonic() + within
    while time.monotonic() < deadline:
        try:
            v = check()
            if v:
                return v
        except (OSError, ValueError, http.client.HTTPException):
            pass
        time.sleep(2)
    raise AssertionError(f"timed out after {within} s waiting for {what}")


def services():
    r = subprocess.run(["ros2", "service", "list", "--no-daemon"], capture_output=True, text=True,
                       timeout=60)
    return set(r.stdout.split())


class MapPipeline(unittest.TestCase):
    def slm30_bag_to_backend_map_versions(self):
        map_id = f"e2e-room-{int(time.time())}"
        wait("session API", lambda: session("GET", "/healthz")[0] == 200, 120)
        wait("kernel API", lambda: kernel(f"/v1/tenants/{TENANT}/maps")[0] == 200, 180)

        st, s = session("POST", "/v1/sessions", {"mapId": map_id, "robots": ["amr-01"]})
        self.assertEqual(st, 201, s)
        sid = s["sessionId"]
        wait("/amr_01/mss/save", lambda: "/amr_01/mss/save" in services(), 120)

        seen_file = "/tmp/imu-seen"
        clock = subprocess.Popen(["python3", os.path.join(HERE, "clock.py"), seen_file])
        try:
            with open(f"{SIGNAL}/play", "w") as f:
                f.write("go")
            rc = wait("bag played on the robot", lambda: open(f"{SIGNAL}/played").read().strip(), 300)
            self.assertEqual(rc, "0", open(f"{SIGNAL}/play.log").read()[-2000:])
            seen = int(open(seen_file).read() or 0)
            self.assertGreater(seen, 1000, "robot IMU data did not reach the edge through the bridges")
            time.sleep(10)  # let the node drain queued scans
            st, s = session("POST", f"/v1/sessions/{sid}/close")
            self.assertEqual(st, 202, s)

            def finished():
                _, cur = session("GET", f"/v1/sessions/{sid}")
                return cur if cur["state"] in ("done", "failed", "cancelled") else None
            final = wait("session to finish", finished, 900)
        finally:
            clock.terminate()
        self.assertEqual(final["state"], "done", json.dumps(final))

        st, body = kernel(f"/v1/tenants/{TENANT}/maps")
        self.assertEqual(st, 200, body[:500])
        maps = {m["mapId"]: m for m in json.loads(body)["items"]}
        grid, mesh = maps.get(map_id), maps.get(f"{map_id}-3d")
        self.assertIsNotNone(grid, f"no 2D map {map_id} in robotics-backend: {sorted(maps)}")
        self.assertIsNotNone(mesh, f"no 3D map {map_id}-3d in robotics-backend: {sorted(maps)}")
        self.assertEqual((grid["version"], grid["format"]), (1, "ros-occupancy"))
        self.assertEqual((mesh["version"], mesh["format"]), (1, "glb"))

        st, data = kernel(f"/v1/tenants/{TENANT}/maps/{map_id}/versions/1/file")
        self.assertEqual(st, 200)
        self.assertEqual(f"sha256:{hashlib.sha256(data).hexdigest()}", grid["digest"])
        with zipfile.ZipFile(io.BytesIO(data)) as z:
            meta = z.read("map.yaml").decode()
            pgm = z.read("map.pgm")
        self.assertIn("image: map.pgm", meta)
        self.assertRegex(meta, r"resolution: 0\.05\b", "the package's default grid resolution")
        # P5 PGM: occupied cells are 0 (black) after the header; a grid with no wall is no map.
        header_end = pgm.index(b"255\n") + 4
        self.assertIn(0, pgm[header_end:], "the 2D grid has no occupied cell")
        st, glb = kernel(f"/v1/tenants/{TENANT}/maps/{map_id}-3d/versions/1/file")
        self.assertEqual(st, 200)
        self.assertEqual(glb[:4], b"glTF")
        self.assertEqual(f"sha256:{hashlib.sha256(glb).hexdigest()}", mesh["digest"])


if __name__ == "__main__":
    unittest.main()
