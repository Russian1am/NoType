set -eu
out=$(realpath "$1")
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export GTK_A11Y=none GSK_RENDERER=cairo GDK_DISABLE=gl,vulkan GDK_BACKEND=x11
export XDG_CONFIG_HOME=$tmp/config XDG_CACHE_HOME=$tmp/cache XDG_STATE_HOME=$tmp/state XDG_DATA_HOME=$tmp/data
mkdir -p $tmp/config/vektortype
printf "ru=false\nwords=300\nmetrics=false\nkeyboard=true\n" >$tmp/config/vektortype/config.toml
"$out/vektortype" &
pid=$!
w=$(timeout 8 xdotool search --onlyvisible --sync --name '^VektorType$' | tail -1)
xdotool windowfocus --sync "$w"
sleep .35
import -window "$w" "$out/start.png"
xdotool type --delay 4 "$(printf 'the hello cat x%.0s' {1..20})"
sleep .45
import -window "$w" "$out/typed.png"
xdotool key alt+F4
wait "$pid"
sqlite3 "$tmp/data/vektortype/vektortype.db" "select json_extract(cast(state as text),'$.metrics.pos') from resume;"
