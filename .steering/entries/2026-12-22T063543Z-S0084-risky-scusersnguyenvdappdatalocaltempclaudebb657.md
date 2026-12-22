---
id: S0084
date: 2026-12-22T06:35:43Z
kind: risky
outcome: kept
title: "S=C:/Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f691"
decision: ""
reversible: yes
deciders: hook
revisit: 
area: infra
plan: slam-live-sim-e2e
milestone: M3
test_ids: []
supersedes: []
branch: "feat/slam-e2e"
commit: 73e3966
evidence: "docs/evidence/ci/2026-12-20T070018Z-fb5456e"
promoted_to: "none"
source: hook
---

# S0084 · S=C:/Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f691

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
S=/c/Users/NguyenVD/AppData/Local/Temp/claude/bb657f28194a187e/651f6916-13db-489e-84a2-5e5a974fce72/scratchpad/audit-pkg; B=/c/Users/NguyenVD/workspace/mechops-packages/packages/explore-maps/components/bridge/explore_maps\nrm -rf /backup && mkdir -p /backup && cp /*.py /backup/ && cd  && python - <<'EOF'\nimport re\ns=open("muts.py",encoding="utf-8").read()\nold78 = '''self.width, self.height, self.resolution, self.origin_x,\\n                             self.origin_y)'''\ns=s.replace('("G7","grid.py","'+old78+'","self.width, self.height, 1.0, self.origin_x,\\n                             self.origin_y)")',\n '("G7","grid.py","self.width, self.height, self.resolution, self.origin_x,","self.width, self.height, 1.0, self.origin_x,")')\ns=s.replace('("G8","grid.py","'+old78+'","self.width, self.height, self.resolution, self.origin_x,\\n                             0.0)")',\n '("G8","grid.py","self.origin_y, self.origin_yaw))","0.0, self.origin_yaw))")')\ns=s.replace(' ("C1",', ''' ("Y1","grid.py","self.origin_y, self.origin_yaw))","self.origin_y, 0.0))"),\n ("Y2","grid.py","{float(g.origin_yaw)!r}]","0.0]"),\n ("Y3","activemap.py","                    origin_yaw=yaw)","                    origin_yaw=0.0)"),\n ("Y4","grid.py",'struct.pack(">IIdddd", self.width, self.height,','struct.pack(">IIdddd", self.width, 0,'),\n ("P8","api.py",'accept="application/octet-stream")','accept="application/json")'),\n ("A15","activemap.py","    except (ValueError, IndexError, struct.error):\\n        raise _bad(\\\\"image\\\\") from None\\n","    except ZeroDivisionError:\\n        raise _bad(\\\\"image\\\\") from None\\n"),\n ("C1",''')\nopen("muts.py","w",encoding="utf-8").write(s)\nimport importlib,sys; sys.path.insert(0,"."); import muts\nprint(len(muts.M), [m[0] for m in muts.M if m[0][0] in "GYP" or m[0]=="A15"])\nEOF
```

## Kết luận
**kept** — Hook ghi lệnh rm -rf của test-auditor; lệnh chỉ xoá thư mục sao lưu trong scratchpad của auditor (biến S đặt cùng dòng, hook ghi bản chưa mở rộng)

_Đóng 2026-12-22T06:54:32Z · commit `73e3966`_

## Đã nâng thành
none
