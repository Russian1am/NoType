# Воспроизведение аудита 0.2.1

Запускайте команды из корня пакета исходников 0.2.1. Нужны зависимости [сборки](../../docs/BUILD.md), GNU coreutils, bash, tar, Python 3, Xvfb, xauth, xdotool, sqlite3, heaptrack с heaptrack_print и ImageMagick 6. Для полного повтора нужен отдельный распакованный исходный архив версии 0.2.0. Для проверки готовых замеров старые исходники не нужны.

## Проверить уже записанные результаты

Каталоги pre и post соответствуют двум версиям. log и check содержат полный вывод штатных прогонов, results.csv и window.tsv — квантили и данные запуска. second.csv и third.csv — повторные серии с нагрузкой на историю. paired.tsv — 40 попеременных стартов. heap1–3 — сводки heaptrack. dialogs.tsv и long.tsv — номер цикла и PSS в КиБ. traces.tar.gz содержит контролируемые снимки, время каждого кадра и масштабирование алгоритмов. В файлах scale единица времени — наносекунда, в frame и alternate указана в имени величины. active_Pss, active_Rss, peak_kib записаны в КиБ. В архиве отсутствуют реальные пользовательские данные.

```bash
set -euo pipefail
audit="$PWD/benchmarks/audit"
work=$(mktemp -d)
cp -r "$audit"/{pre,post} "$work/"
tar xzf "$audit/traces.tar.gz" -C "$work"
python3 "$audit/stats.py" "$work/pre" "$work/post"
for name in start typed
do
    compare -metric AE "$work/pre/$name.png" "$work/post/$name.png" null:
    echo
done
```

## Пересчитать раздел D

Укажите путь к распакованным исходникам прежней версии. Файл before.sha256 проверяет все 60 исходных файлов. Программа summarize.py ожидает только каталоги crates и tools под base и current для счёта строк. Она записывает таблицы в файл D в рабочей директории.

```bash
old="$(realpath ../VektorType-0.2.0-source)"
new="$PWD"
(cd "$old" && sha256sum --quiet -c "$new/docs/audit/before.sha256")
mkdir -p "$work/base" "$work/current"
cp -r "$old"/{crates,tools} "$work/base/"
cp -r "$new"/{crates,tools} "$work/current/"
(cd "$work" && python3 "$audit/summarize.py")
cat "$work/D"
```

## Провести новые измерения

Переменные old, new, work и audit заданы выше. Команды создают новые временные каталоги. Для каждой сборки используется отдельный CARGO_TARGET_DIR. Исходники временного теста собираются с теми же параметрами release. Скрипт probe.sh создаёт сменный бинарник в тестовом target и в конце сверяет восстановленный обычный бинарник. Не прерывайте сборку в каталоге, который используете для обычного запуска. Длительность зависит от кэша Cargo, диска и нагрузки. Для двух чистых target и SQLite оставьте несколько ГиБ.

```bash
run=$(mktemp -d)
export GTK_A11Y=none
unset GSK_RENDERER GDK_DISABLE
for side in pre post
do
    root="$old"
    if [[ $side == post ]]; then root="$new"; fi
    result="$run/$side"
    mkdir "$result"
    (
        cd "$root"
        export CARGO_TARGET_DIR="$run/target-$side"
        cargo fmt --all -- --check
        cargo clippy --workspace --all-targets -- -D warnings
        cargo test --workspace --locked
        ./setup.sh
        cargo build --release --locked
        ./tests/x11.sh
        RUNS=20 xvfb-run -a ./benchmark.sh --stress --criterion >"$result/log" 2>&1
        cp measurements/{results.csv,window.tsv} "$result/"
        cp "$CARGO_TARGET_DIR/release/vektortype" "$result/"
        cp "$CARGO_TARGET_DIR/release/examples/measure" "$result/"
        sha256sum assets/corpus/compiled/* >"$result/dicts"
        bash "$audit/probe.sh" "$result"
        xvfb-run -a bash "$audit/run-probes.sh" "$result"
        xvfb-run -a bash "$audit/snap.sh" "$result"
        xvfb-run -a bash "$audit/dialogs.sh" "$result" > "$result/dialogs.tsv"
    )
done
cmp "$run/pre/dicts" "$run/post/dicts"
xvfb-run -a bash "$audit/paired.sh" "$run/pre" "$run/post"
xvfb-run -a bash "$audit/frames.sh" "$run/pre" "$run/post"
sed 's/{1\.\.15}/{1..60}/' "$audit/dialogs.sh" > "$run/long.sh"
xvfb-run -a bash "$run/long.sh" "$run/post" > "$run/post/long.tsv"
cp -r "$work"/{base,current} "$run/"
(cd "$run" && python3 "$audit/summarize.py")
cat "$run/D"
```

Для сравнения снимков повторите цикл compare с run вместо work. Для прямого воспроизведения проверки Wayland в сеансе с запущенным композитором выполните команду ниже. При аудите использовался Weston с headless backend, Pixman и разрешением 1200×800.

```bash
GDK_BACKEND=wayland GTK_A11Y=none ./run.sh --benchmark
cargo tree --locked --workspace -e normal,build,dev
perf stat -e task-clock true
```

Проверка perf зависит от разрешений ядра. При использовании отдельной библиотеки GTK за пределами системных каталогов сохраните одинаковые LD_LIBRARY_PATH, PKG_CONFIG_PATH и RUSTFLAGS на обеих версиях. В облачной сборке использованы -L и -Wl,-rpath для каталога локальных библиотек. Тестовая нагрузка не эмулирует монитор и физическую клавиатуру. Интервалы в миллисекундах не являются обещанием производительности на другом компьютере.
