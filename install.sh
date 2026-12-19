#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"
app=io.github.Russian1am.OctoType
data=${XDG_DATA_HOME:-$HOME/.local/share}
dest="$data/octotype/app"
./build.sh
install -Dm755 "${CARGO_TARGET_DIR:-target}/release/octotype" "$dest/octotype"
install -Dm644 assets/corpus/LICENSE.md -t "$dest/corpus"
for lang in en ru; do
    install -m644 "assets/corpus/compiled/$lang.vtc" "$dest/corpus/$lang.tmp.$$"
    mv -f "$dest/corpus/$lang.tmp.$$" "$dest/corpus/$lang.vtc"
done
install -Dm644 "assets/icons/$app.svg" "$data/icons/hicolor/scalable/apps/$app.svg"
install -Dm644 "assets/$app.desktop" "$data/applications/$app.desktop"
python3 - "$data/applications/$app.desktop" "$dest/octotype" <<'PY'
from pathlib import Path
import sys
desktop = Path(sys.argv[1])
exe = sys.argv[2].replace('%','%%')
for ch in ('\\','"', '`', '$'):
    exe = exe.replace(ch,'\\'+ch)
desktop.write_text(desktop.read_text().replace('Exec=octotype','Exec="'+exe.replace('\\','\\\\')+'"'))
PY
