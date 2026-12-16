# A. Реестр до оптимизации

Снимок 0.2.0. Нумерация A001–A140 соответствует всем определениям функций и методов Rust по порядку файлов и строк. A141–A188 уточняют внутренние операции, в том числе обработчики. A189–A197 охватывают SQL, CSS и сценарии. Эти уровни вложены, складывать длительности нельзя. [Каждый файл и граф зависимостей](files.md) · [циклы, вызовы, макросы и замыкания](before-ops.md) · [изменения](comparison.md).

## Обозначения

В обоих столбцах стоимости подразумевается O(выражение). Память учитывает результат, рабочее место и удерживаемые буферы текущего вызова. Расходы внешних процессов, страницы ОС, дисковый объём индекса и регистрация GTK учитываются отдельно. Логарифмы отсечены снизу единицей. Входы — корректные, включая допустимые пустые коллекции.

- N — длина текста задания, запаса, строки или соответствующего поля, P — длина введённого префикса, W — длина слова или окна, A — размер алфавита, R — длина окна ритма. В UTF-8 на Unicode scalar приходится 1–4 байта. Номера позиций — scalar, индексы Pango — байты. W ≤ 64 для VTC, длина суффикса до 3, A ≤ 33, R ≤ 31. Для настоящего приложения время обработки одного знака по N амортизированно O(1).
- H — вместимость хеш-таблицы навыков, D — длина списка изменённых ключей до дедупликации, E — количество событий в пакете, тесте или выборке удаления. T — объём таблицы или базы в строках фиксированного размера, для копии — в страницах. V — дни профиля, Z — элементы временного дерева. Для T переменные поля и стоимость JSON отражены отдельно. Ожидание диска или канала не ограничено асимптотикой CPU. Обновления WAL иногда оплачивают checkpoint журнала.
- L — суммарная длина входного словаря с учётом строк и индекса, G — число разных грамм, Y — число проверенных элементов списка попаданий, K — фактический пул до дедупликации, максимум 288. J — число повторов ближайшего цикла верхнего уровня, в B это число слов блока. M — кнопки. X — длина конфигурации, пути или подписи, I — число ролей (26), S — байты CSS. Для путей и строковых ключей учтена обычная длина системных имён. Формула для TOML — оценка плоского конфига со словарём, а не произвольного парсера.
- Q = logG + K·logK + K·W для одного ранжирования с фиксированными 24 недавними словами и top-4. Если нет фокуса, пропадает logG. Некорректный индекс может добавить Y. B до = J·(H + Q) + N, после = H + J·Q + N. C до = L·(A + logG), после = L·logG + A для компиляции. При фиксированном A обе оценки C одного порядка.
- U — видимые группы подсветки, Vₜ — знаки от первой потенциально видимой строки до курсора. F — формирование Pango layout плюс N вызовов index_to_pos, консервативно до квадратичной работы при линейном поиске внутри Pango. Гарантий Big O от библиотеки нет. Для append_layout принята верхняя оценка O(N) по числу глифов. При попадании в кэш узел добавляется за O(1) плюс обход графа и растрирование отдельно. Для A059 и A152 после указан тёплый snapshot. Первая уникальная краска добавляет O(N) времени и памяти, всего до трёх слоёв на одну геометрию. Память кэша O(N) в обеих версиях. Худший случай Vₜ = P. Неравномерность Unicode, шрифтов и размеров окна может существенно менять константы.

## Сценарии

Если объём работы не зависит от значений, оценки совпадают для лучшего, типичного и худшего случаев при фиксированных размерах. Следующие правила уточняют строки реестра.

- Ранний возврат при неверной границе, пустом источнике, повторе, release или отключённой функции занимает O(1), если не указано чтение входа до проверки. Линейный поиск и проверка до первого несовпадения дают O(1), O(n), O(n) в лучшем, равномерном и худшем случае, n — длина соответствующей коллекции. Для бинарного поиска с равенством это 1, logG, logG. partition_point всегда логарифмический. max, суммы, хеш и сериализация читают весь свой вход. Фильтры и ленивые итераторы учитываются по потреблённым элементам.
- Для HashMap и HashSet указана ожидаемая амортизированная стоимость, включая вставки. Один поиск в худшем случае просматривает H ячеек (или все слова для seen). Рост и перехеширование также линейны. При патологических коллизиях нужно умножить число обращений на размер таблицы, в том числе для Q, загрузки и D. Сканирование skills идёт по capacity даже при малом len. Для BTreeMap и индексов SQLite принята логарифмическая навигация, диапазон дополнительно платит за каждую строку. Модельный best для ключа в корне — O(1). Внешние блокировки и промахи страниц оцениваются временем, не числом сравнений.
- Добавление в Vec, VecDeque и String за O(1) на элемент амортизировано. Худшее одиночное расширение копирует занятый буфер. Нестабильная сортировка для n элементов имеет верхнюю оценку O(n log n), на упорядоченных и одинаковых данных возможен линейный проход. Сортировки четырёх и 31 элементов ограничены. В input удержания индексируются напрямую. Для автосохранения полная цель всё ещё копируется раз в пакет, её стоимость не приписана клавише.
- Для run и main показана основная инициализация при обычном запуске без ожидания пользователя, перечисленные callbacks оплачиваются по фактическим вызовам, отдельно возможны компиляция fallback, запрос, закрытие, очистка и перезапуск. Для тестов с фиксированными примерами O(1) означает фиксированный вход. Для оболочки не учитывается внутреннее устройство компилятора. Нет неограниченной собственной рекурсии Rust. Рекурсивный CTE в нагрузочном тесте порождает E строк через UNION ALL.

## Сопоставление с измерениями

Мкс, «—» — изолированный замер отсутствует. A001 — центральная оценка Criterion блока из 14 слов на пустой модели. A005 и A006 — штатные медианы выбора одного и 14 слов при 12 тысячах слов. A007, A027, A046 — медианы дополнительных серий с максимальным размером (24 тысячи знаков цели для снимка). A013 — открытие и снятие mmap на прогретом файле. A026 — один вызов learn, A051 — пара press/release. A059 — тело snapshot без первого кадра. A088 — press с разнесённой подачей. Обе последние строки взяты из первой серии на 300 словах. A125 — пакет 100 событий с завершением, без JSON. Формулы сравнивают эти же условия. Отдельно в сводке приведены чередующиеся прогоны, чтобы показать чувствительность результатов.


| ID | Файл, строка и функция | Назначение | Время O | Память O | До, мкс | Частота | Ограничение или свойство |
|---|---|---|---|---|---:|---|---|
| A001 | `crates/vektortype-core/benches/selection.rs:3` · `bench` | Criterion на малом RU | J·B | N+K | 160.67 | бенч | пустая модель |
| A002 | `crates/vektortype-core/src/adaptive.rs:7` · `default` | Восемь весов | 1 | 1 | — | селектор | константы |
| A003 | `crates/vektortype-core/src/adaptive.rs:22` · `new` | Инициализация выбора | 1 | 1 | — | урок | кольцо 24 |
| A004 | `crates/vektortype-core/src/adaptive.rs:34` · `random` | Шаг LCG | 1 | 1 | — | кандидат | не криптография |
| A005 | `crates/vektortype-core/src/adaptive.rs:38` · `pick` | Рейтинг и выбор top-4 | H+Q | K | 139.528 | слово | дважды ищет недавность, создаёт пул, сканирует модель |
| A006 | `crates/vektortype-core/src/adaptive.rs:134` · `block` | Набор слов в строку | B | N+K | 2230.83 | урок | повтор фокуса для неизменной модели |
| A007 | `crates/vektortype-core/src/corpus.rs:20` · `compile` | Сборка VTC и индекса | C | L | 33730.696 | подготовка | повтор проходов, дерево, алфавит |
| A008 | `crates/vektortype-core/src/corpus.rs:52` · `put` | Запись u32 LE | 1 | 1 | — | поле | размер проверяется в конце |
| A009 | `crates/vektortype-core/src/corpus.rs:108` · `read` | Чтение u32 LE | 1 | 1 | — | поле | опирается на размеры таблиц |
| A010 | `crates/vektortype-core/src/corpus.rs:112` · `bytes` | Заимствование mmap или Vec | 1 | 1 | — | доступ | без копии |
| A011 | `crates/vektortype-core/src/corpus.rs:118` · `parse` | Заголовок и размеры VTC | 1 | 1 | — | открытие | строки проверяются лениво |
| A012 | `crates/vektortype-core/src/corpus.rs:139` · `builtin` | Компиляция встроенного списка | C | L | — | отказ | повтор при смене занятия |
| A013 | `crates/vektortype-core/src/corpus.rs:147` · `open` | Файловое отображение | 1 | 1 | 10.32 | урок | виртуальный диапазон L и page faults по спросу |
| A014 | `crates/vektortype-core/src/corpus.rs:154` · `size` | Размер словаря | 1 | 1 | — | выбор | поле |
| A015 | `crates/vektortype-core/src/corpus.rs:157` · `word` | Проверка UTF-8 и кодов | W | 1 | — | кандидат | повтор, обязательная защита |
| A016 | `crates/vektortype-core/src/corpus.rs:185` · `matching` | Поиск и ленивое чтение списка | logG+Y | 1 | — | фокус | возможен длинный повреждённый список |
| A017 | `crates/vektortype-core/src/corpus.rs:211` · `bounds` | Повреждения заголовка | 1 | 1 | — | тест | фиксированный пример |
| A018 | `crates/vektortype-core/src/corpus.rs:227` · `expanded_vocabularies_are_unique_and_indexed` | Полные словари, индекс, лимит | C+W·Y+B | L+N | — | тест | выборка позиций |
| A019 | `crates/vektortype-core/src/learner.rs:13` · `risk` | Сглаженный риск | 1 | 1 | — | грамма | дробь |
| A020 | `crates/vektortype-core/src/learner.rs:16` · `confidence` | Уверенность | 1 | 1 | — | грамма | дробь |
| A021 | `crates/vektortype-core/src/learner.rs:19` · `retention` | Забывание | 1 | 1 | — | грамма | exp при наличии истории |
| A022 | `crates/vektortype-core/src/learner.rs:26` · `deficit` | Дефицит | 1 | 1 | — | грамма | sqrt и деления |
| A023 | `crates/vektortype-core/src/learner.rs:40` · `right` | Определение руки | A | 1 | — | буква | два линейных поиска |
| A024 | `crates/vektortype-core/src/learner.rs:51` · `gram` | Упаковка суффикса | W | 1 | — | контекст | реально 2–3 знака |
| A025 | `crates/vektortype-core/src/learner.rs:62` · `observe` | Обновление EWMA и счётчиков | 1 | 1 | — | навык | вставка, рост и повторы dirty |
| A026 | `crates/vektortype-core/src/learner.rs:78` · `learn` | Обучение и позиция | A | 1 | 0.206 | ввод | фиксировано до шести навыков плюс Shift |
| A027 | `crates/vektortype-core/src/learner.rs:109` · `weakest` | Поиск максимального дефицита | H | 1 | 88.596 | фокус | пересчёт победителя |
| A028 | `crates/vektortype-core/src/learner.rs:121` · `changes` | Сортировка и дедупликация | D·logD | D | — | пакет | дубликаты до flush |
| A029 | `crates/vektortype-core/src/learner.rs:131` · `posterior_and_decay` | Проверка риска и памяти | 1 | 1 | — | тест | постоянная выборка |
| A030 | `crates/vektortype-core/src/lib.rs:8` · `alphabet` | Выбор алфавита | 1 | 1 | — | язык | статическая ссылка |
| A031 | `crates/vektortype-core/src/lib.rs:11` · `code` | Кодирование ё и ASCII | 1 | 1 | — | знак | вне RU/EN код 0 |
| A032 | `crates/vektortype-core/src/lib.rs:21` · `decode` | Восстановление строки | 1 | 1 | — | подсказка | до 4 байт кода |
| A033 | `crates/vektortype-core/src/lib.rs:32` · `grams` | Окна длины 1–3 | W | 1 | — | слово | ленивы, нет промежуточного Vec |
| A034 | `crates/vektortype-core/src/typing.rs:39` · `ratio` | Деление с защитой нуля | 1 | 1 | — | метрика | скаляры |
| A035 | `crates/vektortype-core/src/typing.rs:43` · `cpm` | Верные знаки в минуту | 1 | 1 | — | метрика | накопительные данные |
| A036 | `crates/vektortype-core/src/typing.rs:50` · `net` | Чистая скорость | 1 | 1 | — | метрика | CPM / 5 |
| A037 | `crates/vektortype-core/src/typing.rs:53` · `gross` | Валовая скорость | 1 | 1 | — | метрика | без обхода |
| A038 | `crates/vektortype-core/src/typing.rs:60` · `first_pass` | Точность первой попытки | 1 | 1 | — | метрика | без обхода |
| A039 | `crates/vektortype-core/src/typing.rs:63` · `accuracy` | Итоговая точность | 1 | 1 | — | метрика | без обхода |
| A040 | `crates/vektortype-core/src/typing.rs:66` · `corrections` | Доля исправлений | 1 | 1 | — | метрика | без обхода |
| A041 | `crates/vektortype-core/src/typing.rs:69` · `kspc` | Нажатий на знак | 1 | 1 | — | метрика | без обхода |
| A042 | `crates/vektortype-core/src/typing.rs:72` · `safe` | Условия безопасности | 1 | 1 | — | адаптация | короткое замыкание |
| A043 | `crates/vektortype-core/src/typing.rs:87` · `accept` | Фильтр MAD, ритм и усталость | R·logR | R | — | интервал | две сортировки 31 числа |
| A044 | `crates/vektortype-core/src/typing.rs:132` · `valid` | Контроль маски и границ | N+P | 1 | — | восстановление | линейный проход нужен для проверки |
| A045 | `crates/vektortype-core/src/typing.rs:165` · `new` | Подготовка char и буферов | N+H | N+H | — | урок | reserve может расширить таблицу |
| A046 | `crates/vektortype-core/src/typing.rs:187` · `checkpoint` | Снимок для продолжения | N+P | N+P | 47.831 | сохранение | повторная упаковка цели, маска с начала |
| A047 | `crates/vektortype-core/src/typing.rs:203` · `restore` | Возобновление и маркер ошибки | N+H | N+H | — | запуск | исходные ошибки не раскрываются |
| A048 | `crates/vektortype-core/src/typing.rs:214` · `elapsed_at` | Время с переносом | 1 | 1 | — | таймер | монотонные часы |
| A049 | `crates/vektortype-core/src/typing.rs:217` · `blur` | Сброс удержаний | 1 | 1 | — | фокус | фиксированный массив 512 |
| A050 | `crates/vektortype-core/src/typing.rs:223` · `complete` | Конец блока | 1 | 1 | — | событие | проверка позиции |
| A051 | `crates/vektortype-core/src/typing.rs:226` · `input` | Ввод, отмена, события и обучение | A+R·logR | R | 0.367 | событие | амортизация, несколько ранних выходов |
| A052 | `crates/vektortype-core/tests/practice.rs:2` · `press` | Имитация press и release | A+R·logR | R | — | тест | вызывает ядро |
| A053 | `crates/vektortype-core/tests/practice.rs:20` · `corrections` | Проверка формул и исправлений | 1 | 1 | — | тест | фиксированный сценарий |
| A054 | `crates/vektortype-core/tests/practice.rs:36` · `repeat_overlap_and_blur` | Повторы и потеря фокуса | 1 | 1 | — | тест | фиксированный сценарий |
| A055 | `crates/vektortype-core/tests/practice.rs:54` · `indexed_drill` | Индекс и микродрилл | C+Q | L | — | тест | встроенный корпус |
| A056 | `crates/vektortype-core/tests/practice.rs:69` · `long_session` | Длинная тренировка | N | N | — | тест | пакеты по 100, фикс. навыки |
| A057 | `crates/vektortype-core/tests/practice.rs:85` · `deterministic_selection` | Повторяемость выбора | C+B | L+N | — | тест | одинаковый seed |
| A058 | `crates/vektortype-core/tests/practice.rs:100` · `first_error_survives_retries` | Первая ошибка и удержание | 1 | 1 | — | тест | фиксированный сценарий |
| A059 | `crates/vektortype-desktop/src/area.rs:41` · `snapshot` | Базовый текст, группы и каретка | P+(U+1)·N | (U+1)·N | 2543.8975 | кадр | повтор layout, проход всего префикса, холодный +F |
| A060 | `crates/vektortype-desktop/src/area.rs:150` · `extend` | Дополнение цели и accessible | N | N | — | таймер | полная строка и сброс геометрии |
| A061 | `crates/vektortype-desktop/src/area.rs:161` · `set` | Установка сессии и accessible | N | N | — | урок | повторная конвертация |
| A062 | `crates/vektortype-desktop/src/config.rs:29` · `default` | Стандартные настройки | 1 | 1 | — | запуск | один шрифт |
| A063 | `crates/vektortype-desktop/src/config.rs:54` · `dir` | Разрешение каталога XDG | X | X | — | путь | HOME обязателен |
| A064 | `crates/vektortype-desktop/src/config.rs:73` · `load` | Создание каталогов и TOML | X·logX | X | — | запуск | синхронно, сортированная карта |
| A065 | `crates/vektortype-desktop/src/config.rs:91` · `save` | Запись временного TOML и rename | X | X | — | изменение | I/O без fsync |
| A066 | `crates/vektortype-desktop/src/config.rs:98` · `t` | Локализация | 1 | 1 | — | подпись | ссылка |
| A067 | `crates/vektortype-desktop/src/config.rs:101` · `timed` | Проверка секунд | 1 | 1 | — | событие | скаляры |
| A068 | `crates/vektortype-desktop/src/config.rs:104` · `same_lesson` | Сравнение параметров | 1 | 1 | — | перезапуск | кортеж |
| A069 | `crates/vektortype-desktop/src/config.rs:121` · `profile` | Изоляция профиля | 1 | 1 | — | запрос | бит режима |
| A070 | `crates/vektortype-desktop/src/config.rs:129` · `drop` | Удаление временного дерева | Z | Z | — | бенч | Z файлов, оценка сверху |
| A071 | `crates/vektortype-desktop/src/config.rs:135` · `isolate` | Изоляция каталогов | X | X | — | бенч | OnceLock на процесс |
| A072 | `crates/vektortype-desktop/src/lesson.rs:8` · `corpus` | Поиск VTC | W | 1 | — | урок | при отказе +C и L |
| A073 | `crates/vektortype-desktop/src/lesson.rs:15` · `selector` | Seed, порог открытия букв | H+A² | 1 | — | урок | полный обход, при отказе +C и L |
| A074 | `crates/vektortype-desktop/src/lesson.rs:44` · `passage` | Перестановка банка 216 фраз | 1 | 1 | — | текст | жёсткая граница |
| A075 | `crates/vektortype-desktop/src/lesson.rs:148` · `punctuate` | Пунктуация | N | N | — | урок | промежуточный Vec и строка на слово |
| A076 | `crates/vektortype-desktop/src/lesson.rs:164` · `create` | Генерация по режиму | B+N+H | N+H+K | — | урок | резерв SQL, несколько копий |
| A077 | `crates/vektortype-desktop/src/lesson.rs:241` · `unseen_banks` | Разделение банков | 1 | 1 | — | тест | 864 фразы |
| A078 | `crates/vektortype-desktop/src/lesson.rs:253` · `generate_each_mode` | Два языка, все режимы | B+N | N+K | — | тест | изолированная БД |
| A079 | `crates/vektortype-desktop/src/main.rs:22` · `now` | Unix время | 1 | 1 | — | граница | системные часы |
| A080 | `crates/vektortype-desktop/src/main.rs:28` · `layout_mismatch` | Проверка раскладки | 1 | 1 | — | нажатие | по скалярам |
| A081 | `crates/vektortype-desktop/src/main.rs:32` · `latin_and_cyrillic` | Проверка RU/EN | 1 | 1 | — | тест | фиксированные буквы |
| A082 | `crates/vektortype-desktop/src/main.rs:65` · `toggle_zen` | Скрытие панелей | 1 | 1 | — | F9 | потом GTK layout |
| A083 | `crates/vektortype-desktop/src/main.rs:72` · `refresh` | Метрики, прогресс, подсказка | A+H | 1 | — | обновление | обычно A, до шести обходов H на старте |
| A084 | `crates/vektortype-desktop/src/main.rs:173` · `micros` | Время от начала | 1 | 1 | — | сохранение | Instant |
| A085 | `crates/vektortype-desktop/src/main.rs:176` · `flush` | Формирование и отправка | D·logD+N+P | D+N+P | — | пакет | при drain возможна блокировка |
| A086 | `crates/vektortype-desktop/src/main.rs:227` · `schedule` | Постановка idle | 1 | 1 | — | ввод | объединяет операции, см. отдельный callback |
| A087 | `crates/vektortype-desktop/src/main.rs:289` · `next` | Завершение и новый блок | B+H+N+D·logD | N+K+H+D | — | Enter | возможны SQL и ожидание канала |
| A088 | `crates/vektortype-desktop/src/main.rs:317` · `key` | Перевод GDK и передача в ядро | A+R·logR | R | 13.672 | событие | таймер и idle отдельно |
| A089 | `crates/vektortype-desktop/src/main.rs:412` · `run` | Создание, сигналы, завершение | B+H+N+X+T | N+H+X+T | — | окно | смешаны сборка UI и бенч, без времени цикла |
| A090 | `crates/vektortype-desktop/src/main.rs:838` · `benchmark_key` | Отображение RU в GDK | 1 | 1 | — | бенч | форматирование имени |
| A091 | `crates/vektortype-desktop/src/main.rs:856` · `cpu_ticks` | Чтение тиков процесса | 1 | 1 | — | бенч | procfs |
| A092 | `crates/vektortype-desktop/src/main.rs:868` · `main` | CLI или цикл окон | J·(B+H+N+X+T) | N+H+X+T | — | процесс | также экспорт или копия по запросу |
| A093 | `crates/vektortype-desktop/src/palette.rs:173` · `parse` | Проверка непрозрачности | X | 1 | — | цвет | парсер GDK |
| A094 | `crates/vektortype-desktop/src/palette.rs:176` · `hex` | RGB в hex | 1 | 1 | — | цвет | фиксированная строка |
| A095 | `crates/vektortype-desktop/src/palette.rs:185` · `resolved` | Роли и legacy | I·logX+X | I | — | тема | BTreeMap и повторный разбор |
| A096 | `crates/vektortype-desktop/src/palette.rs:202` · `apply` | Установка CSS и цветов текста | I·(X+S) | X+S+I | — | тема | двойной resolved и 26 замен |
| A097 | `crates/vektortype-desktop/src/palette.rs:216` · `theme` | Регистрация провайдера | I·(X+S) | X+S+I | — | окно | общий display, требуется снятие |
| A098 | `crates/vektortype-desktop/src/palette.rs:226` · `editor` | Создание редактора | I·logX+X | I+X | — | F4 | много связей GTK, по запросу |
| A099 | `crates/vektortype-desktop/src/palette.rs:371` · `palettes_and_legacy_settings` | Проверка шаблона и legacy | I·S+X·logX | I+X | — | тест | перебор тем |
| A100 | `crates/vektortype-desktop/src/toolbar.rs:8` · `tool` | Оформление выбора | X | X | — | кнопка | GTK копирует подпись |
| A101 | `crates/vektortype-desktop/src/toolbar.rs:17` · `action` | Подключение действия | X | X | — | кнопка | копия Config на кнопку |
| A102 | `crates/vektortype-desktop/src/toolbar.rs:26` · `icon` | Создание значка | X | X | — | кнопка | ветка Cairo |
| A103 | `crates/vektortype-desktop/src/toolbar.rs:51` · `divider` | Разделитель | 1 | 1 | — | панель | один виджет |
| A104 | `crates/vektortype-desktop/src/toolbar.rs:59` · `spacer` | Растяжка | 1 | 1 | — | панель | один виджет |
| A105 | `crates/vektortype-desktop/src/toolbar.rs:64` · `header` | Шапка и знак | X | X | — | окно | хрупкий поиск последнего ребёнка вызывающим |
| A106 | `crates/vektortype-desktop/src/toolbar.rs:112` · `deck` | Панель режимов | M·X | M·X | — | окно | копии настроек в замыканиях |
| A107 | `crates/vektortype-desktop/src/ui.rs:4` · `label` | Метка с классом | X | X | — | виджет | копирование GTK |
| A108 | `crates/vektortype-desktop/src/ui.rs:9` · `button` | Кнопка с текстом | X | X | — | виджет | копирование GTK |
| A109 | `crates/vektortype-desktop/src/ui.rs:17` · `new` | Построение клавиатуры | A | A | — | окно | даже если скрыта |
| A110 | `crates/vektortype-desktop/src/ui.rs:72` · `light` | Класс подсветки | A | 1 | — | обновление | обходит даже при совпадении |
| A111 | `crates/vektortype-desktop/src/ui.rs:83` · `weak` | Три слабых сочетания | H | 1 | — | подсказка | три поиска, малая коллекция |
| A112 | `crates/vektortype-desktop/src/ui.rs:89` · `modal` | Модальное окно с Escape | X | X | — | диалог | слабая ссылка |
| A113 | `crates/vektortype-desktop/src/ui.rs:121` · `stats` | Графики, история и клавиши | A+H | A | — | F3 | лимит 30, промежуточные Vec |
| A114 | `crates/vektortype-desktop/src/ui.rs:185` · `modes` | Названия режимов | 1 | 1 | — | подпись | 13 ссылок |
| A115 | `crates/vektortype-desktop/src/ui.rs:220` · `settings` | Форма настроек | X+N | X+N | — | F2 | клонирование и GTK |
| A116 | `crates/vektortype-storage/examples/measure.rs:10` · `measure` | Квантили серии | J·logJ | J | — | бенч | плюс J вызовов измеряемого кода |
| A117 | `crates/vektortype-storage/examples/measure.rs:25` · `main` | Нагрузочные серии и база | J·(B+H+Q)+L+E·logE | L+E+H | — | бенч | диск для 10 млн событий |
| A118 | `crates/vektortype-storage/src/lib.rs:12` · `open` | WAL, схема, таймаут | 1 | 1 | — | соединение | обычный случай, миграции и WAL отдельно |
| A119 | `crates/vektortype-storage/src/lib.rs:28` · `load` | Загрузка навыков | logT+H | H | — | запуск | HashMap растёт, без событий |
| A120 | `crates/vektortype-storage/src/lib.rs:51` · `reserve` | Резерв номера | logT | 1 | — | текст | транзакция |
| A121 | `crates/vektortype-storage/src/lib.rs:68` · `hash` | Хеш байтов | N | 1 | — | резерв | не криптографический |
| A122 | `crates/vektortype-storage/src/lib.rs:72` · `cached` | Чтение и проверка резерва | logT+N | N | — | запуск | повторная строка |
| A123 | `crates/vektortype-storage/src/lib.rs:90` · `resume` | Декодирование checkpoint | logT+N+P | N+P | — | запуск | лимит JSON, проверить план JOIN |
| A124 | `crates/vektortype-storage/src/lib.rs:110` · `take` | Передача событий, навыков и маски | D·logD+N+P | D+N+P | — | пакет | новый буфер событий |
| A125 | `crates/vektortype-storage/src/lib.rs:126` · `write` | Атомарная запись и агрегаты | (D+E)·logT+N+P+logT | N+P | 246.73 | пакет | JSON внутри транзакции, подготовка SQL |
| A126 | `crates/vektortype-storage/src/lib.rs:198` · `prune` | Удаление старых событий | T+E·logT | T | — | закрытие | скан сессий, временный список |
| A127 | `crates/vektortype-storage/src/lib.rs:207` · `start` | Старт без сессии | 1 | 1 | — | тест | делегирование |
| A128 | `crates/vektortype-storage/src/lib.rs:210` · `continuing` | Создание очереди и потока | 1 | 1 | — | окно | цикл работника отдельно |
| A129 | `crates/vektortype-storage/src/lib.rs:222` · `send` | Неблокирующая отправка | 1 | 1 | — | пакет | перегрузка возвращает данные |
| A130 | `crates/vektortype-storage/src/lib.rs:225` · `close` | Ожидание потока | 1 | 1 | — | закрытие | плюс остаток работ и prune, возможна паника |
| A131 | `crates/vektortype-storage/src/lib.rs:238` · `stats` | Дни и последние сессии | logT+V | 1 | — | F3 | все дни профиля, UI ждёт |
| A132 | `crates/vektortype-storage/src/lib.rs:262` · `backup` | VACUUM INTO | T | T | — | CLI | второй файл, страничный кэш |
| A133 | `crates/vektortype-storage/src/lib.rs:266` · `export` | Поток CSV | T | 1 | — | CLI | много мелких записей |
| A134 | `crates/vektortype-storage/src/lib.rs:291` · `drain` | Обязательная отправка | 1 | 1 | — | граница | время ожидания не ограничено |
| A135 | `crates/vektortype-storage/src/lib.rs:294` · `failed` | Проверка живости | 1 | 1 | — | пакет | отказ виден позже |
| A136 | `crates/vektortype-storage/src/lib.rs:299` · `backpressure` | Полный канал и возврат | 1 | 1 | — | тест | не измеряет диск |
| A137 | `crates/vektortype-storage/tests/storage.rs:8` · `restart_and_prune` | Записи, кэш и очистка | J·logJ | J | — | тест | 40 сессий |
| A138 | `crates/vektortype-storage/tests/storage.rs:64` · `migrate_resume_and_finish_once` | Миграция и однократный итог | N+P | N+P | — | тест | фиксированное число обновлений |
| A139 | `crates/vektortype-storage/tests/storage.rs:143` · `corrupt_checkpoint_does_not_replace_skills` | Повреждённое состояние | 1 | 1 | — | тест | БД в памяти |
| A140 | `tools/corpus-compiler/src/main.rs:2` · `main` | Компиляция и атомарная публикация | C | L | — | сборка | sync_all вне приложения |
| A141 | `crates/vektortype-core/src/adaptive.rs:50` · `pick · matching` | Пул из индекса и двух окон | logG+K | K | — | слово | у повреждённых записей +Y |
| A142 | `crates/vektortype-core/src/adaptive.rs:58` · `pick · pool.sort_unstable` | Дедупликация кандидатов | K·logK | K | — | слово | упорядочение влияет на ничьи |
| A143 | `crates/vektortype-core/src/adaptive.rs:69` · `pick · for_g` | Сумма факторов и режимов | K·W | 1 | — | слово | exp и sqrt на грамму |
| A144 | `crates/vektortype-core/src/adaptive.rs:79` · `pick · novelty` | Повтор, сходство масок, top-4 | K | 1 | — | слово | дважды до 24 сравнений |
| A145 | `crates/vektortype-core/src/corpus.rs:38` · `compile · index.entry` | Инвертированные списки | L·logG | L | — | сборка | дедупликация последнего id |
| A146 | `crates/vektortype-core/src/corpus.rs:64` · `compile · let_mask` | Битовая маска букв | L·A | 1 | — | сборка | поиск позиции по алфавиту |
| A147 | `crates/vektortype-core/src/corpus.rs:69` · `compile · let_share` | Логарифмические частоты | L·logG | 1 | — | сборка | два обхода грамм |
| A148 | `crates/vektortype-core/src/typing.rs:236` · `input · if_key.up` | Удержание, повторы, rollover | 1 | 1 | — | отпускание | редкий рост событий |
| A149 | `crates/vektortype-core/src/typing.rs:267` · `input · typed.pop` | Отмена и fixes | 1 | 1 | — | Backspace | HashMap, без пересчёта |
| A150 | `crates/vektortype-core/src/typing.rs:298` · `input · if_first` | Ошибка, интервалы и навыки | A+R·logR | R | — | ввод | только первая попытка |
| A151 | `crates/vektortype-desktop/src/area.rs:52` · `snapshot · create_pango_layout` | Переносы и координаты Pango | F | N | — | промах | index_to_pos для каждого смещения |
| A152 | `crates/vektortype-desktop/src/area.rs:90` · `snapshot · while_i` | Цветные группы и линии | P+U·N | U·N | — | кадр | повтор layout даже при clip |
| A153 | `crates/vektortype-desktop/src/area.rs:118` · `snapshot · add_tick_callback` | Экспоненциальное движение | 1 | 1 | — | тик | выключается по порогу |
| A154 | `crates/vektortype-desktop/src/main.rs:232` · `schedule · idle_add` | Пополнение и расширение | H+A+J·(N+Q+H) | N+K | — | idle | считает запас в цикле |
| A155 | `crates/vektortype-desktop/src/main.rs:279` · `schedule · timeout_add` | Разовая отправка | D·logD+N+P | D+N+P | — | 200мс | слабая ссылка |
| A156 | `crates/vektortype-desktop/src/main.rs:376` · `key · timeout_add` | Отсчёт секунд | A+H | 1 | — | 100мс | лишний queue_draw |
| A157 | `crates/vektortype-desktop/src/main.rs:464` · `run · focus.connect` | Передача фокуса | 1 | 1 | — | клик | weak |
| A158 | `crates/vektortype-desktop/src/main.rs:484` · `run · restart.replace` | Перезапуск окна | X+N | X+N | — | смена | копия текста |
| A159 | `crates/vektortype-desktop/src/main.rs:597` · `run · zen.connect` | Переключение видимости | 1 | 1 | — | F9 | через toggle |
| A160 | `crates/vektortype-desktop/src/main.rs:604` · `run · colors.connect` | Создание редактора | I·logX+X | I+X | — | F4 | копия настроек |
| A161 | `crates/vektortype-desktop/src/main.rs:624` · `run · b.connect_clicked` | Открытие формы | X+N | X+N | — | F2 | два источника |
| A162 | `crates/vektortype-desktop/src/main.rs:642` · `run · stat.connect` | Получение статистики | H+A+V+logT | A | — | F3 | синхронно |
| A163 | `crates/vektortype-desktop/src/main.rs:658` · `run · skip.connect` | Новый урок | B+H+N+D·logD | N+K+H+D | — | Enter | вызывает next |
| A164 | `crates/vektortype-desktop/src/main.rs:670` · `run · keys.connect_key_pressed` | Маршрутизация горячих клавиш | 1 | 1 | — | клавиша | плюс выбранное действие |
| A165 | `crates/vektortype-desktop/src/main.rs:710` · `run · keys.connect_key_released` | Доставка release | 1 | 1 | — | отпускание | рост буфера возможен |
| A166 | `crates/vektortype-desktop/src/main.rs:715` · `run · connect_is_active` | Сброс удержаний | 1 | 1 | — | деактивация | blur |
| A167 | `crates/vektortype-desktop/src/main.rs:723` · `run · connect_close` | Выход из MainLoop | 1 | 1 | — | закрытие | дальше flush |
| A168 | `crates/vektortype-desktop/src/main.rs:757` · `run · let_finish` | Синтетический ввод и квантили | N·logN | N | — | бенч | таймер, нет кадров между знаками |
| A169 | `crates/vektortype-desktop/src/palette.rs:268` · `editor · chip.connect` | Кнопка в поле | 1 | 1 | — | цвет | запускает changed |
| A170 | `crates/vektortype-desktop/src/palette.rs:285` · `editor · input.connect` | Проверка hex, превью | I·(X+S) | X+S | — | изменение | полная тема |
| A171 | `crates/vektortype-desktop/src/palette.rs:325` · `editor · let_restore` | Сброс и заполнение полей | I·(X+S) | X+S | — | пресет | флаг подавляет каскад apply |
| A172 | `crates/vektortype-desktop/src/palette.rs:342` · `editor · win.connect_close` | Возврат темы | I·(X+S) | X+S | — | отмена | повтор CSS |
| A173 | `crates/vektortype-desktop/src/palette.rs:356` · `editor · accept.connect` | Сохранение и закрытие | X | X | — | сохранение | синхронный rename |
| A174 | `crates/vektortype-desktop/src/toolbar.rs:20` · `action · b.connect` | Применение параметра | X+N | X+N | — | клик | клонирование конфига |
| A175 | `crates/vektortype-desktop/src/toolbar.rs:36` · `icon · set_draw` | Значок столбцов | 1 | 1 | — | кадр | три прямоугольника |
| A176 | `crates/vektortype-desktop/src/toolbar.rs:84` · `header · set_draw` | Знак бренда | 1 | 1 | — | кадр | три контура |
| A177 | `crates/vektortype-desktop/src/toolbar.rs:209` · `deck · custom.connect` | Прочая длина и подтверждение | X | X | — | клик | создание формы |
| A178 | `crates/vektortype-desktop/src/ui.rs:108` · `modal · connect_key` | Закрытие диалога | 1 | 1 | — | Escape | плюс close |
| A179 | `crates/vektortype-desktop/src/ui.rs:151` · `stats · let_spark` | Нормализация ряда | J | J | — | F3 | до 30 точек |
| A180 | `crates/vektortype-desktop/src/ui.rs:230` · `settings · theme.connect` | Переход к цветам | X+I·logX | X+I | — | клик | weak |
| A181 | `crates/vektortype-desktop/src/ui.rs:287` · `settings · save.connect` | Проверка параметров | N+X | N+X | — | клик | повтор input.text |
| A182 | `crates/vektortype-storage/src/lib.rs:146` · `write · for_e` | События с индексом | E·logT | 1 | — | пакет | statement cached |
| A183 | `crates/vektortype-storage/src/lib.rs:167` · `write · for_(g` | Обновление навыков | D·logT | 1 | — | пакет | WITHOUT ROWID |
| A184 | `crates/vektortype-storage/src/lib.rs:172` · `write · serde_json` | Кодирование снимка | N+P | N+P | — | пакет | время под блокировкой |
| A185 | `crates/vektortype-storage/src/lib.rs:184` · `write · INSERT_INTO_daily` | UPSERT дня | logT | 1 | — | итог | транзакция |
| A186 | `crates/vektortype-storage/src/lib.rs:212` · `continuing · thread::spawn` | Цикл писателя | J·((D+E+1)·logT+N+P)+T | N+P+T | — | окно | до 16 пакетов, в конце TTL |
| A187 | `crates/vektortype-storage/src/lib.rs:240` · `stats · for_(i` | Интервалы и средние | logT+V | 1 | — | F3 | три диапазона и сводка |
| A188 | `crates/vektortype-storage/src/lib.rs:246` · `stats · while_let` | История и корзины | logT | 1 | — | F3 | до 30 строк |
| A189 | `crates/vektortype-storage/src/schema.sql:1` · `schema.sql` | Таблицы, индексы и представление | 1 | 1 | — | создание | пустая база |
| A190 | `crates/vektortype-storage/src/resume.sql:1` · `resume.sql` | Слот продолжения | 1 | 1 | — | миграция | транзакция |
| A191 | `crates/vektortype-desktop/src/theme.css:1` · `theme.css` | Правила GTK | S | S | — | тема | инвалидация стилей дерева |
| A192 | `setup.sh:1` · `setup.sh` | Проверки и сборка словарей | C | L | — | установка | плюс Cargo |
| A193 | `build.sh:1` · `build.sh` | Проверка дат и release | 1 | 1 | — | сборка | плюс Cargo и при необходимости setup |
| A194 | `run.sh:1` · `run.sh` | Выбор рендерера и exec | 1 | 1 | — | запуск | при необходимости build |
| A195 | `profile.sh:1` · `profile.sh` | Выбор инструмента | 1 | 1 | — | профиль | плюс Cargo и внешний профилировщик |
| A196 | `benchmark.sh:1` · `benchmark.sh` | Серии и квантили awk | J·logJ | J | — | замер | плюс запуск процессов |
| A197 | `tests/x11.sh:1` · `tests/x11.sh` | Xvfb, ввод, рестарт, диалоги, копия | 1 | 1 | — | тест | фиксированный сценарий с ожиданиями |
