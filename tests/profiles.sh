#!/usr/bin/env bash
set -Eeuo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
if [[ ${1:-} != --isolated ]]; then exec xvfb-run -a "$PWD/tests/profiles.sh" --isolated; fi
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export XDG_CONFIG_HOME=$tmp/config XDG_DATA_HOME=$tmp/data XDG_CACHE_HOME=$tmp/cache XDG_STATE_HOME=$tmp/state GTK_A11Y=none GDK_BACKEND=x11
./run.sh &
pid=$!
w=$(timeout 7 xdotool search --onlyvisible --sync --name '^NoType$' | tail -1)
xdotool windowfocus --sync "$w"
sleep .35
cfg=$tmp/config/notype/config.toml
editor() {
 xdotool windowfocus "$w" key F4
 d=$(timeout 5 xdotool search --onlyvisible --sync --name '^Colors$' |tail -1)
 xdotool windowfocus "$d"
 sleep .3
}
click() { xdotool mousemove --window "$d" "$1" "$2" click 1; sleep .2; }
save() { click 645 640; sleep .25; }
editor
click 462 100
xdotool key ctrl+a type 'CustomA'
click 270 160
xdotool key ctrl+a type '#253245'
save
grep -q CustomA "$cfg"
editor
click 546 108
xdotool key ctrl+a type 'CustomB'
save
grep -q CustomB "$cfg"
editor
click 142 99
xdotool key ctrl+a type 'Renamed'
save
grep -q Renamed "$cfg"
editor
click 630 110
save
if grep -q Renamed "$cfg"; then exit 1; fi
grep -q CustomA "$cfg"
xdotool windowfocus "$w" key alt+F4
wait "$pid"
echo 'Profile creation, edits, duplication, rename and deletion passed'
