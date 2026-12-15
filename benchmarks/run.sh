#!/bin/bash
set -eu
cd "$(dirname "$0")/../native"
cargo run --release --no-default-features --target-dir ../target --locked --example timings
