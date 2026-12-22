#!/usr/bin/env bash
# explore-e2e: một mechops-agent (máy edge, không docker) enroll bằng token thật, và một ros2-probe khai
# 3 robot (clarify 5). Vị trí gửi mỗi 1 s như ADR-0037 ghi cho mô phỏng.
set -euo pipefail
BIN=/cache/target/debug
export MECHOPS_IDENTITY_DIR=/var/lib/mechops/id MECHOPS_BUFFER_DB=/var/lib/mechops/buffer.db \
  MECHOPS_OTA_DB=/var/lib/mechops/ota.db MECHOPS_PROBE_SOCKET=/run/mechops/agent.sock \
  MECHOPS_AGENT_KIND=edge MECHOPS_TELEMETRY_MS=1000
mkdir -p /var/lib/mechops /run/mechops
until [ -s /x/shared/token ] && exec 3<>/dev/tcp/x-platform/8443; do sleep 1; done 2>/dev/null
exec 3>&-
MECHOPS_ENROLL_TOKEN="$(cat /x/shared/token)" "$BIN/mechops-agent" enroll \
  --server https://x-platform:8443 --ca-file /x/ca/ca.pem
cat > /var/lib/mechops/probe.json <<'J'
{"robots": [{"deviceId": "tb3-1", "namespace": "/tb3_1"}, {"deviceId": "tb3-2", "namespace": "/tb3_2"},
 {"deviceId": "tb3-3", "namespace": "/tb3_3"}]}
J
"$BIN/mechops-agent" run &
agent=$!
until [ -S /run/mechops/agent.sock ]; do kill -0 "$agent"; sleep 0.5; done
"$BIN/ros2-probe" --config /var/lib/mechops/probe.json --socket /run/mechops/agent.sock --domain-id 31 &
probe=$!
wait -n "$agent" "$probe"
echo "x-agent: agent hoặc probe dừng" >&2
exit 1
