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
    mkdir -p "$home/config/octotype"
    db="$home/data/octotype/octotype.db"
    printf 'ru=false\nmode=16\nwords=12\npunctuation=true\n[display]\nhalf=true\nscroll="%s"\n' "$scroll" > "$home/config/octotype/config.toml"
    ./run.sh &
    pid=$!
    w=$(timeout 7 xdotool search --onlyvisible --sync --name '^OctoType$' | tail -1)
    xdotool windowfocus "$w"
    complete_onboarding
    # From the same empty skill model, all modes pick the same seeded text.
    for game in 17 18; do
        mkdir -p "$home/$game/octotype"
        sqlite3 "$db" ".backup '$home/$game/octotype/octotype.db'"
    done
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
    for game in 17 18; do
        export XDG_DATA_HOME="$home/$game"
        db="$XDG_DATA_HOME/octotype/octotype.db"
        sed -i "s/^mode=.*/mode=$game/" "$home/config/octotype/config.toml"
        ./run.sh &
        pid=$!
        w=$(timeout 7 xdotool search --onlyvisible --sync --name '^OctoType$' | tail -1)
        xdotool windowfocus --sync "$w"
        sleep .35
        xdotool type --delay 22 "${text:0:boundary-1}x"
        sleep .2
        xdotool type --delay 22 "${text:boundary-1}"
        sleep .5
        if [[ $game == 17 ]]; then
            result="json_extract(parameters,'$.rhythm.victory')=1 AND json_extract(parameters,'$.rhythm.errors')=1"
        else
            result="json_extract(parameters,'$.race.winner')='Player' AND json_extract(parameters,'$.race.errors')=1"
        fi
        [[ $(sqlite3 "$db" "SELECT count(*) FROM sessions JOIN run_details ON session=id WHERE done=1 AND mode=$game AND $result") == 1 ]]
        xdotool key alt+F4
        wait "$pid"
    done
    echo "$scroll passed"
done
