#!/bin/bash
set -euo pipefail
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export GTK_A11Y=none GSK_RENDERER=cairo GDK_DISABLE=gl,vulkan GDK_BACKEND=x11
export XDG_CONFIG_HOME=$tmp/config XDG_CACHE_HOME=$tmp/cache XDG_STATE_HOME=$tmp/state XDG_DATA_HOME=$tmp/data
before=$(realpath "$1")
after=$(realpath "$2")
for d in "$before" "$after"; do
 : > "$d/paired.tsv"
 "$d/vektortype" --benchmark >/dev/null
done
for i in {1..20};do
 for d in "$before" "$after" "$after" "$before"; do
  "$d/vektortype" --benchmark >> "$d/paired.tsv"
 done
done
for d in "$before" "$after";do
 "$d/measure" --stress > "$d/second.csv"
done
for d in "$after" "$before";do
 "$d/measure" --stress > "$d/third.csv"
done
