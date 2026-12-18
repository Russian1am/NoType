#!/usr/bin/env bash
# Identical input across views, with a correction across the first sentence.
set -Eeuo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
source tests/calibration.bash
if [[ ${1:-} != --isolated ]]; then exec xvfb-run -a "$PWD/tests/scroll.sh" --isolated; fi
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export GTK_A11Y=none GDK_BACKEND=x11
for scroll in line code static sentence; do
    home="$tmp/$scroll"
    export XDG_CONFIG_HOME="$home/config" XDG_DATA_HOME="$home/data" XDG_CACHE_HOME="$home/cache" XDG_STATE_HOME="$home/state"
    mkdir -p "$home/config/notype"
    db="$home/data/notype/notype.db"
    printf 'ru=false\nmode=16\nwords=12\npunctuation=true\n[display]\nhalf=true\nscroll="%s"\n' "$scroll" > "$home/config/notype/config.toml"
    ./run.sh &
    pid=$!
    w=$(timeout 7 xdotool search --onlyvisible --sync --name '^NoType$' | tail -1)
    xdotool windowfocus "$w"
    complete_onboarding
    # From the same empty skill model, both modes pick the same seeded text.
    mkdir -p "$home/game/notype"
    sqlite3 "$db" ".backup '$home/game/notype/notype.db'"
    sleep .35
    xdotool key x
    sleep .4
    text=$(sqlite3 "$db" "SELECT json_extract(CAST(state AS TEXT),'$.target') FROM resume")
    boundary=$(python3 -c 'import re,sys; print(re.search(r"[.!?] ",sys.argv[1]).end())' "$text")
    xdotool type --delay 22 "${text:1:boundary-1}"
    sleep .25
    xdotool key BackSpace
    sleep .25
    xdotool type --delay 20 "${text:boundary-1}"
    sleep .55
    [[ $(sqlite3 "$db" "SELECT count(*) FROM sessions WHERE done=1 AND mode=16") == 1 ]]
    [[ $(sqlite3 "$db" "SELECT target FROM run_details") == "$text" ]]
    [[ $(sqlite3 "$db" "SELECT mistakes FROM run_details") == '[0]' ]]
    [[ $(sqlite3 "$db" "SELECT json_extract(parameters,'$.punctuation') FROM run_details") == 1 ]]
    xdotool key alt+F4
    timeout 6 tail --pid="$pid" -f /dev/null
    wait "$pid"
    export XDG_DATA_HOME="$home/game"
    db="$home/game/notype/notype.db"
    sed -i 's/^mode=16$/mode=17/' "$home/config/notype/config.toml"
    ./run.sh &
    pid=$!
    w=$(timeout 7 xdotool search --onlyvisible --sync --name '^NoType$' | tail -1)
    xdotool windowfocus --sync "$w"
    sleep .35
    xdotool type --delay 22 "${text:0:boundary-1}x"
    sleep .2
    xdotool type --delay 22 "${text:boundary-1}"
    sleep .5
    [[ $(sqlite3 "$db" "SELECT count(*) FROM sessions JOIN run_details ON session=id WHERE done=1 AND mode=17 AND json_extract(parameters,'$.rhythm.victory')=1 AND json_extract(parameters,'$.rhythm.errors')=1") == 1 ]]
    xdotool key alt+F4
    wait "$pid"
    echo "$scroll passed"
done
