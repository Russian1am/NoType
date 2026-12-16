#!/bin/bash
set -euo pipefail
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export GTK_A11Y=none GSK_RENDERER=cairo GDK_DISABLE=gl,vulkan GDK_BACKEND=x11 HZ_TICKS=$(getconf CLK_TCK)
export XDG_CONFIG_HOME=$tmp/config XDG_CACHE_HOME=$tmp/cache XDG_STATE_HOME=$tmp/state XDG_DATA_HOME=$tmp/data
before=$(realpath "$1")
after=$(realpath "$2")
for w in 300 25 10; do
 for i in 1 2 3 4; do
    if ((i%2));then order=("$before" "$after");else order=("$after" "$before");fi
    for d in "${order[@]}"; do
        WORDS=$w timeout 45 "$d/probe" --benchmark >"$d/alternate-$w-$i.txt"
    done
 done
done
