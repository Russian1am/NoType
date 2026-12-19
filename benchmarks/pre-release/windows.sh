#!/usr/bin/env bash
# Run under one Xvfb instance, from the project root (for compiled dictionaries).
set -euo pipefail
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export GTK_A11Y=none GSK_RENDERER=cairo GDK_BACKEND=x11 GDK_DISABLE=gl,vulkan
export XDG_DATA_HOME=$tmp/data XDG_CONFIG_HOME=$tmp/config XDG_STATE_HOME=$tmp/state XDG_CACHE_HOME=$tmp/cache
unset OCTOTYPE_IDLE
echo 'pair,build,metric,value'
for i in {1..20}; do
    order=(before after)
    if (( i % 2 == 0 )); then order=(after before); fi
    for b in "${order[@]}"; do
        exe=$1
        if [[ $b == after ]]; then exe=$2; fi
        "$exe" --benchmark | awk -v n="$i" -v build="$b" 'NF==2{print n "," build "," $1 "," $2}'
    done
done
