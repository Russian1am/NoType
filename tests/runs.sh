#!/usr/bin/env bash
# Drive the release binary only on a private X server and synthetic data.
set -Eeuo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
source tests/calibration.bash
if [[ ${1:-} != --isolated ]]; then exec xvfb-run -a "$PWD/tests/runs.sh" --isolated; fi
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export XDG_CONFIG_HOME="$tmp/config" XDG_DATA_HOME="$tmp/data" XDG_CACHE_HOME="$tmp/cache" XDG_STATE_HOME="$tmp/state"
export GTK_A11Y=none GDK_BACKEND=x11
legacy=vektortype
mkdir -p "$tmp/config/$legacy" "$tmp/data/$legacy"
old="$tmp/data/$legacy/$legacy.db"
db="$tmp/data/octotype/octotype.db"
cfg="$tmp/config/octotype/config.toml"
printf 'ru=false\nmode=15\nwords=1\nseconds=0\ntheme=3\n[display]\nhalf=true\nvisible=1\nshape=3\n' > "$tmp/config/$legacy/config.toml"
sqlite3 "$old" < crates/octotype-storage/src/schema.sql
sqlite3 "$old" < crates/octotype-storage/src/resume.sql
sqlite3 "$old" "INSERT INTO profiles VALUES(0);
 INSERT INTO sessions(profile,mode,started,us,net,cpm,accuracy,done,chars)
 VALUES(0,0,100,2000000,60,300,1,1,10);"
./run.sh --export > "$tmp/old.csv"
cmp "$cfg" "$tmp/config/$legacy/config.toml"
[[ $(sqlite3 "$old" 'PRAGMA user_version') == 2 && $(sqlite3 "$db" 'PRAGMA user_version') == 4 ]]
find_window() { timeout 5 xdotool search --onlyvisible --sync --name "$1" | tail -1; }
launch() {
    ./run.sh &
    pid=$!
    w=$(find_window '^OctoType$')
    xdotool windowfocus --sync "$w"
    complete_onboarding
    sleep .25
}
stop_app() {
    xdotool windowfocus "$w" key alt+F4
    timeout 6 tail --pid="$pid" -f /dev/null
    wait "$pid"
}
check_count() {
    sleep .4
    [[ $(sqlite3 "$db" "SELECT count(*) FROM sessions WHERE done=1") == "$1" ]]
    [[ $(sqlite3 "$db" "SELECT count(*) FROM run_details") == "$(($1-1))" ]]
    [[ $(sqlite3 "$db" "SELECT count(*) FROM resume") == 0 ]]
}
launch
xdotool windowsize "$w" 920 720 key F2
sleep .28
[[ $(xdotool getwindowfocus) == "$w" ]]
xdotool key Escape
sleep .28
xdotool getwindowgeometry "$w" | grep -q 920x720
start_exam() {
    xdotool type blocked
    xdotool key space
    sleep .3
    xdotool type 'ignore'
    sleep 2.85
}
start_exam
[[ $(sqlite3 "$db" 'SELECT count(*) FROM keystroke_events') == 0 ]]
xdotool windowfocus "$w" type --delay 25 'xxxxxxxxxxxxxxxxxxx'
check_count 2
xdotool type 'ignore these keys'
check_count 2
xdotool key Return
sleep .3
check_count 2
start_exam
xdotool type --delay 25 'zzzzzzzzzzzzzzzzzzz'
check_count 3
[[ $(sqlite3 "$db" "SELECT count(*) FROM run_details WHERE target GLOB '[A-Z]*.' AND json_extract(parameters,'$.punctuation')=1 AND json_extract(parameters,'$.visible') IS NULL") == 2 ]]
stop_app
sed -i 's/^seconds *= *0/seconds = 1/;s/^seconds=0/seconds = 1/' "$cfg"
grep -Eq '^shape *= *3' "$cfg"
launch
xdotool key F6
sleep .4
xdotool mousemove --window "$w" 910 251 click 1
sleep .4
[[ $(xdotool getwindowfocus) == "$w" ]]
xdotool key Escape
sleep .3
start_exam
xdotool type 'ten'
xdotool key F2
sleep 1.15
check_count 4
xdotool key Escape
sleep .25
xdotool type 'ignore'
sleep 1.2
check_count 4
xdotool key Return
sleep 1.2
check_count 4
start_exam
xdotool type 'test'
sleep 1.2
check_count 5
xdotool key Return
start_exam
xdotool type 'cancel'
xdotool key F5
sleep .3
check_count 5
stop_app
[[ $(sqlite3 "$db" 'SELECT count(*) FROM sessions WHERE us=1000000 AND done=1') == 2 ]]
[[ $(sqlite3 "$old" 'SELECT count(*) FROM sessions') == 1 ]]
echo 'Migration, settings, run history, two word runs and two timed runs passed'
