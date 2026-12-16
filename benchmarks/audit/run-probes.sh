#!/bin/bash
set -euo pipefail
out=$(realpath "$1")
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export GTK_A11Y=none GSK_RENDERER=cairo GDK_DISABLE=gl,vulkan GDK_BACKEND=x11 HZ_TICKS=$(getconf CLK_TCK)
export XDG_CONFIG_HOME=$tmp/config XDG_CACHE_HOME=$tmp/cache XDG_STATE_HOME=$tmp/state XDG_DATA_HOME=$tmp/data
"$out/vektortype" --benchmark > /dev/null
for i in 1 2 3; do
 heaptrack -o "$tmp/heap$i" "$out/vektortype" --benchmark >"$tmp/ht" 2>&1
 heaptrack_print "$tmp/heap$i".* 2>/dev/null | tail -12 > "$out/heap$i"
done
for i in 1 2 3; do
 "$out/scale" >"$out/scale$i.txt"
 for w in 300 25 10; do
   WORDS=$w timeout 45 "$out/probe" --benchmark > "$out/frame-$w-$i.txt"
 done
done
