# OctoType 0.3.0

## Изменения

- Панель и логотип выровнены по центру. При уменьшении ширины окна сокращаются отступы. На совсем узких экранах панель можно прокручивать по горизонтали.
- Обновлены имена пакетов, исполняемого файла, окон, ресурсов, путей XDG и документация. Добавлены фиолетовый SVG-осьминог, desktop-файл и пользовательская установка через `./install.sh`. Перенос базы и настроек сохраняет прежние файлы.
- В F4 доступны девять палитр и 24 настраиваемых цвета. Собственные профили можно создавать, редактировать, переименовывать, дублировать и удалять. Цвета видны в процессе редактирования. Esc отменяет изменения.
- Параметры курсора и Half-blind вынесены на основную панель. Сохраняются форма, цвет, толщина, непрозрачность, мигание, плавность, скорость движения, число открытых символов и размер пикселя маски.
- Главное окно сохраняет размер и введённый текст. Правила уже начатого упражнения действуют до конца. Следующее задание готовится автоматически. Панель результатов закрывается по Enter или щелчку. Отсчёт начинается с ввода.
- В F6 доступны дата и время, режим, язык, параметры, WPM, CPM, точность, длительность, число верных символов и ошибок. Подробности содержат задание с подчёркиванием ошибок и график при наличии замеров.

[Основное окно](practice.png) · [Палитра](colors.png) · [Half-blind](https://github.com/Russian1am/OctoType/blob/19111619f16c308ff211422f368f869752b7e87d/docs/half-blind.png) · [Руководство](USER_GUIDE.md)

## Устройство

Остаются Rust, GTK4, Pango, Cairo и SQLite. Новых зависимостей Cargo нет. Состояние набора и выбор текста отделены от виджетов. Одно окно и один набор обработчиков клавиатуры обслуживают последовательные забеги. Активные правила отделены от параметров следующего задания. Отложенные изменения переживают возобновление начатой тренировки.

Палитра задаёт общие цвета для CSS и отрисовки. Half-blind использует ту же разметку Pango, что обычный режим. Граница видимости определяется по символам Rust char. За ней вместо глифов рисуется пиксельная маска. Разметка перестраивается при изменении шрифта, текста или ширины области.

Фоновый поток записывает итоги и подробности забега в одной транзакции. Подготовка следующего задания, ожидание подтверждения записи, сохранение TOML и загрузка страниц истории выполняются вне обработчика ввода. См. [архитектуру](ARCHITECTURE.md) и [схему версии 3](DATABASE.md).

## Проверки

В облачной Debian прошли следующие проверки на тестовых данных.

| Проверка | Результат |
|---|---|
| cargo fmt --all -- --check, cargo check --locked | Прошли |
| cargo clippy --workspace --all-targets -- -D warnings | Прошла без предупреждений |
| cargo test --workspace --locked | 22 теста прошли. Тест с дисплеем запущен отдельно |
| cargo build --release --locked | Сборка прошла |
| GTK под Xvfb, отдельный тест отрисовки | 9 палитр × 4 курсора × N 1, 5, 100. Проверены смещения Unicode и стабильность строк |
| tests/x11.sh | Ввод, диалоги, отложенная смена длины, перезапуск, восстановление после остановки процесса, резервная копия и CSV |
| tests/profiles.sh | Создание, правка, копирование, переименование и удаление |
| tests/runs.sh | Перенос базы v2, сохранение размеров и идентификатора окна, два забега по словам, два по таймеру, блокировка ввода, открытие истории и деталей после перезапуска |
| Установка | Временный XDG-каталог с пробелом в пути, desktop-file-validate, запуск установленной программы и проверка WM_CLASS |
| Wayland | GTK запустился и выполнил --benchmark в Weston без физического дисплея |

Команды для повторения описаны в [руководстве разработчика](DEVELOPMENT.md).

## Производительность

Команда `GTK_A11Y=none RUNS=10 xvfb-run -a ./benchmark.sh` выполнялась в облачной среде для [0.2.1](../benchmarks/0.3.0/before.csv) и [0.3.0](../benchmarks/0.3.0/after.csv). В таблице приведены медианы, для обработчика приведена медиана десяти значений P50.

| Показатель | 0.2.1 | 0.3.0 |
|---|---:|---:|
| Готовность к вводу, мс | 64,35 | 77,02 |
| Первый snapshot GTK, мс | 69,32 | 83,09 |
| Обработчик события, мкс | 0,171 | 0,168 |
| Обновление состояния ввода, мкс | 0,370 | 0,308 |
| Пакет SQLite, мс | 0,414 | 0,319 |
| PSS, МиБ | 28,91 | 30,55 |
| Исполняемый файл, МиБ | 1,26 | 1,50 |

Готовность к вводу замедлилась примерно на 13 мс. Выросли размер программы и расход памяти. P95 времени пакетной записи SQLite вырос с 0,92 до 5,71 мс. Нагрузка виртуальной машины меняется, одной серии недостаточно для установления причин. Тест обработчика измеряет синтетические события. Задержка до физического дисплея, скорость прорисовки маски при длительной печати и интервал между забегами на реальном компьютере не измерялись.

## Ограничения

- Графический сеанс Ubuntu GNOME на физическом мониторе не проверялся. Выполнены проверки под Xvfb и Weston.
- Для режима «Свой текст» запись текста в историю и восстановление включаются явно в F2. До включения сохраняются только показатели и позиции ошибок. Записи прошлых версий не содержат исходного текста. Их метрики доступны.
- Half-blind считает кодовые точки Unicode. Для составных графем и IME остаются ограничения механизма ввода. Отдельной анимации раскрытия маски нет.
- Параметры Half-blind записываются на момент окончания забега. В графике до одной точки на секунду с вводом и максимум 3600 точек. Ошибками в итогах считаются неисправленные позиции.
- После исчерпания банка из 216 заданий приложение переключается на слова. Для восстановления предусмотрено одно незавершённое упражнение на базу. При отказе записи в SQLite понадобится устранить причину и перезапустить приложение.
- Старое имя используется при чтении прежних путей и в проверке переноса. Исходные материалы аудита 0.2.1 хранят исторические имена для воспроизводимости.

## Изменённые и созданные файлы

Пути после переименования. M обозначает изменение, R перенос с возможными правками, A новый файл.

```text
M CHANGELOG.md
M Cargo.lock
M Cargo.toml
M README.md
M assets/corpus/LICENSE.md
A assets/icons/io.github.Russian1am.OctoType.svg
A assets/io.github.Russian1am.OctoType.desktop
M benchmark.sh
A benchmarks/0.3.0/after.csv
A benchmarks/0.3.0/before.csv
M build.sh
R crates/octotype-core/Cargo.toml
R crates/octotype-core/benches/selection.rs
R crates/octotype-core/src/adaptive.rs
R crates/octotype-core/src/corpus.rs
R crates/octotype-core/src/learner.rs
R crates/octotype-core/src/lib.rs
R crates/octotype-core/src/typing.rs
R crates/octotype-core/tests/practice.rs
R crates/octotype-desktop/Cargo.toml
R crates/octotype-desktop/src/area.rs
R crates/octotype-desktop/src/benchmark.rs
R crates/octotype-desktop/src/config.rs
A crates/octotype-desktop/src/controls.rs
A crates/octotype-desktop/src/history.rs
R crates/octotype-desktop/src/lesson.rs
R crates/octotype-desktop/src/main.rs
A crates/octotype-desktop/src/options.rs
R crates/octotype-desktop/src/palette.rs
R crates/octotype-desktop/src/theme.css
R crates/octotype-desktop/src/toolbar.rs
R crates/octotype-desktop/src/ui.rs
R crates/octotype-storage/Cargo.toml
R crates/octotype-storage/examples/measure.rs
R crates/octotype-storage/src/lib.rs
R crates/octotype-storage/src/resume.sql
A crates/octotype-storage/src/runs.rs
A crates/octotype-storage/src/runs.sql
R crates/octotype-storage/src/schema.sql
R crates/octotype-storage/tests/storage.rs
M docs/ARCHITECTURE.md
M docs/AUDIT.md
M docs/BUILD.md
M docs/CORPUS.md
M docs/DATABASE.md
M docs/DEVELOPMENT.md
M docs/PERFORMANCE.md
A docs/RELEASE-0.3.0.md
M docs/ROADMAP.md
M docs/TROUBLESHOOTING.md
M docs/USER_GUIDE.md
M docs/colors.png
A docs/half-blind.png
M docs/practice.png
A install.sh
M profile.sh
M run.sh
A tests/profiles.sh
A tests/runs.sh
M tests/x11.sh
M tools/corpus-compiler/Cargo.toml
M tools/corpus-compiler/src/main.rs
```
