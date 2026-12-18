#!/usr/bin/env bash
# Run only in a private Xvfb instance.
set -Eeuo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
if [[ ${1:-} != --isolated ]]; then exec xvfb-run -a "$PWD/tests/x11.sh" --isolated; fi
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export XDG_CONFIG_HOME="$tmp/config" XDG_DATA_HOME="$tmp/data" XDG_CACHE_HOME="$tmp/cache" XDG_STATE_HOME="$tmp/state"
export GTK_A11Y=none GDK_BACKEND=x11
mkdir -p "$tmp/config/notype"
echo 'ru=false' > "$tmp/config/notype/config.toml"
db="$tmp/data/notype/notype.db"
launch() {
    ./run.sh &
    pid=$!
    window=$(timeout 8 xdotool search --onlyvisible --sync --name '^NoType$' | tail -1)
    xdotool windowfocus --sync "$window"
    sleep .2
}
stop_app() {
    xdotool key alt+F4
    timeout 5 tail --pid="$pid" -f /dev/null
    wait "$pid"
}
launch
xdotool type --delay 20 'the first day'
xdotool key BackSpace a
sleep .2
stop_app
[[ $(sqlite3 "$db" 'SELECT count(*) FROM keystroke_events WHERE physical IN (SELECT physical FROM keystroke_events WHERE unicode IS NOT NULL)') == 30 ]]
[[ $(sqlite3 "$db" 'SELECT count(*) FROM skill_states WHERE profile=0') -gt 0 ]]
checkpoint() {
    sqlite3 "$db" "SELECT json_extract(CAST(state AS TEXT), '$.$1') FROM resume"
}
[[ $(checkpoint metrics.pos) == 13 ]]
target=$(checkpoint target)
launch
for key in F2 F3 F4 F6; do
    xdotool key "$key"
    sleep .25
    [[ $(xdotool getwindowfocus) == "$window" ]]
    xdotool type 'ignored'
    xdotool key Escape
    sleep .25
done
xdotool key F9 F11 F9 F11
xdotool type 'sun'
sleep .4
[[ $(checkpoint metrics.pos) == 16 ]]
# Applying display-only preferences preserves the exercise.
xdotool mousemove --window "$window" 186 110 click 1
sleep .3
xdotool mousemove --window "$window" 80 489 click 1
xdotool mousemove --window "$window" 180 728 click 1
sleep .4
grep -q '^half = true' "$tmp/config/notype/config.toml"
stop_app
[[ $(checkpoint metrics.pos) == 16 && $(checkpoint target) == "$target" ]]
[[ $(sqlite3 "$db" 'SELECT count(*) FROM sessions') == 1 ]]
launch
xdotool type 'ab'
sleep .45
[[ $(checkpoint metrics.pos) == 18 ]]
# Simulate a crash after a committed autosave in this private instance.
kill -KILL "$pid"
wait "$pid" 2>/dev/null || true
launch
xdotool key BackSpace
sleep .4
[[ $(checkpoint metrics.pos) == 17 ]]
xdotool key Return
xdotool type 'end'
sleep .25
stop_app
[[ $(checkpoint metrics.pos) == 3 ]]
[[ $(checkpoint target | wc -w) == 60 ]]
[[ $(sqlite3 "$db" 'SELECT count(*) FROM sessions') == 2 ]]
./run.sh --backup "$tmp/backup.db"
[[ $(sqlite3 "$tmp/backup.db" 'PRAGMA integrity_check') == ok ]]
./run.sh --export > "$tmp/export.csv"
[[ $(wc -l < "$tmp/export.csv") == 3 ]]
echo 'X11 input, restart, panel isolation, backup and CSV passed'
