#!/usr/bin/env bash
# explore-e2e: robotics-backend (rbe-service debug của bản clone). Cert Coord API = cert server của
# platform (clarify 2); client CA gộp CA platform, package-root và CA cert gói của lượt (e2e-certs).
# Robot đọc từ fleet file (chỗ đứt 6), gói từ packages file (clarify 4).
set -euo pipefail
BIN=/cache/target/debug
until [ -s /x/coord/coord.pem ]; do sleep 1; done
rm -rf /x/pkg
"$BIN/e2e-certs" /x/pkg --tenant default --package explore-maps
chmod -R a+rX /x/pkg
cat /x/ca/ca.pem /x/ca/package-root.pem /x/pkg/api-ca.pem > /x/rbe-client-ca.pem
devs=""
for i in 1 2 3; do devs="$devs${devs:+,}{\"deviceId\":\"tb3-$i\",\"capabilities\":[\"explore\",\"maps\"]}"; done
printf '{"v":1,"tenants":{"default":[%s]}}\n' "$devs" > /x/fleet.json
printf '{"tenants":{"default":[{"id":"explore-maps","provides":["explore-session@1","maps-source@1"]}]}}\n' \
  > /x/packages.json
exec "$BIN/rbe-service" \
  --instance-id e2e-explore \
  --api-listen 0.0.0.0:8443 --health-listen 127.0.0.1:8081 \
  --tls-cert /x/ca/server.pem --tls-key /x/ca/server.key --client-ca /x/rbe-client-ca.pem \
  --database-url "$DATABASE_URL" \
  --mqtt-host x-emqx --mqtt-port 8883 --mqtt-cert /x/coord/coord.pem --mqtt-key /x/coord/coord.key \
  --mqtt-ca /x/ca/ca.pem --tenants default --public-base-url https://x-rbe:8443 \
  --fleet-file /x/fleet.json --packages-file /x/packages.json --packages-scan-ms 500
