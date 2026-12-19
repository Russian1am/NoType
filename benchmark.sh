#!/usr/bin/env bash
set -Eeuo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
export LC_NUMERIC=C
args=()
criterion=0
for opt; do
    case "$opt" in
        --stress) args+=(--stress);;
        --criterion) criterion=1;;
        *) echo 'Usage: ./benchmark.sh [--stress] [--criterion]' >&2; exit 2;;
    esac
done
./setup.sh
./build.sh
cargo build --release --locked --example measure
target_dir="${CARGO_TARGET_DIR:-target}"
app="$target_dir/release/octotype"
mkdir -p measurements
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export OCTOTYPE_TEMP="$tmp"
export XDG_CONFIG_HOME="$tmp/config" XDG_DATA_HOME="$tmp/data" XDG_CACHE_HOME="$tmp/cache" XDG_STATE_HOME="$tmp/state"
out=measurements/results.csv
raw=measurements/window.tsv
{
    echo 'metric,p50,p95,p99'
    "$target_dir/release/examples/measure" "${args[@]}"
    stat -c %s "$app" | awk '{print "binary_size_mib," $1/1048576 ",,"}'
} | tee "$out"
: > "$raw"
for ((i=0; i<=${RUNS:-20}; i++)); do
    if ((i)); then ./run.sh --benchmark > "$tmp/window"; else OCTOTYPE_IDLE=$(getconf CLK_TCK) ./run.sh --benchmark > "$tmp/window"; grep "^idle_cpu_percent " "$tmp/window" >> "$raw"; fi
    if ((i)); then cat "$tmp/window" >> "$raw"; fi
done
while read -r key; do
    awk -v k="$key" '$1==k{print $2}' "$raw" | sort -n | awk -v k="$key" '
    {a[NR]=$1} END{print k "," a[int(NR*.50)+1] "," a[int(NR*.95)+1] "," a[int(NR*.99)+1]}'
done < <(awk '{print $1}' "$raw" | sort -u) | tee -a "$out"
if ((criterion)); then cargo bench --locked -p octotype-core --bench selection -- --quick; fi
