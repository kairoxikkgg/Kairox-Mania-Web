#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
rustc --edition 2024 --crate-type cdylib --target wasm32-unknown-unknown -C opt-level=3 -C panic=abort -C strip=symbols sim.rs -o simulation.wasm
