#!/usr/bin/env bash
# From a clean checkout containing both commits. Does not switch the working tree.
set -euo pipefail
scripts=$(cd "$(dirname "$0")" && pwd)
cd "$scripts/../.."
export W
W=$(mktemp -d)
echo "Results in $W"
cp "$scripts"/{instrument.py,scale.rs,paired} "$W/"
for phase in pre post; do
    ref=840a25b00f12b934bbe34d6066c64361575e541e
    csv=before
    if [[ $phase == post ]]; then
        ref=HEAD
        csv=after
    fi
    out=$W/$phase
    mkdir -p "$out/checkout"
    git archive "$ref" | tar -xf - -C "$out/checkout"
    (
        cd "$out/checkout"
        unset CARGO_TARGET_DIR
        GTK_A11Y=none RUNS=12 xvfb-run -a ./benchmark.sh --stress
        cp measurements/results.csv "$W/$csv.csv"
        cp measurements/window.tsv "$out/"
        cp target/release/notype "$out/app"
        cp target/release/examples/measure "$out/"
        bash "$scripts/runprobe" "$phase"
    )
done
cd "$W/post/checkout"
xvfb-run -a bash "$scripts/alternate"
xvfb-run -a bash "$scripts/pace"
xvfb-run -a bash "$scripts/checklayout"
python3 "$scripts/metrics.py" > "$W/metrics.csv"
