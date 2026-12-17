#!/usr/bin/env bash
# Chạy trong runner (e2e/compose.yml): build binary của các repo đội, sinh cert MQTT bộ `it` vào /ca.
set -euo pipefail
cd /w
cargo build --locked -p rbe-service -p rbe-testkit --bins
cd /pk
CARGO_TARGET_DIR=/cache/target/e2e-pk cargo build --locked -p sample-task-handler
/cache/target/debug/it-certs /ca
test -f /ca/ca.pem
