---
id: S0079
date: 2026-12-20T05:51:40Z
kind: risky
outcome: kept
title: "cd /c/Users/NguyenVD/workspace/mechops-platform; W=/tmp/form; rm -rf $"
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
commit: c910d38
evidence: "docs/evidence/ci/2026-12-18T192936Z-8ab4547"
promoted_to: "none"
source: hook
---

# S0079 · cd /c/Users/NguyenVD/workspace/mechops-platform; W=/tmp/form; rm -rf $

## Vì sao đụng tới
Hook PreToolUse ghi tự động khi thấy lệnh có sức phá hoại.

## Lệnh
```
cd /c/Users/NguyenVD/workspace/mechops-platform; W=/tmp/form; rm -rf ; mkdir -p /lib; cp dashboard/lib/package-config*.ts /lib/; cp dashboard/app/packages/page.tsx dashboard/components/PackageConfigForm.tsx server/tests/it_package_config_form.rs /\ncat > /tmp/w1.py <<'E'\nimport sys\nW=sys.argv[1]\np=W+'/lib/package-config.test.ts'; s=open(p,encoding='utf-8').read()\nm='test("APP-23 an empty string already saved'\nassert s.count(m)==1\ns=s.replace(m,'''test("APP-23 a required object is created when its fields are all optional", () => {\n  const grid = { type: "object", properties: { b: { type: "number" } } };\n  const s: JsonSchema = { type: "object", required: ["grid"], properties: { grid, name: { type: "string" } } };\n  assert.deepEqual(configRequest(s, undefined, { name: "n" }).config, { name: "n", grid: {} });\n});\n\ntest("APP-23 clearing the last field of an optional object removes the object", () => {\n  const grid = { type: "object", required: ["a"], properties: { a: { type: "string" } } };\n  const s: JsonSchema = { type: "object", properties: { grid, name: { type: "string" } } };\n  assert.deepEqual(configRequest(s, { grid: { a: "x" }, name: "n" }, { "grid.a": "" }).config, { name: "n" });\n});\n\ntest("APP-23 a saved config that no longer fits the manifest is reported without any edit", () => {\n  // Phiên bản mới cấm khoá cũ: gửi bản đã lọc và nói rõ khoá nào bị bỏ.\n  assert.deepEqual(configRequest(slam, { ...OK, gone: 1, grid: { old: 2 } }, {}), {\n    config: { ...OK, grid: {} },\n    errors: {},\n    dropped: ["gone", "grid.old"],\n  });\n  // Phiên bản mới thêm trường bắt buộc, hoặc siết dạng: báo tại trường.\n  assert.deepEqual(configRequest(slam, { frame: "map" }, {}), { errors: { edgeEndpoint: "Bắt buộc" } });\n  assert.deepEqual(Object.keys(configRequest(slam, { ...OK, frame: "12345" }, {}).errors), ["frame"]);\n  // Phiên bản mới không còn khối : platform chỉ nhận .\n  assert.deepEqual(configRequest(undefined, { a: 1 }, {}), { config: {}, errors: {}, dropped: ["a"] });\n});\n\n'''+m)\nopen(p,'w',encoding='utf-8',newline='\n').write(s)\nE\nPYTHONUTF8=1 python "" ""\ncat > /tmp/runform.sh <<'E'\ncd /c/Users/NguyenVD/workspace/mechops-platform\ntar -C /tmp/form -cf - lib | docker compose -f docker-compose.dev.yml exec -T dev bash -c 'rm -rf /tmp/form; mkdir -p /tmp/form; tar -C /tmp/form -xf -; cd /tmp/form; node --experimental-strip-types --no-warnings --test --test-reporter=tap lib/package-config.test.ts | grep -E "^(not )?ok |^# (pass|fail)|error:"'\nE\nbash /tmp/runform.sh
```

## Kết luận
**kept** — Chỉ xoá thư mục tạm và container, volume của bộ test; không đụng dữ liệu dự án

_Đóng 2026-12-20T06:16:32Z · commit `704fd20`_

## Đã nâng thành
none
