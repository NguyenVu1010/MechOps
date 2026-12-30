#!/usr/bin/env bash
# explore-e2e: test Rust (EXP-01, EXP-02, EXP-16, AMP-05) trong runner. Output thường của libtest cho track.py.
set -euo pipefail
cd /e2e
mkdir -p "$E2E_X_OUT"
CARGO_TARGET_DIR=/cache/target/e2e-umb cargo test --locked --features explore --test explore_e2e -- --test-threads 3
