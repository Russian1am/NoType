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
click "$w" 398 112
click "$w" 873 112
grep '^mode = 13' "$cfg"
grep '^half = true' "$cfg"
click "$w" 826 112
grep -A3 '^\[full\]' "$cfg" | grep -q '^punctuation = false'
# The lower Punctuation toggle mirrors !? in the main menu.
click "$w" 630 223
grep -A3 '^\[full\]' "$cfg" | grep -q '^punctuation = true'
xdotool windowfocus "$w" key F2
d=$(findwin Settings)
xdotool windowfocus "$d"
sleep .28
click "$d" 182 511
grep '^half = false' "$cfg"
xdotool key Escape
sleep .2
xdotool windowfocus "$w" type 'wrong'
sleep .45
check_pos(){
    [[ $(sqlite3 "$db" "SELECT json_extract(CAST(state AS TEXT),'$.metrics.pos') FROM resume") == 5 ]]
}
check_pos
xdotool key F2
d=$(findwin Settings)
xdotool windowfocus "$d"
sleep .28
confirm_intent(){
    click "$d" 637 608
    r=$(findwin "Reset statistics")
    xdotool windowfocus "$r"
    sleep .25
    click "$r" 200 146
}
confirm_intent
xdotool type --delay 35 'Я подтверждаю сброс статистики '
click "$r" 200 236
check_pos
xdotool key Escape
sleep .3
check_pos
xdotool windowfocus "$d"
confirm_intent
xdotool type --delay 35 'Я подтверждаю сброс статистики'
click "$r" 200 236
sleep .4
[[ $(sqlite3 "$db" "SELECT count(*) FROM sessions") == 0 ]]
[[ $(sqlite3 "$db" "SELECT count(*) FROM skill_states") == 0 ]]
grep -q '^mode = 13' "$cfg"
xdotool windowfocus "$w" type 'start'
sleep .45
check_pos
xdotool key alt+F4
wait "$pid"
echo 'Full text, Blind Mode, reset safeguards and new practice passed'
