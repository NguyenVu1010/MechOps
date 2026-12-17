#!/usr/bin/env bash
# SLM-30 (plan slam-e2e-headless): robotics-backend for the map pipeline, inside the edge network
# namespace (listens 127.0.0.1:8443 like a kernel next to the edge components). Coord API certs for
# this run go to /mapwork/api; the package `slam-mapping` is enabled with maps-source@1.
set -euo pipefail
W=/mapwork
T="${MAP_TENANT:-acme-map}"
BIN=/cache/target/debug
rm -rf "$W/api"
"$BIN/e2e-certs" "$W/api" --tenant "$T" --package slam-mapping
chmod 0644 "$W"/api/*  # the mapper runs as uid 10001
printf '{"tenants":{"%s":[{"id":"slam-mapping","provides":["maps-source@1"]}]}}\n' "$T" > "$W/packages.json"
exec "$BIN/rbe-service" \
  --instance-id e2e-map \
  --api-listen 127.0.0.1:8443 --health-listen 127.0.0.1:8081 \
  --tls-cert "$W/api/api-server.pem" --tls-key "$W/api/api-server.key" --client-ca "$W/api/api-ca.pem" \
  --database-url "$DATABASE_URL" \
  --mqtt-host emqx --mqtt-port 8883 --mqtt-cert /ca/coord.pem --mqtt-key /ca/coord.key --mqtt-ca /ca/ca.pem \
  --tenants "$T" --public-base-url https://localhost:8443 \
  --packages-file "$W/packages.json" --packages-scan-ms 500
