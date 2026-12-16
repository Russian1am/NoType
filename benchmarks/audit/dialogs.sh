#!/bin/bash
set -euo pipefail
out=$(realpath "$1")
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export GTK_A11Y=none GSK_RENDERER=cairo GDK_DISABLE=gl,vulkan GDK_BACKEND=x11
export XDG_CONFIG_HOME=$tmp/config XDG_CACHE_HOME=$tmp/cache XDG_STATE_HOME=$tmp/state XDG_DATA_HOME=$tmp/data
mkdir -p $tmp/config/vektortype
printf "ru=false\nseconds=2\nkeyboard=true\nsmooth=true\n" >$tmp/config/vektortype/config.toml
"$out/vektortype" &
pid=$!
w=$(timeout 8 xdotool search --onlyvisible --sync --name '^VektorType$' | tail -1)
xdotool windowfocus --sync "$w"
sleep .35
xdotool type 'abc'
xdotool key F9
xdotool type 'def'
xdotool key F9
sleep 2.2
xdotool type 'after'
xdotool key Return
sleep .35
db=$tmp/data/vektortype/vektortype.db
[[ $(sqlite3 "$db" 'SELECT done || ":" || us FROM sessions WHERE id=1') == '1:2000000' ]]
[[ $(sqlite3 "$db" 'SELECT COUNT(*) FROM keystroke_events WHERE session=1 AND released=0 AND unicode IS NOT NULL') == 6 ]]
for i in {1..15};do
 for key in F3 F4;do
  xdotool windowfocus --sync "$w" key "$key"
  dialog=$(timeout 5 xdotool search --onlyvisible --sync --name '^(Статистика|Цвета)$' | tail -1)
  xdotool windowfocus --sync "$dialog"
  sleep .12
  xdotool key Escape
  sleep .07
 done
 awk -v n=$i '/^Pss:/{print n,$2}' "/proc/$pid/smaps_rollup"
done
xdotool windowfocus --sync "$w" key alt+F4
wait "$pid"
[[ $(sqlite3 "$db" 'PRAGMA integrity_check') == ok ]]
