#!/usr/bin/env bash
set -Eeuo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
flags=()
for arg; do
    case $arg in
        --native) export RUSTFLAGS="${RUSTFLAGS:-} -C target-cpu=native";;
        *) flags+=("$arg");;
    esac
done
for lang in en ru; do
    src="assets/corpus/source/$lang.txt"
    bin="assets/corpus/compiled/$lang.vtc"
    if [[ ! -s "$bin" || "$src" -nt "$bin" ]]; then
        ./setup.sh "${flags[@]}"
        break
    fi
done
cargo build --locked --release -p vektortype-desktop --bin vektortype "${flags[@]}"
app="${CARGO_TARGET_DIR:-target}/release/vektortype"
test -x "$app"
realpath "$app"
