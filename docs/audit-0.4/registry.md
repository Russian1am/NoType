# A. Реестр до изменений

[Доклад и условия измерений](../AUDIT-0.4.md) · [сравнение](comparison.md) · [операции](before-ops.md)

R001–R206 соответствуют определениям Rust. R207–R266 выделяют важные части тех же функций. R267–R281 охватывают внешние сценарии, CSS и DDL. Это уровни детализации, времена вложенных работ складывать нельзя. Все номера строк здесь относятся к 840a25b.

## Обозначения и модель затрат

- В формулах опущено O(…). Память включает новый результат и временные структуры, исключает переданные объекты, чужие кэши и файловый кеш ОС. Время охватывает указанную операцию без ожидания ОС, диска, блокировок или человека. Для обработчика отдельно показана отложенная работа. При фиксированном входе и одном пути лучшая, типичная и худшая оценки совпадают. Обозначение 1 указывает на фиксированный объём работы. Ранний отказ, пропуск или пустой итератор часто стоят O(1).
- N — длина текста или обрабатываемого поля, P — введённый префикс либо число сохранённых точек скорости в истории (до 3600). Время по скалярным позициям эквивалентно времени по байтам UTF-8 с множителем до 4. W — длина слова (до 64 в VTC) или суффикса (до 3). A — буквы раскладки (26 или 33), таблица кодов фиксирована (256). R — окно ритма (31). R054 и R062 включают две сортировки, на release и повторах клавиш ранний выход. За время задания в сумме накапливаются O(N+P+E+D+H) данных, до отправки пакета E и D растут. Push в Vec амортизированно O(1), расширение O(длины). Ввод с R фиксированной величины амортизированно O(1) по N.
- H — вместимость таблицы навыков, D — изменённые ID до удаления повторов, Δ — непросмотренная часть D. Ожидаемая стоимость обращения HashMap/HashSet O(1) при ограниченном ключе, худшая O(H) или O(размера множества), включая перераспределение. Для R034 и R005–008 после приведён тёплый адаптивный случай. Первый запрос, другой фильтр и уменьшение максимума могут потребовать O(H). Проверка изменений ограничена H. Пустой блок стоит O(1).
- L — объём исходного словаря и строящегося индекса, Lₚ — материалы полного текста. G — разные граммы, Y — просмотренные элементы списка вхождений, K — кандидаты до удаления повторов (до 288), J′ — число фактических записей настроек (от 1 до J), J — число повторений, слов, пакетов или записей страницы (30). Q = logG + K·logK + K·W при фиксированном top-4 и 24 последних словах. Без фокуса нет поиска в индексе, повреждённый список может добавить Y. B = H + J·Q + N, C = L·(A + logG) + A, включая проверку допустимых букв при компиляции. Бинарный поиск может попасть сразу, обычно и в худшем случае логарифмический. Логарифмы ограничены снизу единицей.
- X — байты конфигурации, поля, пути или подписи, I — 24 роли, S — байты CSS, M — элементы формы, Fₚ — профили с именами обычной длины. Для произвольных имён нужно также учесть хеширование и сравнение строк по байтам. TOML оценён для плоского конфига приложения. Z — файлы временного каталога.
- T — строки затронутой таблицы или страницы БД при копировании, V — дни профиля, E — события либо ошибочные позиции в истории. Для истории N включает payload одной записи. Учитываем поиск по B-tree, переменные поля отдельно. При J попаданиях получаем до J логарифмических обращений к таблице по индексу. WAL, page faults и планировщик в формулу не входят. Открытие R171 в обычной схеме постоянно по числу событий, миграция отдельно. R184 — создание потока, R264 — обработка очереди. Время закрытия зависит и от недописанных пакетов. R135–136 показывают обычный запуск, CLI ведёт в R189–190, завершение в R187, события учитываются отдельно. R110 предполагает файл на диске, резервный путь стоит C.
- Rₛ — строки до окна, Vₜ — символы от первой потенциально видимой строки до курсора, U — цветовые группы, Zₚ — площадь растровой маски, Λ — поиск диапазонов внутри Pango. F — формирование layout и N запросов позиции, до квадратичного времени при линейной стоимости запроса. F′ — формирование layout и последовательный обход, на простом тексте линейное число переходов. В сложных случаях сохраняется F. Для Sentence после первого O(N) индексирования учитываем logN и разметку выбранной части. R074 и R080 показывают прогретый узел без маски, холодный кадр добавляет R071 и до пяти построений слоёв по O(N). Vₜ в худшем случае P. Стоимость растеризации и вставки атрибутов внутри GTK/Pango не гарантирована их API. Оценки подсветки относятся к вычислению интервалов.
- Внешние сценарии оценены по собственным операциям без стоимости Cargo, X-сервера и целевой программы. Фиксированные тестовые последовательности рассматриваются по размерам данных, если вход масштабируется. Подробности всех ветвлений, сигналов и вызовов находятся в приложении операций.

Время в мкс, медиана. Прочерк означает отсутствие изолированного замера. R006, R008, R015, R033, R062, R178 — медианы шести медиан measure для одной выборки, 14 слов, mmap, learn, пары press/release и пакета 100 событий соответственно. R009 — весь русский корпус, R034 — неизменная модель на 12 тыс. слов, R057 — цель 24 тыс. и префикс 12 тыс., R071 — Line 4096, R080 — тёплый Code 4096, R134 — разнесённые нажатия, R232 — только запрос страницы и преобразование строк. Ни одна из этих метрик не равна задержке монитора.

|ID|Файл и функция|Назначение|Время O|Память O|До, мкс|Частота|Ограничение или свойство|
|---|---|---|---|---|---|---|---|
|R001|`crates/octotype-core/benches/selection.rs:3–7` · `bench`|Criterion на малом RU|J·B|N+K|—|бенч|Нет обоснования для усложнения|
|R002|`crates/octotype-core/src/adaptive.rs:7–9` · `default`|Восемь весов|1|1|—|селектор|Фиксированное число операций|
|R003|`crates/octotype-core/src/adaptive.rs:23–35` · `new`|Инициализация выбора|1|1|—|урок|Фиксированное число операций|
|R004|`crates/octotype-core/src/adaptive.rs:36–39` · `random`|Шаг LCG|1|1|—|кандидат|Фиксированное число операций|
|R005|`crates/octotype-core/src/adaptive.rs:40–46` · `focus`|Поиск фокуса тренировки|H|1|—|выбор|Проход по модели|
|R006|`crates/octotype-core/src/adaptive.rs:48–50` · `pick`|Рейтинг и выбор top-4|H+Q|K|103.597|слово|Повторный поиск фокуса|
|R007|`crates/octotype-core/src/adaptive.rs:52–137` · `pick_focused`|Сортировка пула и рейтинг top-4|Q|K|—|кандидаты слова|Нет обоснования для усложнения|
|R008|`crates/octotype-core/src/adaptive.rs:138–154` · `block`|Набор слов в строку|B|N+K|1066.435|урок|Один поиск на блок|
|R009|`crates/octotype-core/src/corpus.rs:20–101` · `compile`|Сборка VTC и индекса|C|L|75525.387|установка|Проверка алфавита и дерево|
|R010|`crates/octotype-core/src/corpus.rs:52–54` · `put`|Запись u32 LE|1|1|—|поле|Фиксированное число операций|
|R011|`crates/octotype-core/src/corpus.rs:112–114` · `read`|Чтение u32 LE|1|1|—|поле|Фиксированное число операций|
|R012|`crates/octotype-core/src/corpus.rs:116–121` · `bytes`|Заимствование mmap или Vec|1|1|—|доступ|Фиксированное число операций|
|R013|`crates/octotype-core/src/corpus.rs:122–142` · `parse`|Заголовок и размеры VTC|1|1|—|открытие|Сложение после умножения могло переполниться|
|R014|`crates/octotype-core/src/corpus.rs:143–150` · `builtin`|Компиляция встроенного списка|C|L|—|отказ|Нет обоснования для усложнения|
|R015|`crates/octotype-core/src/corpus.rs:151–157` · `open`|Файловое отображение|1|1|6.890|урок|Страницы подгружаются лениво|
|R016|`crates/octotype-core/src/corpus.rs:158–160` · `size`|Число слов по заголовку|1|1|—|выбор|Фиксированное число операций|
|R017|`crates/octotype-core/src/corpus.rs:161–188` · `word`|Проверка UTF-8 и кодов|W|1|—|кандидат|NaN попадал в рейтинг|
|R018|`crates/octotype-core/src/corpus.rs:189–212` · `matching`|Поиск и ленивое чтение списка|logG+Y|1|—|поиск граммы|Нет обоснования для усложнения|
|R019|`crates/octotype-core/src/corpus.rs:215–228` · `bounds`|Повреждения заголовка|1|1|—|тест|Фиксированное число операций|
|R020|`crates/octotype-core/src/corpus.rs:231–256` · `expanded_vocabularies_are_unique_and_indexed`|Полные словари, индекс, лимит|C+W·Y+B|L+N|—|тест|Проверка вне рабочего цикла|
|R021|`crates/octotype-core/src/full.rs:25–32` · `default`|Флаги полного текста|1|1|—|настройки|Фиксированное число операций|
|R022|`crates/octotype-core/src/full.rs:35–40` · `normalize`|Нормализация маски|1|1|—|загрузка|Фиксированное число операций|
|R023|`crates/octotype-core/src/full.rs:41–45` · `toggle`|Переключение категории|1|1|—|настройка|Фиксированное число операций|
|R024|`crates/octotype-core/src/full.rs:46–126` · `generate`|Сборка предложений или слов по категориям|Lₚ+N|Lₚ+N|—|урок|Нет обоснования для усложнения|
|R025|`crates/octotype-core/src/full.rs:132–176` · `switches_and_tagged_vocabulary`|Проверка тегов и параметров|Lₚ+N|Lₚ+N|—|тест|Проверка вне рабочего цикла|
|R026|`crates/octotype-core/src/learner.rs:13–15` · `risk`|Сглаженный риск|1|1|—|грамма|Фиксированное число операций|
|R027|`crates/octotype-core/src/learner.rs:16–18` · `confidence`|Уверенность|1|1|—|грамма|Фиксированное число операций|
|R028|`crates/octotype-core/src/learner.rs:19–25` · `retention`|Забывание|1|1|—|грамма|Фиксированное число операций|
|R029|`crates/octotype-core/src/learner.rs:26–32` · `deficit`|Дефицит|1|1|—|грамма|Фиксированное число операций|
|R030|`crates/octotype-core/src/learner.rs:40–47` · `right`|Определение руки|1|1|—|буква|Фиксированное число операций|
|R031|`crates/octotype-core/src/learner.rs:48–57` · `gram`|Упаковка суффикса|W|1|—|контекст|Нет обоснования для усложнения|
|R032|`crates/octotype-core/src/learner.rs:59–74` · `observe`|Обновление EWMA и счётчиков|1|1|—|навык|Частая запись в журнал|
|R033|`crates/octotype-core/src/learner.rs:75–105` · `learn`|Обучение и позиция|1|1|0.170|ввод|Фиксированное число операций|
|R034|`crates/octotype-core/src/learner.rs:106–118` · `weakest`|Поиск максимального дефицита|H|1|30.928|подбор и сводка|Одинаковый фильтр сканирует H|
|R035|`crates/octotype-core/src/learner.rs:119–126` · `changes`|Сортировка и дедупликация|D·logD|D|—|пакет|Сортировка перед сохранением|
|R036|`crates/octotype-core/src/learner.rs:129–139` · `posterior_and_decay`|Проверка риска и памяти|1|1|—|тест|Фиксированное число операций|
|R037|`crates/octotype-core/src/learner.rs:142–163` · `keyboard_positions_match_both_layouts`|Сверка раскладок|A²|1|—|тест|Проверка вне рабочего цикла|
|R038|`crates/octotype-core/src/lib.rs:10–12` · `alphabet`|Выбор алфавита|1|1|—|язык|Фиксированное число операций|
|R039|`crates/octotype-core/src/lib.rs:14–26` · `positions`|Таблица позиций байтов|A|1|—|раскладка|Ленивая инициализация один раз|
|R040|`crates/octotype-core/src/lib.rs:28–37` · `code`|Кодирование ё и ASCII|1|1|—|знак|Фиксированное число операций|
|R041|`crates/octotype-core/src/lib.rs:38–48` · `decode`|Восстановление строки|1|1|—|подсказка|Фиксированное число операций|
|R042|`crates/octotype-core/src/lib.rs:49–55` · `grams`|Окна длины 1–3|W|1|—|слово|Нет обоснования для усложнения|
|R043|`crates/octotype-core/src/segments.rs:3–26` · `segments`|Границы предложений и групп|N|N|—|упражнение|Нет обоснования для усложнения|
|R044|`crates/octotype-core/src/segments.rs:28–48` · `segment_offsets_preserve_spaces_and_unicode`|Восстановление UTF-8 из сегментов|N|N|—|тест|Проверка вне рабочего цикла|
|R045|`crates/octotype-core/src/typing.rs:39–41` · `ratio`|Деление с защитой нуля|1|1|—|метрика|Фиксированное число операций|
|R046|`crates/octotype-core/src/typing.rs:43–49` · `cpm`|Верные знаки в минуту|1|1|—|метрика|Фиксированное число операций|
|R047|`crates/octotype-core/src/typing.rs:50–52` · `net`|Чистая скорость|1|1|—|метрика|Фиксированное число операций|
|R048|`crates/octotype-core/src/typing.rs:53–59` · `gross`|Валовая скорость|1|1|—|метрика|Фиксированное число операций|
|R049|`crates/octotype-core/src/typing.rs:60–62` · `first_pass`|Точность первой попытки|1|1|—|метрика|Фиксированное число операций|
|R050|`crates/octotype-core/src/typing.rs:63–65` · `accuracy`|Итоговая точность|1|1|—|метрика|Фиксированное число операций|
|R051|`crates/octotype-core/src/typing.rs:66–68` · `corrections`|Доля исправлений|1|1|—|метрика|Фиксированное число операций|
|R052|`crates/octotype-core/src/typing.rs:69–71` · `kspc`|Нажатий на знак|1|1|—|метрика|Фиксированное число операций|
|R053|`crates/octotype-core/src/typing.rs:72–77` · `safe`|Условия безопасности|1|1|—|адаптация|Фиксированное число операций|
|R054|`crates/octotype-core/src/typing.rs:87–117` · `accept`|Фильтр MAD, ритм и усталость|R·logR|R|—|интервал|Окно ограничено 31|
|R055|`crates/octotype-core/src/typing.rs:134–147` · `valid`|Контроль маски и границ|N+P|1|—|восстановление|Нет обоснования для усложнения|
|R056|`crates/octotype-core/src/typing.rs:169–192` · `new`|Подготовка char и буферов|N+H|N+H|—|урок|Нет обоснования для усложнения|
|R057|`crates/octotype-core/src/typing.rs:193–209` · `checkpoint`|Снимок для продолжения|N+P|N+P|50.461|сохранение|Полный снимок даже при малой правке|
|R058|`crates/octotype-core/src/typing.rs:210–222` · `restore`|Возобновление и маркер ошибки|N+H|N+H|—|запуск|Нет обоснования для усложнения|
|R059|`crates/octotype-core/src/typing.rs:223–225` · `elapsed_at`|Время с переносом|1|1|—|таймер|Фиксированное число операций|
|R060|`crates/octotype-core/src/typing.rs:226–231` · `blur`|Сброс удержаний|1|1|—|фокус|Фиксированное число операций|
|R061|`crates/octotype-core/src/typing.rs:232–234` · `complete`|Конец блока|1|1|—|событие|Фиксированное число операций|
|R062|`crates/octotype-core/src/typing.rs:235–345` · `input`|Ввод, отмена, события и обучение|R·logR|R|0.331|клавиша|Рост векторов и отложенный idle|
|R063|`crates/octotype-core/tests/practice.rs:2–18` · `press`|Имитация press и release|R·logR|R|—|тест|Проверка вне рабочего цикла|
|R064|`crates/octotype-core/tests/practice.rs:20–34` · `corrections`|Проверка формул и исправлений|1|1|—|тест|Фиксированное число операций|
|R065|`crates/octotype-core/tests/practice.rs:36–52` · `repeat_overlap_and_blur`|Повторы и потеря фокуса|1|1|—|тест|Фиксированное число операций|
|R066|`crates/octotype-core/tests/practice.rs:54–67` · `indexed_drill`|Индекс и микродрилл|C+Q|L|—|тест|Проверка вне рабочего цикла|
|R067|`crates/octotype-core/tests/practice.rs:69–82` · `long_session`|Длинная тренировка|N|N|—|тест|Проверка вне рабочего цикла|
|R068|`crates/octotype-core/tests/practice.rs:85–98` · `deterministic_selection`|Повторяемость выбора|C+B|L+N|—|тест|Проверка вне рабочего цикла|
|R069|`crates/octotype-core/tests/practice.rs:100–111` · `first_error_survives_retries`|Первая ошибка и удержание|1|1|—|тест|Фиксированное число операций|
|R070|`crates/octotype-core/tests/practice.rs:114–142` · `block_preserves_pick_order_and_adapts_between_blocks`|Равенство пакетного выбора поштучному|C+B|L+N|—|тест|Проверка вне рабочего цикла|
|R071|`crates/octotype-desktop/src/area.rs:28–87` · `new`|Расстановка и координаты символов|N+F|N|326275.729|геометрия|Повторные запросы по смещениям|
|R072|`crates/octotype-desktop/src/area.rs:89–144` · `half_blind`|Видимые интервалы и маска|logN+Vₜ+Zₚ+Λ|Zₚ+Vₜ|—|кадр|Pango и растровая маска|
|R073|`crates/octotype-desktop/src/area.rs:145–154` · `first_visible`|Первый символ видимой строки|logN|1|—|кадр|Зависит от ограниченного окна|
|R074|`crates/octotype-desktop/src/area.rs:157–167` · `paint`|Добавление кешированного узла GSK|1|1|—|слой|Первое использование строит слой|
|R075|`crates/octotype-desktop/src/area.rs:171–194` · `mosaic`|Растр плиток|Zₚ|Zₚ|—|маска|Нет обоснования для усложнения|
|R076|`crates/octotype-desktop/src/area.rs:196–213` · `draw_cursor`|Форма курсора|1|1|—|кадр|Фиксированное число операций|
|R077|`crates/octotype-desktop/src/area.rs:222–226` · `sample`|Кубическая интерполяция|1|1|—|кадр|Фиксированное число операций|
|R078|`crates/octotype-desktop/src/area.rs:227–249` · `update`|Смена цели анимации|1|1|—|кадр|Фиксированное число операций|
|R079|`crates/octotype-desktop/src/area.rs:276–280` · `dispose`|Отключение таймера|1|1|—|уничтожение|Фиксированное число операций|
|R080|`crates/octotype-desktop/src/area.rs:283–479` · `snapshot`|Видимый текст, номер строки и курсор|logN+Vₜ+U+Rₛ|U+Vₜ|23.959|кадр|Проход от первой строки в Code|
|R081|`crates/octotype-desktop/src/area.rs:484–511` · `configure`|Таймер мигания|1|1|—|настройка|Фиксированное число операций|
|R082|`crates/octotype-desktop/src/area.rs:512–527` · `set_style`|Обновление шрифта, цветов и кеша|X|X|—|оформление|Нет обоснования для усложнения|
|R083|`crates/octotype-desktop/src/area.rs:528–538` · `extend`|Дополнение цели и accessible|N|N|—|таймер|Перестроение доступного текста|
|R084|`crates/octotype-desktop/src/area.rs:539–545` · `set`|Установка сессии и accessible|N|N|—|урок|Инвалидация разметки|
|R085|`crates/octotype-desktop/src/area.rs:550–652` · `render_profiles_and_carets`|Проверка профилей и прокрутки|F+N|N|—|тест|Проверка вне рабочего цикла|
|R086|`crates/octotype-desktop/src/benchmark.rs:2–76` · `schedule`|Кадр запуска и эмуляция клавиш|N·(logN+R·logR)|N|—|замер|Нет обоснования для усложнения|
|R087|`crates/octotype-desktop/src/benchmark.rs:77–94` · `benchmark_key`|Перевод кириллицы для GDK|1|1|—|замер|Фиксированное число операций|
|R088|`crates/octotype-desktop/src/benchmark.rs:95–106` · `cpu_ticks`|Чтение счётчиков CPU|X|X|—|замер|Нет обоснования для усложнения|
|R089|`crates/octotype-desktop/src/config.rs:36–48` · `default`|Стандартные параметры курсора и прокрутки|1|1|—|запуск|Фиксированное число операций|
|R090|`crates/octotype-desktop/src/config.rs:92–120` · `default`|Стандартная конфигурация|1|1|—|запуск|Фиксированное число операций|
|R091|`crates/octotype-desktop/src/config.rs:122–139` · `dir`|Разрешение каталога XDG|X|X|—|путь|Нет обоснования для усложнения|
|R092|`crates/octotype-desktop/src/config.rs:141–174` · `load`|Создание каталогов и TOML|X·logX|X|—|запуск|Нет обоснования для усложнения|
|R093|`crates/octotype-desktop/src/config.rs:175–181` · `save`|Запись временного TOML и rename|X|X|—|изменение|Нет обоснования для усложнения|
|R094|`crates/octotype-desktop/src/config.rs:182–184` · `t`|Локализация|1|1|—|подпись|Фиксированное число операций|
|R095|`crates/octotype-desktop/src/config.rs:185–187` · `timed`|Проверка секунд|1|1|—|событие|Фиксированное число операций|
|R096|`crates/octotype-desktop/src/config.rs:188–198` · `rules`|Снимок правил|1|1|—|настройки|Фиксированное число операций|
|R097|`crates/octotype-desktop/src/config.rs:199–208` · `set_rules`|Установка правил|1|1|—|восстановление|Фиксированное число операций|
|R098|`crates/octotype-desktop/src/config.rs:209–211` · `profile`|Код профиля по языку и режиму|1|1|—|урок|Фиксированное число операций|
|R099|`crates/octotype-desktop/src/config.rs:217–221` · `drop`|Удаление временного дерева|Z|Z|—|бенч|Нет обоснования для усложнения|
|R100|`crates/octotype-desktop/src/config.rs:223–228` · `isolate`|Изоляция каталогов|X|X|—|бенч|Нет обоснования для усложнения|
|R101|`crates/octotype-desktop/src/config.rs:231–252` · `migrate`|Перенос старых каталогов и базы|T+X|T+X|—|миграция|Нет обоснования для усложнения|
|R102|`crates/octotype-desktop/src/config.rs:255–283` · `legacy_config_keeps_rules_and_defaults_for_display_and_full_text`|Разбор старых настроек|X·logX|X|—|тест|Проверка вне рабочего цикла|
|R103|`crates/octotype-desktop/src/controls.rs:4–25` · `persist`|Сериализация настроек в фоне|X|X|—|изменение|Снимок и задание на каждую правку|
|R104|`crates/octotype-desktop/src/controls.rs:26–33` · `disk_config`|Отсечение приватных настроек|X|X|—|сохранение|Нет обоснования для усложнения|
|R105|`crates/octotype-desktop/src/controls.rs:34–61` · `update`|Применение правил и дизайна|X+M+A+H|X+M+A|—|настройка|Нет обоснования для усложнения|
|R106|`crates/octotype-desktop/src/controls.rs:62–202` · `rebuild`|Переподключение панелей|X+M+A|X+M+A|—|настройка|Пересоздание клавиатуры|
|R107|`crates/octotype-desktop/src/controls.rs:203–212` · `advance`|Продолжение после результата|1|1|—|переход|Фиксированное число операций|
|R108|`crates/octotype-desktop/src/history.rs:8–128` · `detail`|Отметки ошибок и график|N·logE+P|E+N|—|открытие|Двоичный поиск на каждый символ|
|R109|`crates/octotype-desktop/src/history.rs:130–198` · `show`|Список результатов и замыкания|logT+J·(logT+N)+X|J·N+X|—|страница|JSON всех строк остаётся в кнопках|
|R110|`crates/octotype-desktop/src/lesson.rs:8–18` · `corpus`|Поиск VTC|X+W|X|—|урок|Нет обоснования для усложнения|
|R111|`crates/octotype-desktop/src/lesson.rs:19–47` · `selector`|Seed и маска открытых букв|H+A²|X|—|урок|Повторный поиск позиции в алфавите|
|R112|`crates/octotype-desktop/src/lesson.rs:48–151` · `passage`|Перестановка банка 216 фраз|N|N|—|текст|Нет обоснования для усложнения|
|R113|`crates/octotype-desktop/src/lesson.rs:152–169` · `join_words`|Объединение слов|N|N|—|урок|Нет обоснования для усложнения|
|R114|`crates/octotype-desktop/src/lesson.rs:171–177` · `punctuate`|Пунктуация|N|N|—|урок|Нет обоснования для усложнения|
|R115|`crates/octotype-desktop/src/lesson.rs:179–257` · `create`|Генерация по режиму|B+N+H|N+H+K|—|урок|Нет обоснования для усложнения|
|R116|`crates/octotype-desktop/src/lesson.rs:263–273` · `unseen_banks`|Разделение банков|1|1|—|тест|Фиксированное число операций|
|R117|`crates/octotype-desktop/src/lesson.rs:275–300` · `generate_each_mode`|Два языка, все режимы|B+N|N+K|—|тест|Проверка вне рабочего цикла|
|R118|`crates/octotype-desktop/src/lesson.rs:304–329` · `reserve_limit_punctuation_and_unicode_spaces`|Резерв и пробелы|N|N|—|тест|Проверка вне рабочего цикла|
|R119|`crates/octotype-desktop/src/main.rs:27–32` · `now`|Unix время|1|1|—|граница|Фиксированное число операций|
|R120|`crates/octotype-desktop/src/main.rs:33–35` · `layout_mismatch`|Проверка раскладки|1|1|—|нажатие|Фиксированное число операций|
|R121|`crates/octotype-desktop/src/main.rs:37–42` · `latin_and_cyrillic`|Проверка RU/EN|1|1|—|тест|Фиксированное число операций|
|R122|`crates/octotype-desktop/src/main.rs:86–99` · `toggle_zen`|Скрытие панелей|A+H|1|—|F9|Нет обоснования для усложнения|
|R123|`crates/octotype-desktop/src/main.rs:100–190` · `refresh`|Метрики, прогресс, подсказка|A (H+A при P=0)|1|—|обновление|Обход кнопок|
|R124|`crates/octotype-desktop/src/main.rs:191–220` · `refresh_meters`|Индикаторы скорости и точности|1|1|—|обновление|Фиксированное число операций|
|R125|`crates/octotype-desktop/src/main.rs:221–223` · `micros`|Время от начала|1|1|—|сохранение|Фиксированное число операций|
|R126|`crates/octotype-desktop/src/main.rs:224–227` · `timed`|Лимит времени|1|1|—|проверка|Фиксированное число операций|
|R127|`crates/octotype-desktop/src/main.rs:228–232` · `active_config`|Конфигурация текущего упражнения|X|X|—|пакет|Нет обоснования для усложнения|
|R128|`crates/octotype-desktop/src/main.rs:233–237` · `complete`|Признак завершения|1|1|—|проверка|Фиксированное число операций|
|R129|`crates/octotype-desktop/src/main.rs:238–287` · `batch`|Сохранение итогов и контекста|D·logD+N+P|D+N+P|—|пакет|Нет обоснования для усложнения|
|R130|`crates/octotype-desktop/src/main.rs:288–311` · `flush`|Отправка с возвратом при перегрузке|D·logD+N+P|D+N+P|—|таймер|Нет обоснования для усложнения|
|R131|`crates/octotype-desktop/src/main.rs:312–390` · `schedule`|Координация UI и подбор слова|A+J·(H+Q)+N|K+N|—|idle|Подбор в GTK idle|
|R132|`crates/octotype-desktop/src/main.rs:391–393` · `next`|Переход к подготовке|B+H+N+D·logD+X+logT|N+K+H+D+X|—|переход|Нет обоснования для усложнения|
|R133|`crates/octotype-desktop/src/main.rs:394–530` · `prepare`|Фоновая подготовка и подтверждение записи|B+H+N+D·logD+X+logT|N+K+H+D+X|—|переход|При отказе подготовки требуется перезапуск|
|R134|`crates/octotype-desktop/src/main.rs:531–636` · `key`|Перевод GDK и передача в ядро|R·logR|R|9.530|событие|Не включает последующую отрисовку|
|R135|`crates/octotype-desktop/src/main.rs:638–956` · `run`|Инициализация окна, цикл GTK и закрытие|B+H+N+X·logX+logT|N+H+X|—|окно|Повторное декодирование|
|R136|`crates/octotype-desktop/src/main.rs:957–1007` · `main`|CLI или окно|B+H+N+X·logX+logT|N+H+X|—|процесс|Дополнительные соединения|
|R137|`crates/octotype-desktop/src/options.rs:5–121` · `controls`|Элементы настроек отображения|X+M|X+M|—|F2|Нет обоснования для усложнения|
|R138|`crates/octotype-desktop/src/palette.rs:246–248` · `parse`|Проверка непрозрачности|X|1|—|цвет|Нет обоснования для усложнения|
|R139|`crates/octotype-desktop/src/palette.rs:249–257` · `hex`|RGB в hex|1|1|—|цвет|Фиксированное число операций|
|R140|`crates/octotype-desktop/src/palette.rs:258–274` · `resolved`|Роли и legacy|I·logX+X|I|—|тема|Нет обоснования для усложнения|
|R141|`crates/octotype-desktop/src/palette.rs:275–288` · `stylesheet`|Подстановка цветов в CSS|S·logI|S|—|тема|Нет обоснования для усложнения|
|R142|`crates/octotype-desktop/src/palette.rs:289–299` · `apply`|Установка CSS и цветов текста|X+S·logI+I·logX|X+S+I|—|тема|Нет обоснования для усложнения|
|R143|`crates/octotype-desktop/src/palette.rs:300–309` · `theme`|Регистрация провайдера|X+S·logI+I·logX|X+S+I|—|окно|Нет обоснования для усложнения|
|R144|`crates/octotype-desktop/src/palette.rs:310–316` · `snapshot_colors`|Снимок цветов|I·logX+X|X+I|—|профиль|Нет обоснования для усложнения|
|R145|`crates/octotype-desktop/src/palette.rs:317–593` · `editor`|Создание редактора и копирование профиля|X+I·logX+Fₚ²|X+I|—|редактор|Коллизии имён вызывают вложенные проходы|
|R146|`crates/octotype-desktop/src/palette.rs:596–622` · `palettes_and_legacy_settings`|Проверка шаблона и legacy|I·S+X·logX|I+X|—|тест|Проверка вне рабочего цикла|
|R147|`crates/octotype-desktop/src/reset.rs:8–10` · `exact`|Проверка фразы подтверждения|X|1|—|ввод|Зависит от ограниченного окна|
|R148|`crates/octotype-desktop/src/reset.rs:11–80` · `dialog`|Сброс после подтверждения|X|X|—|диалог|Нет обоснования для усложнения|
|R149|`crates/octotype-desktop/src/reset.rs:82–94` · `confirmation_requires_exact_text`|Точность фразы|X|1|—|тест|Проверка вне рабочего цикла|
|R150|`crates/octotype-desktop/src/toolbar.rs:8–16` · `tool`|Оформление выбора|X|X|—|кнопка|Нет обоснования для усложнения|
|R151|`crates/octotype-desktop/src/toolbar.rs:17–30` · `action`|Подключение действия|1|1|—|кнопка|Фиксированное число операций|
|R152|`crates/octotype-desktop/src/toolbar.rs:31–55` · `icon`|Создание значка|X|X|—|кнопка|Нет обоснования для усложнения|
|R153|`crates/octotype-desktop/src/toolbar.rs:56–61` · `divider`|Разделитель|1|1|—|панель|Фиксированное число операций|
|R154|`crates/octotype-desktop/src/toolbar.rs:62–88` · `header`|Шапка и знак|X|X|—|окно|Нет обоснования для усложнения|
|R155|`crates/octotype-desktop/src/toolbar.rs:89–267` · `deck`|Панель режимов|X+M|X+M|—|окно|Нет обоснования для усложнения|
|R156|`crates/octotype-desktop/src/toolbar.rs:269–310` · `full`|Выбор частей речи|M|M|—|панель|Нет обоснования для усложнения|
|R157|`crates/octotype-desktop/src/ui.rs:4–8` · `label`|Метка с классом|X|X|—|виджет|Нет обоснования для усложнения|
|R158|`crates/octotype-desktop/src/ui.rs:9–13` · `set_changed`|Сравнение с текущей строкой|X|X|—|метка|Нет обоснования для усложнения|
|R159|`crates/octotype-desktop/src/ui.rs:14–16` · `button`|Кнопка с текстом|X|X|—|виджет|Нет обоснования для усложнения|
|R160|`crates/octotype-desktop/src/ui.rs:22–76` · `new`|Построение клавиатуры|A|A|—|окно|Нет обоснования для усложнения|
|R161|`crates/octotype-desktop/src/ui.rs:77–90` · `light`|Класс подсветки|A|1|—|обновление|Поиск двух кнопок по всем буквам|
|R162|`crates/octotype-desktop/src/ui.rs:92–97` · `weak`|Три слабых сочетания|H|1|—|подсказка|Три прохода, только сводка и начало|
|R163|`crates/octotype-desktop/src/ui.rs:98–130` · `modal`|Модальное окно с Escape|X|X|—|диалог|Нет обоснования для усложнения|
|R164|`crates/octotype-desktop/src/ui.rs:131–194` · `stats`|Графики, история и клавиши|A+H|A|—|F3|Нет обоснования для усложнения|
|R165|`crates/octotype-desktop/src/ui.rs:195–231` · `modes`|Названия режимов|1|1|—|подпись|Фиксированное число операций|
|R166|`crates/octotype-desktop/src/ui.rs:232–375` · `settings`|Форма настроек|X+N|X+N|—|F2|Нет обоснования для усложнения|
|R167|`crates/octotype-desktop/src/ui.rs:378–393` · `fade`|Затухание по часам GTK|1|1|—|переход|Фиксированное число операций|
|R168|`crates/octotype-desktop/src/ui.rs:395–400` · `revealer`|Настройка Revealer|1|1|—|панель|Фиксированное число операций|
|R169|`crates/octotype-storage/examples/measure.rs:10–24` · `measure`|Квантили серии|J·logJ|J|—|бенч|Нет обоснования для усложнения|
|R170|`crates/octotype-storage/examples/measure.rs:25–114` · `main`|Нагрузочные серии и база|J·(B+H+Q)+L+E·logE|L+E+H|—|бенч|Нет обоснования для усложнения|
|R171|`crates/octotype-storage/src/lib.rs:14–33` · `open`|WAL, схема, таймаут|1|1|—|соединение|Фиксированное число операций|
|R172|`crates/octotype-storage/src/lib.rs:34–56` · `load`|Загрузка навыков|logT+H|H|—|запуск|Нет обоснования для усложнения|
|R173|`crates/octotype-storage/src/lib.rs:57–73` · `reserve`|Резерв номера|logT|1|—|текст|Нет обоснования для усложнения|
|R174|`crates/octotype-storage/src/lib.rs:74–77` · `hash`|Хеш байтов|N|1|—|резерв|Нет обоснования для усложнения|
|R175|`crates/octotype-storage/src/lib.rs:78–90` · `cached`|Чтение и проверка резерва|logT+N|N|—|запуск|Нет обоснования для усложнения|
|R176|`crates/octotype-storage/src/lib.rs:96–110` · `resume`|Декодирование checkpoint|logT+N+P|N+P|—|запуск|Нет обоснования для усложнения|
|R177|`crates/octotype-storage/src/lib.rs:126–144` · `take`|Передача событий, навыков и маски|D·logD+N+P|D+N+P|—|пакет|Нет обоснования для усложнения|
|R178|`crates/octotype-storage/src/lib.rs:146–248` · `write`|Атомарная запись и агрегаты|(D+E+1)·logT+N+P|N+P|346.290|пакет|Нет обоснования для усложнения|
|R179|`crates/octotype-storage/src/lib.rs:249–251` · `prune`|Удаление старых событий|T·logT+E·logT|T|—|закрытие|Просмотр старых сессий даже без событий|
|R180|`crates/octotype-storage/src/lib.rs:253–265` · `reset_statistics`|Очистка статистики в транзакции|T·logT|T|—|сброс|Нет обоснования для усложнения|
|R181|`crates/octotype-storage/src/lib.rs:272–276` · `send`|Отправка из фоновой задачи|1|1|—|переход|Фиксированное число операций|
|R182|`crates/octotype-storage/src/lib.rs:278–284` · `reset`|Барьер очереди и очистка|T·logT|T|—|сброс|Нет обоснования для усложнения|
|R183|`crates/octotype-storage/src/lib.rs:291–293` · `start`|Старт без сессии|1|1|—|тест|Фиксированное число операций|
|R184|`crates/octotype-storage/src/lib.rs:294–314` · `continuing`|Создание очереди и потока|1|1|—|окно|Фиксированное число операций|
|R185|`crates/octotype-storage/src/lib.rs:315–317` · `sender`|Копирование отправителя|1|1|—|подготовка|Фиксированное число операций|
|R186|`crates/octotype-storage/src/lib.rs:318–324` · `send`|Неблокирующая отправка|1|1|—|автосохранение|Фиксированное число операций|
|R187|`crates/octotype-storage/src/lib.rs:325–330` · `close`|Ожидание потока|T+E·logT|T|—|закрытие|Ждёт writer и prune|
|R188|`crates/octotype-storage/src/lib.rs:340–363` · `stats`|Дни и последние сессии|logT+V|1|—|F3|Нет обоснования для усложнения|
|R189|`crates/octotype-storage/src/lib.rs:364–367` · `backup`|VACUUM INTO|T|T|—|CLI|Нет обоснования для усложнения|
|R190|`crates/octotype-storage/src/lib.rs:368–391` · `export`|Построчная выгрузка показателей CSV|T|1|—|CLI|Нет обоснования для усложнения|
|R191|`crates/octotype-storage/src/lib.rs:393–395` · `drain`|Обязательная отправка|1|1|—|граница|Фиксированное число операций|
|R192|`crates/octotype-storage/src/lib.rs:396–398` · `failed`|Проверка живости|1|1|—|пакет|Фиксированное число операций|
|R193|`crates/octotype-storage/src/lib.rs:401–435` · `backpressure`|Полный канал и возврат|1|1|—|тест|Фиксированное число операций|
|R194|`crates/octotype-storage/src/lib.rs:437–440` · `copy_legacy`|Копирование прежней базы|T|T|—|миграция|Нет обоснования для усложнения|
|R195|`crates/octotype-storage/src/runs.rs:23–36` · `capture`|Снимок ошибок и динамики|N+P|N+P|—|завершение|Нет обоснования для усложнения|
|R196|`crates/octotype-storage/src/runs.rs:37–53` · `insert`|Вставка подробностей|N+P+logT|N+P|—|запись|Нет обоснования для усложнения|
|R197|`crates/octotype-storage/src/runs.rs:38–41` · `json`|Кодирование JSON|N|N|—|поле|Нет обоснования для усложнения|
|R198|`crates/octotype-storage/src/runs.rs:67–96` · `runs`|Чтение 30 результатов с JSON|logT+J·logT+J·N|J·N|—|страница|Полный API полезен для экспорта данных|
|R199|`crates/octotype-storage/tests/storage.rs:8–64` · `restart_and_prune`|Записи, кэш и очистка|J·logJ|J|—|тест|Проверка вне рабочего цикла|
|R200|`crates/octotype-storage/tests/storage.rs:67–143` · `migrate_resume_and_finish_once`|Миграция и однократный итог|N+P|N+P|—|тест|Проверка вне рабочего цикла|
|R201|`crates/octotype-storage/tests/storage.rs:146–166` · `corrupt_checkpoint_does_not_replace_skills`|Повреждённое состояние|N+P|N+P|—|тест|Проверка вне рабочего цикла|
|R202|`crates/octotype-storage/tests/storage.rs:169–198` · `successive_autosaves_replace_mask_and_preserve_bin_bytes`|Замена маски при сохранении|N+P|N+P|—|тест|Проверка вне рабочего цикла|
|R203|`crates/octotype-storage/tests/storage.rs:201–234` · `history_keeps_unicode_positions_and_respects_private_text`|Приватность текста и Unicode|N+P|N+P|—|тест|Проверка вне рабочего цикла|
|R204|`crates/octotype-storage/tests/storage.rs:237–302` · `reset_is_atomic_behind_queued_writes_and_preserves_settings`|Атомарный сброс и очередь|T·logT|T|—|тест|Проверка вне рабочего цикла|
|R205|`crates/octotype-storage/tests/storage.rs:305–353` · `v2_history_remains_readable_with_v3_and_new_full_text_parameters`|Совместимость версий истории|N+logT|N|—|тест|Проверка вне рабочего цикла|
|R206|`tools/corpus-compiler/src/main.rs:2–14` · `main`|Компиляция и атомарная публикация|C|L|—|сборка|Нет обоснования для усложнения|
|R207|`crates/octotype-core/src/adaptive.rs:52–137` · `pick_focused`|Индекс грамм и случайные окна|logG+K|K|—|слово|Нет обоснования для усложнения|
|R208|`crates/octotype-core/src/adaptive.rs:52–137` · `pick_focused`|Сортировка и дедупликация|K·logK|K|—|слово|Нет обоснования для усложнения|
|R209|`crates/octotype-core/src/adaptive.rs:52–137` · `pick_focused`|Суммы рейтинга по граммам|K·W|1|—|слово|Нет обоснования для усложнения|
|R210|`crates/octotype-core/src/adaptive.rs:52–137` · `pick_focused`|Новизна, маска, top-4|K|1|—|слово|Нет обоснования для усложнения|
|R211|`crates/octotype-core/src/corpus.rs:20–101` · `compile`|Инвертированные списки|L·logG|L|—|сборка|Нет обоснования для усложнения|
|R212|`crates/octotype-core/src/corpus.rs:20–101` · `compile`|Маска символов|L+A|1|—|сборка|Нет обоснования для усложнения|
|R213|`crates/octotype-core/src/corpus.rs:20–101` · `compile`|Логарифмы частот|L·logG|1|—|сборка|Нет обоснования для усложнения|
|R214|`crates/octotype-core/src/typing.rs:235–345` · `input`|Удержание и отпускание|1|1|—|событие|Фиксированное число операций|
|R215|`crates/octotype-core/src/typing.rs:235–345` · `input`|Откат и учёт исправления|1|1|—|Backspace|Фиксированное число операций|
|R216|`crates/octotype-core/src/typing.rs:235–345` · `input`|Первая попытка и ритм|R·logR|R|—|ввод|Зависит от ограниченного окна|
|R217|`crates/octotype-core/src/typing.rs:235–345` · `input`|Динамика скорости|1|1|—|секунда|Фиксированное число операций|
|R218|`crates/octotype-desktop/src/area.rs:28–87` · `new`|Выделение текущего предложения|N|N|—|задание|Поиск по всему заданию|
|R219|`crates/octotype-desktop/src/area.rs:28–87` · `new`|Координаты и кластеры|F|N|—|перерасчёт|Случайный доступ к каждому глифу|
|R220|`crates/octotype-desktop/src/area.rs:283–479` · `snapshot`|Номера строк Code|Rₛ+Vₜ|Vₜ|—|кадр|Линейный пропуск|
|R221|`crates/octotype-desktop/src/area.rs:283–479` · `snapshot`|Цветные группы|logN+Vₜ+U|U|—|кадр|Зависит от ограниченного окна|
|R222|`crates/octotype-desktop/src/area.rs:283–479` · `snapshot`|Жизненный цикл callback|1|1|—|анимация|Риск продолжающихся тиков|
|R223|`crates/octotype-desktop/src/area.rs:484–511` · `configure`|Смена видимости каретки|1|1|—|530мс|Фиксированное число операций|
|R224|`crates/octotype-desktop/src/benchmark.rs:2–76` · `schedule`|Сортировка квантилей на синтетических событиях|N·logN|N|—|тест|Проверка вне рабочего цикла|
|R225|`crates/octotype-desktop/src/controls.rs:4–25` · `persist`|Очередь версий настроек|J·X|J·X|—|серия|Число задач растёт вместе с серией|
|R226|`crates/octotype-desktop/src/controls.rs:62–202` · `rebuild`|Виртуальная клавиатура|A|A|—|перестройка|Перестройка той же раскладки|
|R227|`crates/octotype-desktop/src/controls.rs:62–202` · `rebuild`|Загрузка статистики|X+logT+V+A+H|X+A|—|F3|Нет обоснования для усложнения|
|R228|`crates/octotype-desktop/src/controls.rs:62–202` · `rebuild`|Сборка формы|M+X+N|X+M+N|—|F2|Нет обоснования для усложнения|
|R229|`crates/octotype-desktop/src/controls.rs:62–202` · `rebuild`|Редактор|X+I·logX|X+I|—|F4|Нет обоснования для усложнения|
|R230|`crates/octotype-desktop/src/history.rs:8–128` · `detail`|Подсветка ошибочных позиций|N·logE|E|—|забег|По паре атрибутов на ошибку|
|R231|`crates/octotype-desktop/src/history.rs:8–128` · `detail`|Блоки графика скорости|P|1|—|забег|Нет обоснования для усложнения|
|R232|`crates/octotype-desktop/src/history.rs:130–198` · `show`|Выборка списка F6|logT+J·(logT+N)|J·N|2045.706|страница|Лишняя выборка текста и JSON|
|R233|`crates/octotype-desktop/src/history.rs:130–198` · `show`|Получение данных выбранной записи после загрузки страницы|1|1|—|выбор|Заранее прочитаны все данные|
|R234|`crates/octotype-desktop/src/lesson.rs:19–47` · `selector`|Позиции букв начальной маски|A²|1|—|обучение|Линейный поиск внутри цикла|
|R235|`crates/octotype-desktop/src/main.rs:238–287` · `batch`|Параметры и приватность текста|N+P|N+P|—|завершение|Нет обоснования для усложнения|
|R236|`crates/octotype-desktop/src/main.rs:288–311` · `flush`|Возврат изменений при заполнении канала|D|D|—|перегрузка|Нет обоснования для усложнения|
|R237|`crates/octotype-desktop/src/main.rs:312–390` · `schedule`|Пополнение резерва|J·(H+Q)+N|K+N|—|слово|H на слово|
|R238|`crates/octotype-desktop/src/main.rs:312–390` · `schedule`|Отложенное сохранение|D·logD+N+P|D+N+P|—|200мс|Нет обоснования для усложнения|
|R239|`crates/octotype-desktop/src/main.rs:394–530` · `prepare`|Передача модели и ожидание подтверждения|B+H+N+logT|N+H+K|—|урок|Нет обоснования для усложнения|
|R240|`crates/octotype-desktop/src/main.rs:531–636` · `key`|Проверка лимита до вызова refresh|1|1|—|100мс|Фиксированное число операций|
|R241|`crates/octotype-desktop/src/main.rs:638–956` · `run`|Фокус поля|1|1|—|клик|Фиксированное число операций|
|R242|`crates/octotype-desktop/src/main.rs:638–956` · `run`|Компактная панель|1|1|—|размер|Фиксированное число операций|
|R243|`crates/octotype-desktop/src/main.rs:638–956` · `run`|Диспетчер сочетаний до передачи команде|1|1|—|клавиша|Фиксированное число операций|
|R244|`crates/octotype-desktop/src/main.rs:638–956` · `run`|Сброс удержаний|1|1|—|деактивация|Фиксированное число операций|
|R245|`crates/octotype-desktop/src/main.rs:638–956` · `run`|Завершение MainLoop|1|1|—|закрытие|Фиксированное число операций|
|R246|`crates/octotype-desktop/src/main.rs:957–1007` · `main`|Выбор профиля и декодирование продолжения|logT+N+P+X|N+P+X|—|запуск|До трёх декодирований|
|R247|`crates/octotype-desktop/src/options.rs:5–121` · `controls`|Скопировать изменения курсора и передать форме|X|X|—|изменение|Нет обоснования для усложнения|
|R248|`crates/octotype-desktop/src/palette.rs:317–593` · `editor`|Перенос цвета в поле|1|1|—|цвет|Фиксированное число операций|
|R249|`crates/octotype-desktop/src/palette.rs:317–593` · `editor`|Предпросмотр корректного HEX|X+S·logI+I·logX|X+S|—|ввод|Зависит от ограниченного окна|
|R250|`crates/octotype-desktop/src/palette.rs:317–593` · `editor`|Заполнение полей с защитой от повторного сигнала|I·logX+X+S·logI|X+S|—|пресет|Нет обоснования для усложнения|
|R251|`crates/octotype-desktop/src/palette.rs:317–593` · `editor`|Поиск свободного суффикса|Fₚ²|1|—|копия|Повтор линейного поиска|
|R252|`crates/octotype-desktop/src/palette.rs:317–593` · `editor`|Проверка уникальности и принятие профиля|X|X|—|сохранение|Нет обоснования для усложнения|
|R253|`crates/octotype-desktop/src/reset.rs:11–80` · `dialog`|Разблокировка кнопки удаления|X|X|—|подтверждение|Нет обоснования для усложнения|
|R254|`crates/octotype-desktop/src/toolbar.rs:17–30` · `action`|Клонирование настроек перед изменением|X|X|—|нажатие|Нет обоснования для усложнения|
|R255|`crates/octotype-desktop/src/toolbar.rs:31–55` · `icon`|Столбики иконки|1|1|—|кадр|Фиксированное число операций|
|R256|`crates/octotype-desktop/src/toolbar.rs:89–267` · `deck`|Выбор произвольного лимита|X|X|—|Custom|Нет обоснования для усложнения|
|R257|`crates/octotype-desktop/src/ui.rs:98–130` · `modal`|Закрытие окна|1|1|—|Escape|Фиксированное число операций|
|R258|`crates/octotype-desktop/src/ui.rs:131–194` · `stats`|Нормализация истории|J|J|—|F3|Нет обоснования для усложнения|
|R259|`crates/octotype-desktop/src/ui.rs:232–375` · `settings`|Проверка и передача текста|X+N|X+N|—|сохранение|Нет обоснования для усложнения|
|R260|`crates/octotype-storage/src/lib.rs:146–248` · `write`|События с индексом|E·logT|1|—|пакет|Нет обоснования для усложнения|
|R261|`crates/octotype-storage/src/lib.rs:146–248` · `write`|Обновление навыков|D·logT|1|—|пакет|Нет обоснования для усложнения|
|R262|`crates/octotype-storage/src/lib.rs:146–248` · `write`|Кодирование checkpoint|N+P|N+P|—|пакет|Нет обоснования для усложнения|
|R263|`crates/octotype-storage/src/lib.rs:146–248` · `write`|UPSERT по дням|logT|1|—|завершение|Нет обоснования для усложнения|
|R264|`crates/octotype-storage/src/lib.rs:294–314` · `continuing`|Цикл писателя без внепланового сброса|J·((D+E+1)·logT+N+P)+T·logT|N+P+T|—|процесс|Нет обоснования для усложнения|
|R265|`crates/octotype-storage/src/lib.rs:340–363` · `stats`|Агрегаты за период|logT+V|1|—|F3|Нет обоснования для усложнения|
|R266|`crates/octotype-storage/src/lib.rs:340–363` · `stats`|Последние сессии и бины|logT+J·logT|1|—|F3|Нет обоснования для усложнения|
|R267|`crates/octotype-storage/src/schema.sql`|Базовые таблицы и индексы|1|1|—|DDL|Фиксированное число операций|
|R268|`crates/octotype-storage/src/resume.sql`|Слот продолжения|1|1|—|DDL|Фиксированное число операций|
|R269|`crates/octotype-storage/src/runs.sql`|Частичный индекс и детали|T·logT|T|—|миграция|Нет обоснования для усложнения|
|R270|`crates/octotype-desktop/src/theme.css`|Стили GTK|S|S|—|тема|Нет обоснования для усложнения|
|R271|`setup.sh`|Окружение и корпуса|C|L|—|установка|Нет обоснования для усложнения|
|R272|`build.sh`|Выбор release|1|1|—|сборка|Фиксированное число операций|
|R273|`install.sh`|Установка в профиль пользователя|L|L|—|установка|Нет обоснования для усложнения|
|R274|`run.sh`|Рендерер и exec|1|1|—|запуск|Фиксированное число операций|
|R275|`profile.sh`|Выбор профилировщика|1|1|—|профиль|Фиксированное число операций|
|R276|`benchmark.sh`|Сортировка результатов|J·logJ|J|—|замер|Нет обоснования для усложнения|
|R277|`tests/x11.sh`|Набор, перезапуск, диалоги|1|1|—|тест|Фиксированное число операций|
|R278|`tests/profiles.sh`|Жизненный цикл профилей|1|1|—|тест|Фиксированное число операций|
|R279|`tests/runs.sh`|Миграция, история и таймер|1|1|—|тест|Фиксированное число операций|
|R280|`tests/features.sh`|Полный текст, маска и сброс|1|1|—|тест|Фиксированное число операций|
|R281|`tests/scroll.sh`|Режимы прокрутки|1|1|—|тест|Фиксированное число операций|
