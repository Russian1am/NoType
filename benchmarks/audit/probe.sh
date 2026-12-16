#!/bin/bash
set -euo pipefail
here=$(realpath "$(dirname "$0")")
out=$(realpath "$1")
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
cp -r crates tools assets Cargo.* rust-toolchain.toml "$tmp/"
(
 cd "$tmp"
 python3 "$here/instrument.py"
 cp "$here/scale.rs" crates/vektortype-storage/examples/scale.rs
 cargo rustc --release --locked -p vektortype-desktop --bin vektortype -- -C metadata=vt_probe
 cp "$CARGO_TARGET_DIR/release/vektortype" "$out/probe"
 cargo build --release --locked --example scale
 cp "$CARGO_TARGET_DIR/release/examples/scale" "$out/scale"
)
cargo build --release --locked -p vektortype-desktop
cmp "$out/vektortype" "$CARGO_TARGET_DIR/release/vektortype"
