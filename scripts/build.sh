#!/usr/bin/env sh
set -eu
cd "$(dirname "$0")/.."
(cd lean && lake build)
cargo build --workspace --locked
