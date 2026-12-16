#!/usr/bin/env bash
set -Eeuo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
mode=${1:-run}
if (($#)); then shift; fi
case "$mode" in
    cpu) tools=(perf);;
    memory) tools=(heaptrack);;
    flame) tools=(perf cargo-flamegraph);;
    run) tools=();;
    *) echo 'Usage: ./profile.sh run|cpu|memory|flame [app arguments]' >&2; exit 2;;
esac
for tool in "${tools[@]}"; do
    command -v "$tool" || { echo "Missing $tool. Install linux-perf, heaptrack or cargo install flamegraph --locked." >&2; exit 1; }
done
cargo build --locked --profile profiling -p vektortype-desktop
app="${CARGO_TARGET_DIR:-target}/profiling/vektortype"
case $mode in
    cpu) exec perf record --call-graph dwarf -- "$app" "$@";;
    memory) exec heaptrack "$app" "$@";;
    flame) exec cargo flamegraph --profile profiling --bin vektortype -- "$@";;
    run) exec "$app" "$@";;
esac
