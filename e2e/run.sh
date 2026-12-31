#!/usr/bin/env bash
# Chạy trong runner: test E2E Rust. Output thường của libtest để track.py --cargo đọc (không
# --nocapture: println chen vào giữa dòng `test ... ok`). Test đỏ thì libtest vẫn in stdout của nó.
set -euo pipefail
cd /e2e
[ -f Cargo.lock ] || cargo generate-lockfile
CARGO_TARGET_DIR=/cache/target/e2e-umb cargo test --locked -- --test-threads 1
