#!/usr/bin/env bash
# Run under xvfb-run from repository root with a release binary as argument.
set -euo pipefail
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export GTK_A11Y=none GSK_RENDERER=cairo GDK_BACKEND=x11 GDK_DISABLE=gl,vulkan
export XDG_DATA_HOME=$tmp/data XDG_CONFIG_HOME=$tmp/config XDG_STATE_HOME=$tmp/state XDG_CACHE_HOME=$tmp/cache
source tests/calibration.bash
mkdir -p "$tmp/config/octotype"
printf 'ru=false\nmode=18\nwords=25\n' >"$tmp/config/octotype/config.toml"
"$1" &
pid=$!
win=$(timeout 8 xdotool search --onlyvisible --sync --name '^OctoType$' | tail -1)
xdotool windowfocus --sync "$win"
complete_onboarding
sample() {
    sleep .6
    python3 - "$pid" "$1" <<'PY'
import os,sys,time
def ticks():
    with open('/proc/'+sys.argv[1]+'/stat') as f:
        return sum(map(int, f.read().split()[13:15]))
a=ticks()
t=time.monotonic()
time.sleep(4)
print(sys.argv[2],round(100*(ticks()-a)/os.sysconf('SC_CLK_TCK')/(time.monotonic()-t),2),sep=',')
PY
}
echo 'scene,cpu_percent'
sample race_ready
xdotool type d
xdotool key F2
sample race_paused
xdotool key Escape
sleep .35
xdotool mousemove --window "$win" 484 112 click 1
sample rhythm_ready
xdotool key alt+F4
wait "$pid"
