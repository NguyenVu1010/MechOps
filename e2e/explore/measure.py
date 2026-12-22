#!/usr/bin/env python3
"""explore-e2e (EXP-01, clarify 8): so bản đồ quét với bản đồ thật của thế giới mô phỏng.

    measure.py <map.zip> <truth.yaml> '<[[x, y], ...] vị trí xuất phát>'

In JSON: coverage (tỉ lệ ô trống đi tới được của bản thật mà bản quét biết), wall_median / wall_p90 (m,
khoảng cách từ ô chiếm của bản quét tới ô chiếm gần nhất của bản thật), và số ô. Hai bản cùng frame thế
giới (frame phiên quét = frame Gazebo). Chỉ thư viện chuẩn: zip của gói nén deflate.
"""
import json
import math
import os
import sys
import zipfile
from collections import deque


def read_pgm(raw):
    toks, i = [], 0
    while len(toks) < 4:  # P5, width, height, maxval; bỏ dòng chú thích
        while raw[i:i + 1].isspace():
            i += 1
        if raw[i:i + 1] == b"#":
            i = raw.index(b"\n", i) + 1
            continue
        j = i
        while not raw[j:j + 1].isspace():
            j += 1
        toks.append(raw[i:j].decode())
        i = j
    assert toks[0] == "P5", toks[0]
    w, h = int(toks[1]), int(toks[2])
    px = raw[i + 1:i + 1 + w * h]
    assert len(px) == w * h, "PGM ngắn"
    return w, h, px


def read_yaml(text):
    out = {}
    for line in text.splitlines():
        if ":" in line:
            k, v = line.split(":", 1)
            out[k.strip()] = v.strip()
    return out


class Grid:
    """Trinary theo ngưỡng map_server: 1 chiếm, 0 trống, -1 chưa biết. Hàng 0 của ảnh là hàng TRÊN."""

    def __init__(self, yaml_text, pgm):
        y = read_yaml(yaml_text)
        self.res = float(y["resolution"])
        ox, oy, oyaw = (float(v) for v in y["origin"].strip("[]").split(","))
        assert abs(oyaw) < 1e-9, f"origin yaw {oyaw} chưa hỗ trợ"
        self.ox, self.oy = ox, oy
        occ, free = float(y.get("occupied_thresh", 0.65)), float(y.get("free_thresh", 0.196))
        negate = int(y.get("negate", "0"))
        self.w, self.h, px = read_pgm(pgm)
        self.cells = []
        for r in range(self.h):  # r = hàng lưới tính từ dưới
            row = px[(self.h - 1 - r) * self.w:(self.h - r) * self.w]
            out = []
            for v in row:
                p = v / 255.0 if negate else (255 - v) / 255.0
                out.append(1 if p > occ else (0 if p < free else -1))
            self.cells.append(out)

    def at(self, x, y):
        c, r = math.floor((x - self.ox) / self.res), math.floor((y - self.oy) / self.res)
        if 0 <= c < self.w and 0 <= r < self.h:
            return self.cells[r][c]
        return -1

    def center(self, c, r):
        return self.ox + (c + 0.5) * self.res, self.oy + (r + 0.5) * self.res


def main():
    zpath, truth_yaml, starts = sys.argv[1], sys.argv[2], json.loads(sys.argv[3])
    with zipfile.ZipFile(zpath) as z:
        scan = Grid(z.read("map.yaml").decode(), z.read("map.pgm"))
    ty = open(truth_yaml).read()
    tpgm = open(os.path.join(os.path.dirname(os.path.abspath(truth_yaml)), read_yaml(ty)["image"]),
                "rb").read()
    truth = Grid(ty, tpgm)

    # Ô trống đi tới được từ các vị trí xuất phát (4 hướng, trên bản thật).
    seen, q = set(), deque()
    for x, y in starts:
        c, r = math.floor((x - truth.ox) / truth.res), math.floor((y - truth.oy) / truth.res)
        if truth.cells[r][c] == 0:
            seen.add((c, r))
            q.append((c, r))
    while q:
        c, r = q.popleft()
        for dc, dr in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            n = (c + dc, r + dr)
            if 0 <= n[0] < truth.w and 0 <= n[1] < truth.h and n not in seen \
                    and truth.cells[n[1]][n[0]] == 0:
                seen.add(n)
                q.append(n)
    known = sum(1 for c, r in seen if scan.at(*truth.center(c, r)) != -1)

    # Lệch tường: mỗi ô chiếm của bản quét → ô chiếm gần nhất của bản thật trong 1 m.
    occ_truth = {(c, r) for r in range(truth.h) for c in range(truth.w) if truth.cells[r][c] == 1}
    win = int(1.0 / truth.res)
    dists = []
    for r in range(scan.h):
        for c in range(scan.w):
            if scan.cells[r][c] != 1:
                continue
            x, y = scan.center(c, r)
            tc, tr = math.floor((x - truth.ox) / truth.res), math.floor((y - truth.oy) / truth.res)
            best = None
            for dr in range(-win, win + 1):
                for dc in range(-win, win + 1):
                    if (tc + dc, tr + dr) in occ_truth:
                        d2 = dc * dc + dr * dr
                        if best is None or d2 < best:
                            best = d2
            dists.append(math.sqrt(best) * truth.res if best is not None else 1.0)
    dists.sort()
    pick = (lambda f: dists[min(len(dists) - 1, int(f * len(dists)))]) if dists else (lambda f: None)
    print(json.dumps({"coverage": known / len(seen) if seen else 0.0, "reachable": len(seen),
                      "known": known, "occupied": len(dists), "wall_median": pick(0.5),
                      "wall_p90": pick(0.9)}))


if __name__ == "__main__":
    main()
