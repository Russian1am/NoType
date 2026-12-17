#!/usr/bin/env bash
# Keep the real user's database and display out of lock-contention tests.
set -Eeuo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
if [[ ${1:-} != --isolated ]]; then exec xvfb-run -a "$PWD/tests/locking.sh" --isolated; fi
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export XDG_CONFIG_HOME="$tmp/config" XDG_DATA_HOME="$tmp/data" XDG_CACHE_HOME="$tmp/cache" XDG_STATE_HOME="$tmp/state"
export GTK_A11Y=none GDK_BACKEND=x11
mkdir -p "$tmp/config/notype"
echo 'ru=false' > "$tmp/config/notype/config.toml"
db="$tmp/data/notype/notype.db"
find_window() { timeout 8 xdotool search --onlyvisible --sync --name "$1" | tail -1; }
./run.sh &
pid=$!
w=$(find_window '^NoType$')
sleep .3
if timeout 3 ./run.sh 2>"$tmp/error"; then exit 1; fi
grep -q 'already running' "$tmp/error"
./run.sh --export > "$tmp/export.csv"
./run.sh --backup "$tmp/backup.db"
[[ $(sqlite3 "$tmp/backup.db" 'PRAGMA integrity_check') == ok ]]
# Hold a write transaction past the 3s busy timeout.
coproc BLOCKER { sqlite3 "$db"; }
echo "BEGIN IMMEDIATE; SELECT 'ready';" >&"${BLOCKER[1]}"
read -r -t 5 ready <&"${BLOCKER[0]}"
[[ $ready == ready ]]
xdotool windowfocus --sync "$w" type --delay 35 'testing'
sleep 3.8
xdotool key alt+F4
dialog=$(find_window '^Database busy$')
xdotool windowfocus --sync "$dialog" key Return
sleep .2
kill -0 "$pid"
echo 'ROLLBACK;' >&"${BLOCKER[1]}"
blocker_pid=$BLOCKER_PID
echo '.quit' >&"${BLOCKER[1]}"
wait "$blocker_pid"
checkpoint() {
    sqlite3 "$db" "SELECT json_extract(CAST(state AS TEXT), '$.metrics.pos') FROM resume"
}
for _ in {1..50}; do
    if [[ $(checkpoint) == 7 ]]; then break; fi
    sleep .1
done
[[ $(checkpoint) == 7 ]]
xdotool windowfocus --sync "$w" type 'ok'
sleep .45
xdotool key alt+F4
timeout 6 tail --pid="$pid" -f /dev/null
wait "$pid"
[[ $(checkpoint) == 9 ]]
[[ $(sqlite3 "$db" 'SELECT count(*) FROM sessions') == 1 ]]
[[ $(sqlite3 "$db" 'SELECT count(*) FROM keystroke_events WHERE unicode IS NOT NULL AND released=0') == 9 ]]
echo 'Single instance, concurrent reads, blocked autosave and automatic recovery passed'

# Initial reservation uses the startup connection. F5 queues the next one
# behind the previous session's final save.
printf 'ru=false\nmode=11\n' > "$tmp/config/notype/config.toml"
./run.sh &
pid=$!
w=$(find_window '^NoType$')
sleep .3
counter() {
    sqlite3 "$db" "SELECT value FROM settings WHERE profile=0 AND key='test'"
}
[[ $(counter) == 1 ]]
xdotool windowfocus --sync "$w" type 'start'
xdotool key F5
for _ in {1..50}; do
    if [[ $(counter) == 2 ]]; then break; fi
    sleep .1
done
[[ $(counter) == 2 ]]
xdotool key alt+F4
timeout 6 tail --pid="$pid" -f /dev/null
wait "$pid"
echo 'Startup and queued test passage reservations passed'
