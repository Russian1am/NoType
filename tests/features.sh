#!/usr/bin/env bash
# Synthetic data in a private X server. Never reset a user's database.
set -Eeuo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
if [[ ${1:-} != --isolated ]]; then exec xvfb-run -a "$PWD/tests/features.sh" --isolated; fi
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export XDG_CONFIG_HOME=$tmp/config XDG_DATA_HOME=$tmp/data XDG_CACHE_HOME=$tmp/cache XDG_STATE_HOME=$tmp/state GTK_A11Y=none GDK_BACKEND=x11
mkdir -p $tmp/config/notype
cfg="$tmp/config/notype/config.toml"
db="$tmp/data/notype/notype.db"
echo 'ru=false' >"$cfg"
findwin(){ timeout 6 xdotool search --onlyvisible --sync --name "^${1}$" |tail -1; }
click(){ xdotool mousemove --window "$1" "$2" "$3" click 1; sleep .38; }
./run.sh &
pid=$!
w=$(findwin NoType)
xdotool windowfocus --sync "$w"
sleep .35
xdotool key F2
sleep .4
click "$w" 80 436
click "$w" 80 476
click "$w" 80 513
click "$w" 180 728
grep '^mode = 14' "$cfg"
grep '^half = true' "$cfg"
grep '^capitals = true' "$cfg"
grep '^punctuation = true' "$cfg"
xdotool windowfocus "$w" type 'wrong'
sleep .45
check_pos(){
    [[ $(sqlite3 "$db" "SELECT json_extract(CAST(state AS TEXT),'$.metrics.pos') FROM resume") == 5 ]]
}
check_pos
bottom(){
    xdotool mousemove --window "$w" 150 510 click --repeat 18 --delay 30 5
    sleep .4
}
confirm_intent(){
    xdotool key F2
    sleep .4
    bottom
    click "$w" 140 712
    bottom
    click "$w" 180 663
    bottom
}
confirm_intent
xdotool type --delay 35 'Я подтверждаю сброс статистики '
click "$w" 160 665
check_pos
xdotool key Escape
sleep .35
check_pos
confirm_intent
xdotool type --delay 35 'Я подтверждаю сброс статистики'
click "$w" 160 665
sleep .4
[[ $(sqlite3 "$db" "SELECT count(*) FROM sessions") == 0 ]]
[[ $(sqlite3 "$db" "SELECT count(*) FROM skill_states") == 0 ]]
grep -q '^mode = 14' "$cfg"
xdotool windowfocus "$w" type 'start'
sleep .45
check_pos
xdotool key alt+F4
wait "$pid"
echo 'Generation, Blind Mode, reset safeguards and new practice passed'
