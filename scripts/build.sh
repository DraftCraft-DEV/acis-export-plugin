#!/usr/bin/env bash
# Copyright (c) 2026 DraftCraft Engineering Ventures {D.E.V.} and contributors.
# SPDX-License-Identifier: MIT OR Apache-2.0
# Builds the plugin's component and its installable package, target/acis-exporter.zip, with the
# NOTICE and licences the linked Apache-2.0 crates ask a distribution to carry.
# Needs Rust with the wasm32-unknown-unknown target, wasm-tools and zip.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/acis_exporter.wasm -o acis-exporter/acis-exporter.wasm
rm -f target/acis-exporter.zip
(cd acis-exporter && zip -q ../target/acis-exporter.zip plugin.json acis-exporter.wasm) && zip -q target/acis-exporter.zip NOTICE LICENSE-APACHE LICENSE-MIT
echo "target/acis-exporter.zip"
