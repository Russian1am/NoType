#!/usr/bin/env bash
set -Eeuo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
source tests/calibration.bash
if [[ ${1:-} != --isolated ]]; then exec xvfb-run -a "$PWD/tests/profiles.sh" --isolated; fi
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export XDG_CONFIG_HOME=$tmp/config XDG_DATA_HOME=$tmp/data XDG_CACHE_HOME=$tmp/cache XDG_STATE_HOME=$tmp/state GTK_A11Y=none GDK_BACKEND=x11
mkdir -p "$tmp/config/octotype"
echo ru=false > "$tmp/config/octotype/config.toml"
./run.sh &
pid=$!
w=$(timeout 7 xdotool search --onlyvisible --sync --name '^OctoType$' | tail -1)
xdotool windowfocus --sync "$w"
complete_onboarding
sleep .35
cfg=$tmp/config/octotype/config.toml
editor() {
 xdotool windowfocus "$w" key F4
 d=$w
 sleep .3
}
click() { xdotool mousemove --window "$d" "$1" "$2" click 1; sleep .2; }
save() { click 200 483; sleep .25; }
editor
click 85 435
xdotool key ctrl+a type 'CustomA'
click 275 565
xdotool key ctrl+a type '#253245'
save
grep -q CustomA "$cfg"
editor
click 152 433
xdotool key ctrl+a type 'CustomB'
save
grep -q CustomB "$cfg"
editor
click 140 380
xdotool key ctrl+a type 'Renamed'
save
grep -q Renamed "$cfg"
editor
click 260 430
save
if grep -q Renamed "$cfg"; then exit 1; fi
grep -q CustomA "$cfg"
xdotool windowfocus "$w" key alt+F4
wait "$pid"
echo 'Profile creation, edits, duplication, rename and deletion passed'
