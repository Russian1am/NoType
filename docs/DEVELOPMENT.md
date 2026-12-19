# Разработка

Проверки из корня проекта

```bash
cargo fmt --all -- --check
cargo check --locked
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
cargo build --release --locked
GTK_A11Y=none GSK_RENDERER=cairo xvfb-run -a cargo test -p octotype-desktop -- --ignored --test-threads=1
./tests/x11.sh
./tests/practice.sh
./tests/locking.sh
./tests/runs.sh
./tests/profiles.sh
./tests/features.sh
./tests/scroll.sh
./tests/rhythm.sh
./tests/race.sh
./tests/keyboard.sh
```

Сценариям X11 нужны xvfb, xauth, xdotool, sqlite3 и Python 3. Для проверки фокуса нужен xmessage, для измерения видимости клавиатуры нужен import из ImageMagick. Скрипты проходят настоящий экран калибровки в тестовом профиле. Каждый создаёт отдельный X-сервер и временные XDG-каталоги. Не запускайте внутреннюю ветку --isolated в пользовательском сеансе. Для разработки интерфейса удобно запустить cargo build и target/debug/octotype с временными XDG_DATA_HOME и XDG_CONFIG_HOME. Для сравнения скорости всегда возвращайтесь к release.

При добавлении режима сохраняйте числовые значения существующих Mode, изменяйте список названий для обоих языков и проверяйте правила изоляции модели. При изменении схемы добавляйте последовательную миграцию, тест на базе предыдущей версии и проверку сохранности агрегатов.

[Повторить предрелизный аудит и сравнить с 0.7.0](../benchmarks/pre-release/README.md)
