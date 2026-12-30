#!/usr/bin/env sh
set -eu
cd "$(dirname "$0")/.."
"${PYTHON:-python3}" scripts/verify.py
cargo test --workspace --locked
