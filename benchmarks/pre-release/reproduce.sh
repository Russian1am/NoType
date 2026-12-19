#!/usr/bin/env bash
# Build the baseline and HEAD from clean snapshots, leaving the working tree alone.
set -euo pipefail
cd "$(dirname "$0")/../.."
work=$(mktemp -d)
echo "Results and isolated builds in $work"
export GTK_A11Y=none RUNS=20
for build in before after; do
    ref=a81afe65d05a6b163bc880ec00be0f15b09c4b7c
    if [[ $build == after ]]; then ref=HEAD; fi
    root="$work/$build"
    mkdir "$root"
    git archive "$ref" | tar -xf - -C "$root"
    cp crates/octotype-storage/examples/{workloads,report}.rs "$root/crates/octotype-storage/examples/"
    (
        cd "$root"
        export CARGO_TARGET_DIR="$root/target"
        xvfb-run -a ./benchmark.sh --stress
        cp measurements/results.csv "$work/$build.csv"
        cp measurements/window.tsv "$work/$build.tsv"
        cargo build --release --locked --example workloads --example report
    )
done
for n in 1 2 3; do
    for build in before after; do
        (cd "$work/$build" && target/release/examples/workloads) > "$work/$build-extra-$n.csv" 2>"$work/$build-size.txt"
    done
done
for build in before after; do
    "$work/$build/target/release/examples/report" > "$work/report-$build.csv"
    (cd "$work/after" && xvfb-run -a bash benchmarks/pre-release/idle.sh "$work/$build/target/release/octotype") >"$work/cpu-$build.csv"
done
root=$work/after
(cd "$root" && xvfb-run -a bash benchmarks/pre-release/windows.sh "$work/before/target/release/octotype" "$work/after/target/release/octotype") > "$work/paired.csv"
