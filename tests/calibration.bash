# Use the actual mandatory screen with a private XDG profile and US layout.
complete_onboarding() {
    local path="$XDG_DATA_HOME/octotype/octotype.db" prompt
    for _ in {1..60}; do
        [[ $(sqlite3 "$path" "SELECT count(*) FROM settings WHERE key='rhythm.v1'") == 0 ]] || return 0
        prompt=$(sqlite3 "$path" "SELECT json_extract(value,'$.progress.target') FROM settings WHERE key='calibration.draft'")
        [[ -z $prompt ]] || break
        sleep .05
    done
    [[ $(wc -w <<<"$prompt") == 20 ]]
    sleep .2
    xdotool type --delay 25 "$prompt"
    for _ in {1..60}; do
        if [[ $(sqlite3 "$path" "SELECT count(*) FROM settings WHERE key='rhythm.v1'") == 1 ]]; then
            sleep .35
            return 0
        fi
        sleep .05
    done
    echo "Calibration did not complete" >&2
    return 1
}
