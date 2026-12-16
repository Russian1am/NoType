# Файлы исходного снимка

Проверка кода включала чтение и разбор синтаксиса. Для данных проверялись формат и структура, для словарей дополнительно сборка, допустимые символы, уникальность и выборочная доступность индекса. Иллюстрации и исторические отчёты не входят в исполняемый код. SHA-256 приведены в [before.sha256](before.sha256).

|Файл|Строк|Проверка или охват|Функции до → после|
|---|---:|---|---|
| .gitignore | 3 | исключение target, VTC и измерений | 0 → 0 |
| AGENTS.md | 7 | Правила разработки · сверка документации | 0 → 0 |
| CHANGELOG.md | 9 | 0.2.0 · сверка документации | 0 → 0 |
| Cargo.lock | 1117 | 116 записей, версии и связи | 0 → 0 |
| Cargo.toml | 23 | профили и члены | 0 → 0 |
| README.md | 25 | VektorType · сверка документации | 0 → 0 |
| assets/corpus/LICENSE.md | 14 | VektorType training data · сверка документации | 0 → 0 |
| assets/corpus/fallback/en.txt | 1 | 301 разных из 310 слов | 0 → 0 |
| assets/corpus/fallback/ru.txt | 2 | 251 разных из 279 слов | 0 → 0 |
| assets/corpus/source/en.txt | 1000 | 12000 разных из 12000 слов | 0 → 0 |
| assets/corpus/source/ru.txt | 1000 | 12000 разных из 12000 слов | 0 → 0 |
| benchmark.sh | 40 | A196 | 0 → 0 |
| benchmarks/initial.csv | 21 | исторические серии · структура полей | 0 → 0 |
| benchmarks/results.csv | 17 | исторические серии · структура полей | 0 → 0 |
| benchmarks/v0.2.csv | 17 | исторические серии · структура полей | 0 → 0 |
| benchmarks/window.tsv | 801 | исторические серии · структура полей | 0 → 0 |
| build.sh | 22 | A193 | 0 → 0 |
| crates/vektortype-core/Cargo.toml | 15 | цели, edition, зависимости | 0 → 0 |
| crates/vektortype-core/benches/selection.rs | 9 | A001 | 1 → 1 |
| crates/vektortype-core/src/adaptive.rs | 146 | A002–A006 | 5 → 7 |
| crates/vektortype-core/src/corpus.rs | 252 | A007–A018 | 12 → 12 |
| crates/vektortype-core/src/learner.rs | 141 | A019–A029 | 11 → 12 |
| crates/vektortype-core/src/lib.rs | 62 | A030–A033 | 4 → 5 |
| crates/vektortype-core/src/typing.rs | 331 | A034–A051 | 18 → 18 |
| crates/vektortype-core/tests/practice.rs | 111 | A052–A058 | 7 → 8 |
| crates/vektortype-desktop/Cargo.toml | 15 | цели, edition, зависимости | 0 → 0 |
| crates/vektortype-desktop/src/area.rs | 168 | A059–A061 | 3 → 7 |
| crates/vektortype-desktop/src/config.rs | 144 | A062–A071 | 10 → 10 |
| crates/vektortype-desktop/src/lesson.rs | 279 | A072–A078 | 7 → 9 |
| crates/vektortype-desktop/src/main.rs | 911 | A079–A092 | 14 → 13 |
| crates/vektortype-desktop/src/palette.rs | 391 | A093–A099 | 7 → 8 |
| crates/vektortype-desktop/src/theme.css | 37 | A191 | 0 → 0 |
| crates/vektortype-desktop/src/toolbar.rs | 262 | A100–A106 | 7 → 7 |
| crates/vektortype-desktop/src/ui.rs | 309 | A107–A115 | 9 → 10 |
| crates/vektortype-storage/Cargo.toml | 10 | цели, edition, зависимости | 0 → 0 |
| crates/vektortype-storage/examples/measure.rs | 114 | A116–A117 | 2 → 2 |
| crates/vektortype-storage/src/lib.rs | 333 | A118–A136 | 19 → 19 |
| crates/vektortype-storage/src/resume.sql | 8 | A190 | 0 → 0 |
| crates/vektortype-storage/src/schema.sql | 22 | A189 | 0 → 0 |
| crates/vektortype-storage/tests/storage.rs | 163 | A137–A139 | 3 → 4 |
| docs/ALGORITHMS.md | 36 | Как оценивается печать · сверка документации | 0 → 0 |
| docs/ARCHITECTURE.md | 28 | Устройство VektorType · сверка документации | 0 → 0 |
| docs/BENCHMARKS.md | 56 | Измерения 0.1.0 · сверка документации | 0 → 0 |
| docs/BUILD.md | 28 | Сборка под Linux · сверка документации | 0 → 0 |
| docs/CORPUS.md | 32 | Словари VTC1 · сверка документации | 0 → 0 |
| docs/DATABASE.md | 23 | Локальная база · сверка документации | 0 → 0 |
| docs/DEVELOPMENT.md | 15 | Разработка · сверка документации | 0 → 0 |
| docs/PERFORMANCE.md | 27 | Производительность · сверка документации | 0 → 0 |
| docs/ROADMAP.md | 13 | Статус 0.1.0 · сверка документации | 0 → 0 |
| docs/TROUBLESHOOTING.md | 14 | Диагностика · сверка документации | 0 → 0 |
| docs/USER_GUIDE.md | 44 | Первая тренировка · сверка документации | 0 → 0 |
| docs/colors.png | — | PNG · размеры и роль в руководстве | 0 → 0 |
| docs/practice.png | — | PNG · размеры и роль в руководстве | 0 → 0 |
| profile.sh | 23 | A195 | 0 → 0 |
| run.sh | 48 | A194 | 0 → 0 |
| rust-toolchain.toml | 4 | stable, clippy, rustfmt | 0 → 0 |
| setup.sh | 17 | A192 | 0 → 0 |
| tests/x11.sh | 82 | A197 | 0 → 0 |
| tools/corpus-compiler/Cargo.toml | 7 | цели, edition, зависимости | 0 → 0 |
| tools/corpus-compiler/src/main.rs | 14 | A140 | 1 → 1 |

Добавлен модуль crates/vektortype-desktop/src/benchmark.rs. Новые функции и координаты приведены в [повторной проверке](after-ops.md). Тестовая оснастка и сгенерированные приложения отчёта в исходный снимок не входят.

## Граф Cargo

[Активные рёбра, в том числе dev и build](deps.txt). В таблице приведён и платформенный резерв lock-файла. Надпись «вне дерева» относится к этой сборке Linux.

|Пакет|Версия|В дереве|Прямые зависимости из lock|
|---|---|---|---|
| aho-corasick | 1.1.5 | вне дерева | memchr |
| anes | 0.1.6 | да | — |
| anstyle | 1.0.15 | да | — |
| autocfg | 1.5.2 | да | — |
| bitflags | 2.13.2 | да | — |
| cairo-rs | 0.21.5 | да | bitflags, cairo-sys-rs, glib, libc |
| cairo-sys-rs | 0.21.5 | да | glib-sys, libc, system-deps |
| cast | 0.3.0 | да | — |
| cfg-expr | 0.20.11 | да | smallvec, target-lexicon |
| cfg-if | 1.0.5 | да | — |
| ciborium | 0.2.2 | да | ciborium-io, ciborium-ll, serde |
| ciborium-io | 0.2.2 | да | — |
| ciborium-ll | 0.2.2 | да | ciborium-io, half |
| clap | 4.6.10 | да | clap_builder |
| clap_builder | 4.6.10 | да | anstyle, clap_lex |
| clap_lex | 1.1.2 | да | — |
| corpus-compiler | 0.1.0 | да | vektortype-core |
| criterion | 0.5.1 | да | anes, cast, ciborium, clap, criterion-plot, is-terminal, itertools, num-traits, once_cell, oorandom, regex, serde, serde_derive, serde_json, tinytemplate, walkdir |
| criterion-plot | 0.5.0 | да | cast, itertools |
| crunchy | 0.2.4 | вне дерева | — |
| either | 1.19.0 | да | — |
| equivalent | 1.0.3 | да | — |
| fallible-iterator | 0.3.0 | да | — |
| fallible-streaming-iterator | 0.1.9 | да | — |
| field-offset | 0.3.6 | да | memoffset, rustc_version |
| foldhash | 0.1.5 | да | — |
| futures-channel | 0.3.34 | да | futures-core |
| futures-core | 0.3.34 | да | — |
| futures-executor | 0.3.34 | да | futures-core, futures-task, futures-util |
| futures-io | 0.3.34 | да | — |
| futures-macro | 0.3.34 | да | proc-macro2, quote, syn 3.0.10 |
| futures-task | 0.3.34 | да | — |
| futures-util | 0.3.34 | да | futures-core, futures-macro, futures-task, pin-project-lite, slab |
| gdk-pixbuf | 0.21.5 | да | gdk-pixbuf-sys, gio, glib, libc |
| gdk-pixbuf-sys | 0.21.5 | да | gio-sys, glib-sys, gobject-sys, libc, system-deps |
| gdk4 | 0.10.3 | да | cairo-rs, gdk-pixbuf, gdk4-sys, gio, glib, libc, pango |
| gdk4-sys | 0.10.3 | да | cairo-sys-rs, gdk-pixbuf-sys, gio-sys, glib-sys, gobject-sys, libc, pango-sys, pkg-config, system-deps |
| gio | 0.21.5 | да | futures-channel, futures-core, futures-io, futures-util, gio-sys, glib, libc, pin-project-lite, smallvec |
| gio-sys | 0.21.5 | да | glib-sys, gobject-sys, libc, system-deps, windows-sys |
| glib | 0.21.5 | да | bitflags, futures-channel, futures-core, futures-executor, futures-task, futures-util, gio-sys, glib-macros, glib-sys, gobject-sys, libc, memchr, smallvec |
| glib-macros | 0.21.5 | да | heck, proc-macro-crate, proc-macro2, quote, syn 2.0.119 |
| glib-sys | 0.21.5 | да | libc, system-deps |
| gobject-sys | 0.21.5 | да | glib-sys, libc, system-deps |
| graphene-rs | 0.21.5 | да | glib, graphene-sys, libc |
| graphene-sys | 0.21.5 | да | glib-sys, libc, pkg-config, system-deps |
| gsk4 | 0.10.3 | да | cairo-rs, gdk4, glib, graphene-rs, gsk4-sys, libc, pango |
| gsk4-sys | 0.10.3 | да | cairo-sys-rs, gdk4-sys, glib-sys, gobject-sys, graphene-sys, libc, pango-sys, system-deps |
| gtk4 | 0.10.3 | да | cairo-rs, field-offset, futures-channel, gdk-pixbuf, gdk4, gio, glib, graphene-rs, gsk4, gtk4-macros, gtk4-sys, libc, pango |
| gtk4-macros | 0.10.3 | да | proc-macro-crate, proc-macro2, quote, syn 2.0.119 |
| gtk4-sys | 0.10.3 | да | cairo-sys-rs, gdk-pixbuf-sys, gdk4-sys, gio-sys, glib-sys, gobject-sys, graphene-sys, gsk4-sys, libc, pango-sys, system-deps |
| half | 2.7.1 | да | cfg-if, crunchy, zerocopy |
| hashbrown | 0.15.5 | да | foldhash |
| hashbrown | 0.17.2 | да | — |
| hashlink | 0.10.0 | да | hashbrown 0.15.5 |
| heck | 0.5.0 | да | — |
| hermit-abi | 0.5.3 | вне дерева | — |
| indexmap | 2.15.0 | да | equivalent, hashbrown 0.17.2 |
| is-terminal | 0.4.17 | да | hermit-abi, libc, windows-sys |
| itertools | 0.10.5 | да | either |
| itoa | 1.0.19 | да | — |
| libc | 0.2.191 | да | — |
| libsqlite3-sys | 0.35.0 | да | pkg-config, vcpkg |
| memchr | 2.8.4 | да | — |
| memmap2 | 0.9.12 | да | libc |
| memoffset | 0.9.1 | да | autocfg |
| num-traits | 0.2.19 | да | autocfg |
| once_cell | 1.21.4 | да | — |
| oorandom | 11.1.5 | да | — |
| pango | 0.21.5 | да | gio, glib, libc, pango-sys |
| pango-sys | 0.21.5 | да | glib-sys, gobject-sys, libc, system-deps |
| pin-project-lite | 0.2.19 | да | — |
| pkg-config | 0.3.34 | да | — |
| proc-macro-crate | 3.5.0 | да | toml_edit |
| proc-macro2 | 1.0.107 | да | unicode-ident |
| quote | 1.0.47 | да | proc-macro2 |
| regex | 1.13.2 | да | aho-corasick, memchr, regex-automata, regex-syntax |
| regex-automata | 0.4.19 | да | aho-corasick, memchr, regex-syntax |
| regex-syntax | 0.8.12 | да | — |
| rusqlite | 0.37.0 | да | bitflags, fallible-iterator, fallible-streaming-iterator, hashlink, libsqlite3-sys, smallvec |
| rustc_version | 0.4.1 | да | semver |
| same-file | 1.0.6 | да | winapi-util |
| semver | 1.0.28 | да | — |
| serde | 1.0.230 | да | serde_core, serde_derive |
| serde_core | 1.0.230 | да | serde_derive |
| serde_derive | 1.0.230 | да | proc-macro2, quote, syn 3.0.10 |
| serde_json | 1.0.157 | да | itoa, memchr, serde, serde_core, zmij |
| serde_spanned | 1.1.3 | да | serde_core |
| slab | 0.4.12 | да | — |
| smallvec | 1.16.6 | да | — |
| syn | 2.0.119 | да | proc-macro2, quote, unicode-ident |
| syn | 3.0.10 | да | proc-macro2, quote, unicode-ident |
| system-deps | 7.0.8 | да | cfg-expr, heck, pkg-config, toml 1.2.3+spec-1.1.0, version-compare |
| target-lexicon | 0.13.5 | да | — |
| tinytemplate | 1.2.1 | да | serde, serde_json |
| toml | 0.9.12+spec-1.1.0 | да | indexmap, serde_core, serde_spanned, toml_datetime 0.7.5+spec-1.1.0, toml_parser, toml_writer, winnow 0.7.15 |
| toml | 1.2.3+spec-1.1.0 | да | indexmap, serde_core, serde_spanned, toml_datetime 1.1.3+spec-1.1.0, toml_parser, toml_writer, winnow 1.0.5 |
| toml_datetime | 0.7.5+spec-1.1.0 | да | serde_core |
| toml_datetime | 1.1.3+spec-1.1.0 | да | serde_core |
| toml_edit | 0.25.21+spec-1.1.0 | да | indexmap, toml_datetime 1.1.3+spec-1.1.0, toml_parser, winnow 1.0.5 |
| toml_parser | 1.1.7+spec-1.1.0 | да | winnow 1.0.5 |
| toml_writer | 1.2.0+spec-1.1.0 | да | — |
| unicode-ident | 1.0.27 | да | — |
| vcpkg | 0.2.15 | да | — |
| vektortype-core | 0.1.0 | да | criterion, memmap2, serde |
| vektortype-desktop | 0.2.0 | да | gtk4, serde, toml 0.9.12+spec-1.1.0, vektortype-core, vektortype-storage |
| vektortype-storage | 0.1.0 | да | rusqlite, serde, serde_json, vektortype-core |
| version-compare | 0.2.1 | да | — |
| walkdir | 2.5.1 | да | same-file, winapi-util |
| winapi-util | 0.1.11 | вне дерева | windows-sys |
| windows-link | 0.2.1 | вне дерева | — |
| windows-sys | 0.61.2 | вне дерева | windows-link |
| winnow | 0.7.15 | да | — |
| winnow | 1.0.5 | да | memchr |
| zerocopy | 0.8.66 | да | zerocopy-derive |
| zerocopy-derive | 0.8.66 | да | proc-macro2, quote, syn 2.0.119 |
| zmij | 1.0.23 | да | — |
