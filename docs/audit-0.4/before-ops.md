# Операции Rust · before

Приведены диапазоны определений и номера строк вызовов, циклов, ветвлений, блоков async, замыканий и макросов. Одинаковые имена внутри функции сгруппированы. Вложенные функции выделены отдельно. Макросы до раскрытия, без сгенерированного кода.

### R001 · `crates/octotype-core/benches/selection.rs:3–7` · `bench`

`new` 4 · `builtin` 4 · `default` 5 · `bench_function` 6 · `closure` 6, 6 · `iter` 6 · `block` 6

### R002 · `crates/octotype-core/src/adaptive.rs:7–9` · `default`

`Self` 8

### R003 · `crates/octotype-core/src/adaptive.rs:23–35` · `new`

`default` 27 · `with_capacity` 32 · `new` 33

### R004 · `crates/octotype-core/src/adaptive.rs:36–39` · `random`

`wrapping_add` 37 · `wrapping_mul` 37

### R005 · `crates/octotype-core/src/adaptive.rs:40–46` · `focus`

`if` 41 · `or_else` 42 · `weakest` 42, 42, 44 · `closure` 42

### R006 · `crates/octotype-core/src/adaptive.rs:48–50` · `pick`

`pick_focused` 49 · `focus` 49

### R007 · `crates/octotype-core/src/adaptive.rs:52–137` · `pick_focused`

`max` 53, 91, 93 · `min` 53, 64, 66 · `size` 53 · `random` 54, 131 · `clear` 57 · `if` 58, 63, 73, 104, 107, 110, 113, 114, 116, 119, 128, 132 · `extend` 59, 64, 66 · `take_while` 59, 124 · `take` 59 · `matching` 59 · `closure` 59, 66, 88, 89, 90, 121, 126 · `map` 66 · `sort_unstable` 67 · `dedup` 68 · `for` 69, 78 · `iter` 69, 88, 124 · `word` 70, 136 · `grams` 78 · `unwrap_or_default` 79 · `copied` 79 · `get` 79 · `deficit` 80 · `retention` 81 · `confidence` 82 · `risk` 83 · `sqrt` 84 · `Some` 86, 136 · `position` 88 · `rev` 88 · `map_or` 89, 90 · `back` 90 · `count_ones` 91, 91 · `abs` 100 · `matches!` 104 · `sort_unstable_by` 121 · `total_cmp` 121 · `count` 124 · `is_finite` 126 · `len` 132 · `pop_front` 133 · `push_back` 135

### R008 · `crates/octotype-core/src/adaptive.rs:138–154` · `block`

`if` 139, 146, 147 · `new` 140 · `focus` 143 · `with_capacity` 144 · `min` 144 · `for` 145 · `pick_focused` 146 · `is_empty` 147 · `push` 148 · `push_str` 150

### R009 · `crates/octotype-core/src/corpus.rs:20–101` · `compile`

`new` 21, 22, 23 · `for` 24, 37, 58, 73, 87, 93 · `split_whitespace` 24 · `if` 25, 29, 39, 46 · `insert` 25 · `collect` 28 · `map` 28 · `chars` 28, 30 · `len` 29, 36, 45, 60, 62, 63, 64, 74, 83, 85, 86, 89, 92, 97 · `all` 30 · `closure` 32, 68, 98 · `contains` 32, 65 · `alphabet` 32 · `matches!` 32 · `Err` 34, 47 · `format!` 34 · `grams` 37, 73 · `or_default` 38 · `entry` 38 · `last` 39 · `Some` 39 · `push` 40, 43 · `into` 47 · `vec!` 49 · `copy_from_slice` 50, 69, 78, 79 · `put` 55, 61, 84, 85, 90, 91, 92, 99 · `positions` 56 · `ln` 57, 70, 74 · `enumerate` 58, 87 · `iter` 58, 66 · `min` 64 · `fold` 66 · `to_le_bytes` 69, 78, 79, 94 · `extend` 80, 81, 94 · `as_bytes` 80 · `resize` 86 · `into_iter` 87 · `map_err` 98 · `try_from` 98 · `Ok` 100

### R010 · `crates/octotype-core/src/corpus.rs:52–54` · `put`

`copy_from_slice` 53 · `to_le_bytes` 53

### R011 · `crates/octotype-core/src/corpus.rs:112–114` · `read`

`from_le_bytes` 113 · `unwrap` 113 · `try_into` 113

### R012 · `crates/octotype-core/src/corpus.rs:116–121` · `bytes`

`match` 117

### R013 · `crates/octotype-core/src/corpus.rs:122–142` · `parse`

`bytes` 129 · `if` 130, 134 · `len` 130, 130, 136 · `read` 130, 133, 133, 133 · `checked_mul` 135, 136 · `checked_add` 136 · `Some` 141

### R014 · `crates/octotype-core/src/corpus.rs:143–150` · `builtin`

`if` 144 · `include_str!` 145, 147 · `unwrap` 149, 149 · `parse` 149 · `Built` 149 · `compile` 149

### R015 · `crates/octotype-core/src/corpus.rs:151–157` · `open`

`ok` 152, 155 · `open` 152 · `unsafe` 155 · `map` 155 · `parse` 156 · `File` 156

### R016 · `crates/octotype-core/src/corpus.rs:158–160` · `size`

Нет отдельных вызовов.

### R017 · `crates/octotype-core/src/corpus.rs:161–188` · `word`

`if` 162, 170, 175 · `bytes` 165 · `read` 167 · `checked_add` 168, 170 · `ok` 173 · `from_utf8` 173 · `is_empty` 175 · `eq` 175 · `map` 175 · `chars` 175 · `copied` 175 · `iter` 175 · `closure` 178 · `from_le_bytes` 178, 182 · `unwrap` 178, 182 · `try_into` 178, 182 · `Some` 179 · `val` 183, 184

### R018 · `crates/octotype-core/src/corpus.rs:189–212` · `matching`

`bytes` 190 · `while` 193 · `match` 196 · `cmp` 196 · `read` 196, 200, 201, 210 · `saturating_mul` 201 · `unwrap_or_default` 202 · `get` 202 · `saturating_add` 202 · `filter` 207 · `map` 207 · `iter` 207 · `call` 207 · `closure` 210, 211

### R019 · `crates/octotype-core/src/corpus.rs:215–228` · `bounds`

`unwrap` 216 · `compile` 216 · `assert!` 217, 219, 226, 227 · `fill` 218 · `pop` 225

### R020 · `crates/octotype-core/src/corpus.rs:231–256` · `expanded_vocabularies_are_unique_and_indexed`

`for` 232, 240, 242 · `include_str!` 233, 234 · `unwrap` 236, 237, 241 · `compile` 236 · `parse` 237 · `Built` 237 · `assert_eq!` 238, 239 · `word` 241 · `grams` 242 · `assert!` 243, 249 · `collect` 246 · `take` 246 · `split_whitespace` 246 · `new` 247

### R021 · `crates/octotype-core/src/full.rs:25–32` · `default`

Нет отдельных вызовов.

### R022 · `crates/octotype-core/src/full.rs:35–40` · `normalize`

`if` 37

### R023 · `crates/octotype-core/src/full.rs:41–45` · `toggle`

`if` 42 · `len` 42

### R024 · `crates/octotype-core/src/full.rs:46–126` · `generate`

`normalize` 47 · `if` 48, 65, 70, 77, 80, 98, 101, 104, 109, 117 · `include_str!` 50, 51, 52, 56, 57, 58 · `closure` 61, 78, 88, 89, 92, 93 · `wrapping_add` 62 · `wrapping_mul` 62 · `collect` 67, 85, 89, 91, 96 · `lines` 67, 71, 71, 85 · `new` 68, 95 · `for` 69, 97 · `push` 71, 73, 99, 119, 120 · `unwrap` 71, 111 · `nth` 71 · `pick` 71, 73, 102, 107, 108 · `count` 71 · `swap_remove` 73, 107 · `len` 73, 96, 102, 105, 107, 108 · `join` 76 · `retain` 78 · `is_ascii_punctuation` 78 · `to_lowercase` 81 · `map` 85 · `filter` 85, 91 · `enumerate` 85 · `split_whitespace` 89 · `split` 91 · `is_ascii_digit` 92 · `is_empty` 93, 104 · `push_str` 102, 112, 114 · `extend` 105, 111 · `chars` 110 · `to_uppercase` 111 · `next` 111 · `as_str` 112 · `match` 118

### R025 · `crates/octotype-core/src/full.rs:132–176` · `switches_and_tagged_vocabulary`

`for` 133, 140, 141, 156 · `if` 134, 143, 155 · `include_str!` 135, 137 · `assert_eq!` 139, 149, 150, 151, 172, 175 · `len` 140, 143 · `generate` 148 · `nth` 155 · `lines` 155 · `filter` 156 · `split` 156 · `to_lowercase` 156 · `closure` 158, 159 · `is_alphabetic` 158 · `is_empty` 159 · `assert!` 161 · `default` 169 · `toggle` 171 · `normalize` 174

### R026 · `crates/octotype-core/src/learner.rs:13–15` · `risk`

Нет отдельных вызовов.

### R027 · `crates/octotype-core/src/learner.rs:16–18` · `confidence`

Нет отдельных вызовов.

### R028 · `crates/octotype-core/src/learner.rs:19–25` · `retention`

`if` 20 · `exp` 23 · `max` 23

### R029 · `crates/octotype-core/src/learner.rs:26–32` · `deficit`

`min` 27 · `risk` 27 · `sqrt` 29

### R030 · `crates/octotype-core/src/learner.rs:40–47` · `right`

`positions` 41 · `code` 41 · `if` 42 · `matches!` 43, 45

### R031 · `crates/octotype-core/src/learner.rs:48–57` · `gram`

`for` 50 · `get` 50 · `checked_sub` 50 · `if` 51 · `is_whitespace` 51 · `code` 51, 54 · `Some` 56

### R032 · `crates/octotype-core/src/learner.rs:59–74` · `observe`

`or_default` 60 · `entry` 60 · `if` 64, 65 · `push` 73

### R033 · `crates/octotype-core/src/learner.rs:75–105` · `learn`

`code` 77 · `if` 78, 83, 94, 102 · `observe` 81, 84, 93, 95, 103 · `for` 82 · `gram` 83 · `count` 87 · `take_while` 87 · `take` 87 · `rev` 87 · `iter` 87 · `closure` 91 · `is_whitespace` 91 · `is_alphabetic` 94, 94 · `right` 96, 96 · `is_uppercase` 102

### R034 · `crates/octotype-core/src/learner.rs:106–118` · `weakest`

`map` 107, 107 · `max_by` 107 · `filter` 107 · `iter` 107 · `closure` 109, 115, 116, 117 · `ilog2` 113 · `deficit` 115 · `then` 116 · `total_cmp` 116 · `cmp` 116

### R035 · `crates/octotype-core/src/learner.rs:119–126` · `changes`

`sort_unstable` 120 · `dedup` 121 · `collect` 122 · `map` 122 · `drain` 122 · `closure` 124

### R036 · `crates/octotype-core/src/learner.rs:129–139` · `posterior_and_decay`

`default` 130 · `observe` 131, 134 · `assert!` 133, 136

### R037 · `crates/octotype-core/src/learner.rs:142–163` · `keyboard_positions_match_both_layouts`

`for` 143, 145, 146 · `alphabet` 144 · `chars` 145, 147 · `format!` 145 · `unwrap` 146 · `next` 146 · `to_uppercase` 146 · `unwrap_or` 147 · `position` 147 · `closure` 149 · `code` 149, 149 · `assert_eq!` 151, 152

### R038 · `crates/octotype-core/src/lib.rs:10–12` · `alphabet`

`if` 11

### R039 · `crates/octotype-core/src/lib.rs:14–26` · `positions`

`new` 16 · `closure` 16, 17 · `map` 17 · `for` 19 · `enumerate` 19 · `chars` 19 · `code` 20

### R040 · `crates/octotype-core/src/lib.rs:28–37` · `code`

`match` 29 · `is_ascii` 34 · `to_ascii_lowercase` 34

### R041 · `crates/octotype-core/src/lib.rs:38–48` · `decode`

`collect` 39 · `map` 39 · `filter` 39 · `into_iter` 39 · `to_be_bytes` 39 · `closure` 41, 42 · `match` 42 · `unwrap` 43 · `from_u32` 43 · `from` 43

### R042 · `crates/octotype-core/src/lib.rs:49–55` · `grams`

`flat_map` 50 · `closure` 50, 53, 53 · `map` 51 · `windows` 51 · `fold` 53 · `iter` 53 · `from` 53

### R043 · `crates/octotype-core/src/segments.rs:3–26` · `segments`

`any` 4 · `windows` 4, 10 · `closure` 6, 7 · `matches!` 6, 7, 15 · `is_some_and` 7 · `last` 7 · `new` 8 · `for` 10 · `enumerate` 10 · `if` 11, 15, 22 · `push` 17, 23 · `len` 22, 23

### R044 · `crates/octotype-core/src/segments.rs:28–48` · `segment_offsets_preserve_spaces_and_unicode`

`for` 29, 44 · `collect` 34 · `chars` 34 · `segments` 35 · `assert_eq!` 36, 37, 45

### R045 · `crates/octotype-core/src/typing.rs:39–41` · `ratio`

`if` 40

### R046 · `crates/octotype-core/src/typing.rs:43–49` · `cpm`

`if` 44

### R047 · `crates/octotype-core/src/typing.rs:50–52` · `net`

`cpm` 51

### R048 · `crates/octotype-core/src/typing.rs:53–59` · `gross`

`if` 54

### R049 · `crates/octotype-core/src/typing.rs:60–62` · `first_pass`

`ratio` 61

### R050 · `crates/octotype-core/src/typing.rs:63–65` · `accuracy`

`ratio` 64

### R051 · `crates/octotype-core/src/typing.rs:66–68` · `corrections`

`ratio` 67

### R052 · `crates/octotype-core/src/typing.rs:69–71` · `kspc`

`ratio` 70

### R053 · `crates/octotype-core/src/typing.rs:72–77` · `safe`

`first_pass` 74 · `corrections` 75

### R054 · `crates/octotype-core/src/typing.rs:87–117` · `accept`

`ln` 88 · `min` 89, 104 · `if` 91, 98, 108, 111 · `sort_unstable_by` 92, 97 · `for` 94 · `abs` 95, 98 · `max` 98 · `call` 106, 107 · `iter` 106, 107 · `sqrt` 107 · `map` 107 · `closure` 107 · `powi` 107 · `exp` 109 · `get_or_insert` 112 · `clamp` 114

### R055 · `crates/octotype-core/src/typing.rs:134–147` · `valid`

`count` 135, 143 · `chars` 135 · `contains` 137, 138 · `len` 139, 144 · `filter` 143 · `iter` 143 · `closure` 143

### R056 · `crates/octotype-core/src/typing.rs:169–192` · `new`

`collect` 170 · `chars` 170 · `reserve` 171, 172 · `with_capacity` 174, 179 · `len` 174 · `default` 176, 189 · `new` 177

### R057 · `crates/octotype-core/src/typing.rs:193–209` · `checkpoint`

`collect` 195, 196 · `iter` 195, 196 · `map` 196 · `zip` 196 · `closure` 200 · `clone` 203, 207 · `new` 204

### R058 · `crates/octotype-core/src/typing.rs:210–222` · `restore`

`new` 211 · `for` 212 · `zip` 212 · `iter` 212 · `push` 213 · `if` 213

### R059 · `crates/octotype-core/src/typing.rs:223–225` · `elapsed_at`

`map_or` 224 · `closure` 224 · `saturating_sub` 224

### R060 · `crates/octotype-core/src/typing.rs:226–231` · `blur`

`fill` 227

### R061 · `crates/octotype-core/src/typing.rs:232–234` · `complete`

`len` 233

### R062 · `crates/octotype-core/src/typing.rs:235–345` · `input`

`len` 236, 338 · `copied` 240 · `get` 240 · `default` 241 · `get_mut` 243, 282 · `if` 245, 246, 248, 258, 260, 266, 275, 276, 281, 294, 307, 311, 314, 318, 320, 338 · `and_then` 246 · `saturating_sub` 247, 287, 298, 302 · `push` 253, 267, 272, 285, 291, 295, 340, 342, 343 · `is_some_and` 257 · `closure` 257, 302 · `is_control` 257 · `is_some` 259 · `Some` 261, 304 · `pop` 276 · `code` 280, 322 · `get_or_insert` 287, 298 · `is_none` 294 · `map_or` 299 · `replace` 299 · `min` 312 · `accept` 314 · `observe` 321 · `from` 322 · `learn` 328 · `net` 340

### R063 · `crates/octotype-core/tests/practice.rs:2–18` · `press`

`Some` 4 · `default` 7 · `input` 9, 10

### R064 · `crates/octotype-core/tests/practice.rs:20–34` · `corrections`

`new` 21 · `default` 21 · `for` 22 · `enumerate` 22 · `chars` 22 · `press` 23 · `assert_eq!` 25, 26, 27, 28, 29, 30, 31, 33 · `assert!` 32

### R065 · `crates/octotype-core/tests/practice.rs:36–52` · `repeat_overlap_and_blur`

`new` 37 · `default` 37, 41 · `Some` 40 · `input` 43, 44, 46, 48 · `assert!` 45, 50 · `blur` 47 · `assert_eq!` 49, 51

### R066 · `crates/octotype-core/tests/practice.rs:54–67` · `indexed_drill`

`builtin` 55 · `unwrap` 56, 64 · `gram` 56 · `assert!` 57, 65 · `default` 58 · `for` 59 · `observe` 60 · `new` 62 · `to_owned` 64 · `pick` 64 · `assert_ne!` 66

### R067 · `crates/octotype-core/tests/practice.rs:69–82` · `long_session`

`new` 70 · `repeat` 70 · `default` 70 · `for` 71 · `press` 73 · `if` 74 · `clear` 75 · `changes` 76 · `assert!` 79 · `assert_eq!` 80, 81

### R068 · `crates/octotype-core/tests/practice.rs:85–98` · `deterministic_selection`

`default` 86 · `new` 87, 88 · `builtin` 87, 88 · `block` 89 · `assert_eq!` 90, 91

### R069 · `crates/octotype-core/tests/practice.rs:100–111` · `first_error_survives_retries`

`new` 101 · `default` 101 · `assert_eq!` 102, 106, 107, 108, 109, 110 · `for` 103 · `enumerate` 103 · `chars` 103 · `press` 104

### R070 · `crates/octotype-core/tests/practice.rs:114–142` · `block_preserves_pick_order_and_adapts_between_blocks`

`for` 115, 126, 128 · `closure` 116, 127, 133 · `new` 117 · `builtin` 117 · `if` 119 · `selector` 124, 124 · `default` 125 · `fold` 127 · `bytes` 127 · `from` 127 · `observe` 129 · `assert!` 131 · `join` 132 · `call` 132 · `filter_map` 132 · `map` 133 · `pick` 133 · `assert_eq!` 136, 137, 140

### R071 · `crates/octotype-desktop/src/area.rs:28–87` · `new`

`get` 29 · `imp` 29 · `len` 30, 34, 40, 57, 59, 74 · `if` 31, 38, 40, 49, 52 · `unwrap_or` 32 · `find` 32 · `into_iter` 32 · `segments` 32, 39 · `closure` 34, 53, 56, 61, 70 · `contains` 34 · `to_vec` 37 · `clone` 37 · `for` 39, 70, 71 · `collect` 45, 54, 59 · `iter` 45, 59 · `create_pango_layout` 46 · `Some` 46, 47 · `set_font_description` 47 · `from_string` 47 · `set_wrap` 48 · `set_width` 50 · `set_spacing` 52 · `chain` 54 · `map` 54, 59 · `char_indices` 54 · `index_to_pos` 62 · `new` 63, 67 · `px` 63, 63, 63, 63 · `x` 63 · `y` 63, 70, 70, 72 · `max` 63, 72 · `width` 63 · `height` 63, 72 · `chunk_by` 70 · `push` 75 · `default` 85

### R072 · `crates/octotype-desktop/src/area.rs:89–144` · `half_blind`

`first_visible` 99 · `y` 99, 103, 103, 109, 109, 128 · `while` 101 · `len` 101, 107 · `if` 103, 106, 112, 119, 125, 132 · `height` 103, 128 · `partition_point` 109 · `closure` 109 · `index_to_line_x` 111 · `line_readonly` 112 · `for` 115, 122 · `min` 116 · `max` 117 · `call` 122 · `x_ranges` 122 · `intersection` 128 · `new` 128 · `mosaic` 133 · `push_clip` 135 · `paint` 136 · `pop` 137

### R073 · `crates/octotype-desktop/src/area.rs:145–154` · `first_visible`

`partition_point` 146 · `closure` 148 · `if` 149

### R074 · `crates/octotype-desktop/src/area.rs:157–167` · `paint`

`if` 159, 164 · `is_none` 159 · `new` 160 · `append_layout` 161 · `to_node` 162 · `append_node` 165

### R075 · `crates/octotype-desktop/src/area.rs:171–194` · `mosaic`

`append_cairo` 172 · `from` 173, 174, 175, 176, 179, 181 · `floor` 174 · `x` 174, 176 · `y` 175 · `height` 175, 179 · `width` 176 · `while` 177, 179 · `wrapping_mul` 180, 180 · `set_source_rgba` 182 · `into` 183, 184, 185 · `red` 183 · `green` 184 · `blue` 185 · `rectangle` 188 · `fill` 189

### R076 · `crates/octotype-desktop/src/area.rs:196–213` · `draw_cursor`

`y` 197 · `width` 197 · `height` 197 · `min` 198, 198 · `from` 198, 199 · `set_alpha` 199 · `closure` 201 · `append_color` 201 · `new` 201 · `match` 202 · `fill` 203, 204, 206, 207, 208, 209, 211

### R077 · `crates/octotype-desktop/src/area.rs:222–226` · `sample`

`min` 224 · `as_secs_f32` 224 · `saturating_duration_since` 224 · `powi` 225

### R078 · `crates/octotype-desktop/src/area.rs:227–249` · `update`

`now` 228 · `if` 229, 234, 243 · `default` 232 · `sample` 236, 242 · `Some` 238 · `abs` 243

### R079 · `crates/octotype-desktop/src/area.rs:276–280` · `dispose`

`if` 277 · `take` 277 · `remove` 278

### R080 · `crates/octotype-desktop/src/area.rs:283–479` · `snapshot`

`obj` 284 · `borrow` 285, 314, 324, 446, 452, 452, 457, 457 · `as_ref` 286, 302, 311 · `get` 287, 450, 465, 476 · `unwrap_or` 289, 328 · `filter` 289 · `map` 289, 332 · `upgrade` 289 · `closure` 292, 293, 302, 313, 331, 333, 417, 455 · `width` 292, 295, 347, 417, 431, 468 · `min` 295, 307, 325, 338, 345, 345 · `if` 296, 298, 309, 315, 320, 336, 337, 339, 353, 365, 370, 383, 386, 398, 411, 416, 432, 434, 435, 445, 452, 457, 465, 467, 476 · `borrow_mut` 301, 354, 360, 447 · `is_none_or` 302 · `contains` 305 · `saturating_sub` 307 · `len` 307, 325, 411 · `is_some_and` 311 · `Some` 314, 378, 477 · `new` 314, 332, 369, 375, 392, 408, 410, 433, 438, 468 · `fade` 316 · `unwrap` 319 · `as_mut` 319 · `is_empty` 320 · `height` 326, 333, 336, 339, 344, 345, 363, 375, 383, 394, 432, 433, 438, 468 · `pixel_size` 327, 366, 390 · `and_then` 328 · `call` 328 · `root` 328 · `compute_point` 332 · `y` 333, 358, 375, 383, 386, 394, 398, 398, 427, 427, 432, 432, 433, 438, 468 · `clamp` 344, 346, 358 · `floor` 344 · `max` 346, 359, 366 · `is_gtk_enable_animations` 349 · `settings` 349 · `x` 352, 354, 417, 417, 431, 431, 433, 438, 467 · `update` 354, 360, 447 · `push_clip` 369, 433, 468 · `set_alpha` 372 · `append_color` 373, 436 · `create_pango_layout` 377 · `set_font_description` 378 · `from_string` 378 · `for` 381 · `enumerate` 381 · `iter` 381 · `set_text` 389 · `to_string` 389 · `save` 391, 407 · `translate` 392, 408 · `append_layout` 396 · `restore` 404, 474 · `half_blind` 412 · `paint` 414, 434, 469 · `partition_point` 417 · `first_visible` 419 · `clone` 422 · `while` 423, 427 · `pop` 441, 470, 475 · `complete` 445 · `from` 449 · `is_some` 452, 452 · `replace` 453 · `add_tick_callback` 455 · `imp` 456 · `is_none` 457, 457, 476 · `set` 458, 477 · `queue_draw` 461 · `draw_cursor` 466 · `now` 477

### R081 · `crates/octotype-desktop/src/area.rs:484–511` · `configure`

`imp` 485, 498 · `set` 486, 487, 488, 499 · `if` 489, 497, 505 · `is_none` 489 · `borrow` 489 · `downgrade` 490 · `replace` 491 · `Some` 491 · `timeout_add_local` 491 · `from_millis` 492 · `closure` 493 · `upgrade` 494 · `has_focus` 497 · `get` 499 · `queue_draw` 500, 510 · `take` 506 · `remove` 508

### R082 · `crates/octotype-desktop/src/area.rs:512–527` · `set_style`

`imp` 513 · `borrow_mut` 514 · `if` 515, 519, 521 · `borrow` 515, 519 · `replace` 516, 520 · `to_owned` 516 · `to_vec` 520 · `as_mut` 521 · `default` 522 · `set` 525 · `queue_draw` 526

### R083 · `crates/octotype-desktop/src/area.rs:528–538` · `extend`

`borrow_mut` 529 · `imp` 529, 533 · `unwrap` 530 · `as_mut` 530 · `push` 531 · `extend` 532 · `chars` 532 · `replace` 533 · `update_property` 534 · `Label` 534 · `call` 535 · `iter` 535 · `queue_draw` 537

### R084 · `crates/octotype-desktop/src/area.rs:539–545` · `set`

`collect` 540 · `iter` 540 · `update_property` 541 · `Label` 541 · `replace` 542, 543 · `imp` 542, 543 · `Some` 542 · `queue_draw` 544

### R085 · `crates/octotype-desktop/src/area.rs:550–652` · `render_profiles_and_carets`

`unwrap` 552, 585, 616, 632, 633, 645 · `init` 552 · `new` 553, 561, 561, 565, 581, 608, 628 · `build` 554 · `default_height` 554 · `default_width` 554 · `child` 554 · `builder` 554 · `default` 559, 565, 567, 608, 622 · `theme` 560 · `clone` 562 · `connect_parsing_error` 563 · `closure` 563 · `set` 563, 565, 608 · `get` 563 · `repeat` 564 · `present` 566 · `while` 568 · `pending` 568 · `iteration` 569 · `assert!` 571, 583, 630, 643 · `for` 573, 575, 577, 602, 603, 610 · `apply` 580, 607 · `snapshot` 582, 629 · `imp` 582, 584, 615, 629, 631 · `borrow` 584, 631 · `as_ref` 585, 632 · `assert_eq!` 586, 587, 594, 635, 636, 638, 639, 641, 646, 650 · `settings` 599 · `is_gtk_enable_animations` 600 · `set_gtk_enable_animations` 601, 649 · `enumerate` 610 · `into_iter` 610 · `borrow_mut` 615 · `as_mut` 616 · `input` 617 · `Some` 621, 626 · `match` 634 · `destroy` 651

### R086 · `crates/octotype-desktop/src/benchmark.rs:2–76` · `schedule`

`timeout_add_local_once` 9, 64 · `from_millis` 9 · `closure` 9, 31, 64 · `get` 10 · `imp` 10, 32 · `quit` 11, 59 · `println!` 14, 28, 54, 66 · `for` 20, 41, 53 · `lines` 20 · `unwrap_or_default` 20 · `read_to_string` 20 · `if` 24, 61 · `starts_with` 24, 24 · `split_whitespace` 25 · `to_lowercase` 26 · `trim_end_matches` 26 · `unwrap` 26, 27, 27, 32, 65, 65 · `next` 26, 27 · `call` 27, 65 · `clone` 32 · `as_ref` 32 · `borrow` 32 · `benchmark_key` 43 · `key` 44, 45 · `empty` 44, 45 · `assert_eq!` 47 · `borrow_mut` 51 · `sort_unstable_by` 52 · `is_some` 61 · `var_os` 61 · `now` 62 · `cpu_ticks` 63 · `from_secs` 64 · `var` 65 · `finish` 70, 73

### R087 · `crates/octotype-desktop/src/benchmark.rs:77–94` · `benchmark_key`

`if` 78 · `match` 86 · `to_owned` 87, 88 · `format!` 89 · `expect` 91 · `from_name` 91 · `assert_eq!` 92

### R088 · `crates/octotype-desktop/src/benchmark.rs:95–106` · `cpu_ticks`

`sum` 96 · `map` 96 · `take` 96 · `skip` 96 · `split_whitespace` 96 · `unwrap` 96, 96, 104 · `rsplit_once` 96 · `read_to_string` 96 · `closure` 104 · `call` 104

### R089 · `crates/octotype-desktop/src/config.rs:36–48` · `default`

Нет отдельных вызовов.

### R090 · `crates/octotype-desktop/src/config.rs:92–120` · `default`

`into` 97 · `new` 98, 99, 116 · `default` 105, 112, 114, 115

### R091 · `crates/octotype-desktop/src/config.rs:122–139` · `dir`

`if` 123 · `get` 123 · `join` 124, 127, 131 · `from` 126 · `expect` 126 · `var_os` 126, 127 · `unwrap_or_else` 127 · `filter` 127 · `map` 127 · `format!` 127 · `closure` 129, 130 · `is_absolute` 129 · `match` 131

### R092 · `crates/octotype-desktop/src/config.rs:141–174` · `load`

`for` 142, 163 · `create_dir_all` 143 · `dir` 143, 145 · `join` 145 · `if` 146, 149 · `is_none` 146 · `get` 146 · `migrate` 147 · `exists` 149 · `default` 150 · `save` 151 · `Ok` 152, 173 · `from_str` 154 · `read_to_string` 154 · `min` 156, 158, 161, 164, 172 · `clamp` 157, 159, 167, 168, 169, 170, 171 · `normalize` 160 · `filter` 162 · `closure` 162 · `len` 162

### R093 · `crates/octotype-desktop/src/config.rs:175–181` · `save`

`dir` 176 · `join` 177, 179 · `format!` 177 · `write` 178 · `to_string_pretty` 178 · `rename` 179 · `Ok` 180

### R094 · `crates/octotype-desktop/src/config.rs:182–184` · `t`

`if` 183

### R095 · `crates/octotype-desktop/src/config.rs:185–187` · `timed`

Нет отдельных вызовов.

### R096 · `crates/octotype-desktop/src/config.rs:188–198` · `rules`

Нет отдельных вызовов.

### R097 · `crates/octotype-desktop/src/config.rs:199–208` · `set_rules`

`min` 200, 203 · `clamp` 202, 204 · `normalize` 207

### R098 · `crates/octotype-desktop/src/config.rs:209–211` · `profile`

Нет отдельных вызовов.

### R099 · `crates/octotype-desktop/src/config.rs:217–221` · `drop`

`if` 218 · `get` 218 · `remove_dir_all` 219

### R100 · `crates/octotype-desktop/src/config.rs:223–228` · `isolate`

`join` 224 · `temp_dir` 224 · `format!` 224 · `create_dir` 225 · `expect` 226 · `set` 226 · `Ok` 227

### R101 · `crates/octotype-desktop/src/config.rs:231–252` · `migrate`

`closure` 232 · `with_file_name` 232 · `dir` 232, 233 · `join` 234, 235, 237, 243 · `old` 235, 243 · `if` 236, 244 · `exists` 236, 244 · `is_file` 236, 244 · `format!` 237, 245 · `copy_legacy` 238 · `hard_link` 239, 247 · `remove_file` 240, 248 · `with_extension` 245 · `copy` 246 · `Ok` 251

### R102 · `crates/octotype-desktop/src/config.rs:255–283` · `legacy_config_keeps_rules_and_defaults_for_display_and_full_text`

`unwrap` 256, 280, 280 · `from_str` 256, 280 · `assert!` 273 · `assert_eq!` 274, 275, 276, 281, 282 · `clone` 277 · `toggle` 278 · `to_string` 280

### R103 · `crates/octotype-desktop/src/controls.rs:4–25` · `persist`

`disk_config` 5 · `get` 6 · `set` 7 · `clone` 8 · `downgrade` 9 · `spawn_blocking` 10 · `closure` 10, 16 · `unwrap` 11 · `lock` 11 · `if` 12, 19 · `Ok` 13 · `map_err` 16 · `save` 16 · `to_string` 16 · `spawn_future_local` 18 · `async` 18 · `upgrade` 20 · `set_text` 22

### R104 · `crates/octotype-desktop/src/controls.rs:26–33` · `disk_config`

`clone` 27 · `borrow` 27 · `if` 28 · `then_some` 31 · `get` 31, 31 · `rules` 31

### R105 · `crates/octotype-desktop/src/controls.rs:34–61` · `update`

`is_some_and` 35 · `closure` 35 · `borrow` 36, 41 · `replace` 37, 52 · `rules` 40 · `get` 40 · `unwrap` 41 · `as_ref` 41 · `imp` 41 · `apply` 51 · `persist` 53 · `rebuild` 54 · `if` 55 · `next` 56 · `refresh` 58 · `grab_focus` 60

### R106 · `crates/octotype-desktop/src/controls.rs:62–202` · `rebuild`

`upgrade` 63, 69, 102, 108, 114, 115, 122, 123, 127, 137, 138, 149, 160, 160, 165 · `new` 66, 68, 196 · `clone` 66, 140, 151 · `borrow` 66, 117, 126, 170 · `downgrade` 67, 100, 106, 112, 120, 125, 134, 135, 144, 153 · `closure` 68, 101, 107, 113, 121, 126, 136, 145, 155, 157 · `if` 69, 96, 102, 108, 114, 122, 127, 137, 146, 164, 180, 192, 193 · `update` 70, 128 · `icon` 73, 77, 81, 85 · `t` 75, 79, 81, 82, 84, 85, 181, 183, 185 · `button` 82, 86 · `add_css_class` 83 · `set_tooltip_text` 84 · `Some` 84, 89, 198 · `header` 87 · `deck` 88 · `set` 89, 190, 199 · `imp` 89, 170 · `while` 90 · `first_child` 90 · `remove` 91, 194 · `append` 93, 94, 97, 197 · `fade` 95 · `full` 97 · `connect_clicked` 101, 107, 113, 121, 136, 145 · `toggle_zen` 103 · `advance` 109 · `show` 117 · `editor` 126 · `for` 133 · `settings` 140 · `is_sensitive` 146 · `profile` 150 · `active_config` 150, 169 · `set_sensitive` 152, 163 · `spawn_future_local` 154 · `async` 154 · `spawn_blocking` 155 · `and_then` 156 · `open` 156 · `join` 156 · `dir` 156 · `stats` 157, 167 · `unwrap` 170, 186 · `as_ref` 170 · `set_text` 174, 180, 185 · `replace` 178, 198 · `vec!` 178 · `get` 179, 196 · `set_visible` 186 · `parent` 186 · `take` 193 · `set_reveal_child` 201

### R107 · `crates/octotype-desktop/src/controls.rs:203–212` · `advance`

`if` 204, 205, 209 · `is_visible` 204 · `is_sensitive` 205 · `set_visible` 206 · `grab_focus` 208 · `get` 209 · `next` 210

### R108 · `crates/octotype-desktop/src/history.rs:8–128` · `detail`

`modal` 9 · `unwrap_or` 10 · `copied` 10, 68 · `get` 10 · `modes` 10 · `if` 11, 27, 30, 31, 46, 61, 67, 80, 85 · `append` 12, 16, 60, 62, 78, 105, 113, 119 · `label` 12, 16, 58, 62, 78, 81, 113, 119 · `format!` 13, 17, 29, 32, 34, 41, 53, 63, 78 · `push_str` 32, 34, 41, 53 · `join` 47 · `call` 47, 73 · `filter_map` 47 · `enumerate` 47, 84 · `iter` 47, 68, 73 · `closure` 50, 72 · `then_some` 50 · `set_wrap` 59, 102 · `is_empty` 67 · `fold` 68 · `collect` 69 · `map` 69 · `chunks` 69 · `div_ceil` 71 · `len` 71, 73 · `min` 75 · `round` 75 · `new` 82 · `resolved` 83 · `for` 84 · `char_indices` 84 · `is_err` 85 · `binary_search` 85 · `new_foreground` 88 · `red` 89 · `green` 90 · `blue` 91 · `set_start_index` 93, 97 · `set_end_index` 94, 98 · `len_utf8` 94, 98 · `insert` 95, 99 · `new_underline` 96 · `set_attributes` 101 · `Some` 101 · `set_wrap_mode` 103 · `set_selectable` 104 · `build` 106 · `hscrollbar_policy` 106 · `min_content_height` 106 · `child` 106 · `builder` 106 · `t` 114, 120 · `present` 127

### R109 · `crates/octotype-desktop/src/history.rs:130–198` · `show`

`modal` 131 · `t` 131, 140, 163, 170 · `new` 132, 142, 142, 144 · `set_selection_mode` 133 · `build` 134 · `vexpand` 134 · `min_content_height` 134 · `child` 134 · `builder` 134 · `append` 139, 141, 169, 192 · `button` 140, 179 · `downgrade` 143 · `clone` 144, 149, 150, 151, 152, 153, 186, 186 · `connect_clicked` 145, 187 · `closure` 145, 156, 157, 187 · `set_sensitive` 146, 164, 175 · `get` 147, 178 · `spawn_future_local` 155 · `async` 155 · `spawn_blocking` 156 · `and_then` 157 · `open` 157 · `join` 157 · `dir` 157 · `runs` 157 · `match` 160 · `set_label` 163 · `if` 168, 188 · `is_empty` 168 · `label` 169 · `set_visible` 174 · `len` 174 · `for` 176 · `set` 177 · `unwrap_or` 178 · `copied` 178 · `modes` 178 · `format!` 179 · `add_css_class` 185 · `upgrade` 188 · `detail` 189 · `emit_clicked` 196 · `present` 197

### R110 · `crates/octotype-desktop/src/lesson.rs:8–18` · `corpus`

`if` 9 · `map` 10 · `ok` 10 · `current_exe` 10 · `closure` 12, 16, 16, 17 · `with_file_name` 12 · `unwrap_or_else` 13 · `find_map` 13 · `chain` 13, 13 · `once` 13 · `join` 13, 16 · `dir` 13 · `from` 15 · `filter` 16 · `open` 16 · `is_some` 16 · `word` 16 · `builtin` 17

### R111 · `crates/octotype-desktop/src/lesson.rs:19–47` · `selector`

`new` 20 · `corpus` 21 · `call` 22 · `map` 22 · `values` 22 · `closure` 22, 36, 39, 42, 43 · `if` 27, 29 · `alphabet` 28 · `count` 34 · `take_while` 34 · `chars` 34, 42, 43 · `is_some_and` 37 · `get` 37 · `code` 38 · `risk` 39 · `sqrt` 39 · `fold` 42 · `take` 42 · `unwrap` 43 · `position` 43

### R112 · `crates/octotype-desktop/src/lesson.rs:48–151` · `passage`

`match` 49 · `if` 141 · `Err` 142 · `into` 142 · `Ok` 145 · `format!` 145

### R113 · `crates/octotype-desktop/src/lesson.rs:152–169` · `join_words`

`with_capacity` 154 · `for` 155 · `enumerate` 155 · `if` 156, 160 · `push` 157, 162, 163 · `push_str` 159 · `match` 161

### R114 · `crates/octotype-desktop/src/lesson.rs:171–177` · `punctuate`

`if` 172 · `join_words` 173 · `split_whitespace` 173 · `len` 173

### R115 · `crates/octotype-desktop/src/lesson.rs:179–257` · `create`

`match` 187 · `generate` 188 · `join_words` 189, 243 · `split_whitespace` 189, 238, 245 · `len` 189, 209, 246, 246 · `if` 191, 216, 222, 231, 233, 240, 251 · `wrapping_add` 208 · `to_owned` 209 · `open` 212 · `join` 212 · `dir` 212 · `reserve` 213 · `profile` 215 · `selector` 225 · `create` 226 · `passage` 228 · `timed` 233 · `take` 238 · `block` 239 · `now` 239 · `count` 239 · `clone` 239 · `is_empty` 240, 251 · `punctuate` 241 · `chain` 245 · `Err` 252 · `into` 252 · `new` 254 · `matches!` 255 · `Ok` 256

### R116 · `crates/octotype-desktop/src/lesson.rs:263–273` · `unseen_banks`

`for` 264, 266, 267 · `new` 265 · `assert!` 268, 271

### R117 · `crates/octotype-desktop/src/lesson.rs:275–300` · `generate_each_mode`

`unwrap` 276, 284, 287 · `isolate` 276 · `for` 277, 278 · `enumerate` 278 · `iter` 278 · `default` 282, 285 · `create_dir_all` 284 · `dir` 284 · `selector` 286 · `create` 287 · `assert!` 288, 291 · `assert_eq!` 289 · `if` 290

### R118 · `crates/octotype-desktop/src/lesson.rs:304–329` · `reserve_limit_punctuation_and_unicode_spaces`

`default` 308, 310 · `selector` 311 · `unwrap` 313, 327 · `create` 313, 327 · `assert_eq!` 321, 325, 328

### R119 · `crates/octotype-desktop/src/main.rs:27–32` · `now`

`as_secs` 28 · `unwrap_or_default` 28 · `duration_since` 28 · `now` 28

### R120 · `crates/octotype-desktop/src/main.rs:33–35` · `layout_mismatch`

`is_alphabetic` 34 · `is_ascii` 34 · `code` 34

### R121 · `crates/octotype-desktop/src/main.rs:37–42` · `latin_and_cyrillic`

`assert!` 38, 39

### R122 · `crates/octotype-desktop/src/main.rs:86–99` · `toggle_zen`

`set` 87 · `get` 87, 88, 89, 93, 95 · `set_reveal_child` 88 · `if` 89, 95 · `fade` 90 · `for` 92 · `filter_map` 92 · `iter` 92 · `closure` 92 · `upgrade` 92 · `set_visible` 93 · `refresh` 96 · `grab_focus` 98

### R123 · `crates/octotype-desktop/src/main.rs:100–190` · `refresh`

`if` 101, 112, 113, 114, 120, 124, 129, 133, 136, 141, 166, 177, 179 · `get` 101, 108, 121, 125, 136 · `borrow` 104, 107, 120 · `imp` 104 · `unwrap` 105 · `as_ref` 105 · `complete` 109 · `replace` 112, 122 · `Some` 112, 112 · `parent` 114 · `set_opacity` 115, 117, 118 · `copied` 121 · `light` 122 · `timed` 124 · `min` 125 · `len` 127 · `fraction` 129 · `set_fraction` 130 · `set_changed` 132, 180, 182, 188 · `format!` 132, 167, 184 · `refresh_meters` 134 · `rules` 136 · `t` 137, 142, 145, 149, 153, 154, 158, 163 · `match` 144 · `safe` 149 · `matches!` 166 · `set_text` 167 · `weak` 178 · `is_empty` 179

### R124 · `crates/octotype-desktop/src/main.rs:191–220` · `refresh_meters`

`if` 192, 195, 201, 209 · `into` 193, 193, 193, 205 · `timed` 195 · `saturating_sub` 196 · `from` 196 · `get` 196 · `safe` 203 · `format!` 207, 210, 212, 214 · `for` 217 · `zip` 217 · `iter` 217 · `set_changed` 218

### R125 · `crates/octotype-desktop/src/main.rs:221–223` · `micros`

`as_micros` 222 · `elapsed` 222

### R126 · `crates/octotype-desktop/src/main.rs:224–227` · `timed`

`get` 225

### R127 · `crates/octotype-desktop/src/main.rs:228–232` · `active_config`

`clone` 229 · `borrow` 229 · `set_rules` 230 · `get` 230

### R128 · `crates/octotype-desktop/src/main.rs:233–237` · `complete`

`borrow` 234 · `imp` 234 · `unwrap` 235 · `as_ref` 235 · `timed` 236 · `complete` 236

### R129 · `crates/octotype-desktop/src/main.rs:238–287` · `batch`

`borrow_mut` 239 · `imp` 239 · `as_mut` 240 · `get` 241, 253 · `borrow` 243, 276, 277, 284 · `if` 244, 247, 254, 257, 259, 268, 272, 275, 280, 283 · `is_empty` 244, 248 · `matches!` 249 · `new` 253 · `take` 253 · `timed` 257 · `then_some` 264, 265 · `Some` 269, 273, 284, 286 · `collect` 269 · `iter` 269 · `checkpoint` 273 · `as_ref` 276 · `clone` 277, 284 · `micros` 278 · `clear` 281 · `rules` 283

### R130 · `crates/octotype-desktop/src/main.rs:288–311` · `flush`

`borrow` 289, 294 · `complete` 293 · `get` 294 · `batch` 295 · `if` 298, 299, 302 · `is_err` 299 · `drain` 299 · `eprintln!` 300 · `send` 302 · `borrow_mut` 305 · `imp` 305 · `unwrap` 306 · `as_mut` 306 · `extend` 308 · `map` 308 · `into_iter` 308 · `closure` 308 · `set_text` 309

### R131 · `crates/octotype-desktop/src/main.rs:312–390` · `schedule`

`if` 313, 318, 320, 330, 344, 351, 354, 356, 366, 368, 372, 377, 380, 382 · `replace` 313, 377 · `downgrade` 316, 378 · `idle_add_local_once` 317 · `closure` 317, 379 · `upgrade` 318, 380 · `set` 319, 381 · `get` 320, 347, 382 · `borrow_mut` 323, 343 · `as_mut` 324 · `borrow` 327 · `imp` 327 · `unwrap` 328 · `as_ref` 328 · `take` 329, 367 · `matches!` 331 · `safe` 342 · `min` 347 · `saturating_sub` 349 · `count` 349 · `split_whitespace` 349 · `for` 350 · `pick` 354 · `now` 354 · `is_empty` 356, 368 · `push` 357 · `push_str` 359 · `timed` 363 · `len` 363 · `drop` 364, 365 · `extend` 369 · `punctuate` 369 · `active_config` 369 · `complete` 372 · `next` 373 · `refresh` 376 · `timeout_add_local_once` 379 · `from_millis` 379 · `flush` 383

### R132 · `crates/octotype-desktop/src/main.rs:391–393` · `next`

`prepare` 392

### R133 · `crates/octotype-desktop/src/main.rs:394–530` · `prepare`

`if` 395, 396, 407, 418, 430, 446, 453, 456, 462, 470, 474, 489, 495, 500, 503, 508, 511 · `replace` 395, 486, 487 · `set` 397, 401, 402, 433, 442, 488, 492, 493 · `get` 401 · `set_sensitive` 403, 434, 494, 499, 525 · `active_config` 404 · `clone` 405, 440 · `borrow` 405, 413, 440 · `complete` 406 · `set_visible` 408, 435, 522, 526 · `batch` 411 · `sender` 413 · `unwrap` 413, 414, 417 · `as_ref` 413 · `take` 414, 438, 441, 495 · `borrow_mut` 416, 501 · `imp` 416 · `as_mut` 417 · `set_label` 420, 524 · `format!` 420 · `parent` 430 · `set_opacity` 431 · `fade` 436, 490 · `downgrade` 443 · `spawn_blocking` 444 · `closure` 444, 449, 454, 458, 459, 473, 475 · `channel` 447 · `Some` 448, 450, 487 · `map_err` 449, 454, 457, 459, 466, 475 · `send` 449 · `reset` 454 · `to_string` 454, 458, 459, 473 · `default` 455 · `profile` 456, 456, 459 · `open` 457 · `join` 457 · `dir` 457 · `load` 459 · `rules` 461, 461, 477 · `selector` 463 · `create` 466 · `recv` 475 · `Ok` 477 · `spawn_future_local` 479 · `async` 479 · `upgrade` 481 · `match` 484, 517 · `now` 492 · `prepare` 496 · `rebuild` 504 · `persist` 505 · `refresh` 507 · `set_text` 509, 512, 521 · `grab_focus` 514 · `into` 519 · `eprintln!` 523

### R134 · `crates/octotype-desktop/src/main.rs:531–636` · `key`

`if` 532, 536, 543, 552, 555, 560, 570, 586, 589, 592, 599, 604, 613, 615, 624, 628, 631 · `get` 532, 557, 570, 590, 594, 599, 599, 608 · `is_visible` 532 · `now` 535, 587 · `Some` 537 · `filter` 539 · `to_unicode` 539 · `closure` 539, 595 · `is_control` 539 · `borrow_mut` 541, 602, 632 · `imp` 541, 602, 625 · `as_mut` 542, 603 · `is_none` 543 · `matches!` 544 · `complete` 552, 589 · `timed` 552, 570, 592 · `layout_mismatch` 558 · `set_text` 560 · `blur` 565 · `as_micros` 569 · `duration_since` 569 · `elapsed_at` 570, 609 · `from` 570, 608 · `input` 575 · `into_glib` 579 · `bits` 580 · `set` 587, 590, 605, 625 · `is_whitespace` 589 · `replace` 592 · `downgrade` 593 · `timeout_add_local` 595 · `from_millis` 595 · `upgrade` 596 · `unwrap` 603 · `min` 609 · `micros` 609 · `drop` 614 · `next` 616 · `refresh` 619 · `queue_draw` 626 · `len` 628 · `schedule` 629 · `push` 632 · `as_secs_f64` 634 · `elapsed` 634

### R135 · `crates/octotype-desktop/src/main.rs:638–956` · `run`

`join` 641 · `dir` 641 · `open` 642 · `load` 643 · `profile` 643, 645, 669 · `selector` 644 · `resume` 645 · `now` 647, 812, 815 · `new` 649, 650, 671, 686, 688, 701, 705, 708, 722, 740, 751, 756, 772, 774, 783, 794, 801, 802, 803, 804, 805, 809, 810, 813, 814, 816, 817, 818, 819, 820, 824, 827, 828, 831, 834, 834, 851, 852 · `is_some` 651 · `if` 652, 658, 668, 676, 691, 731, 732, 764, 838, 844, 847, 864, 882, 917, 933, 936, 940, 943, 947 · `Some` 653, 706, 707, 715, 716, 758, 785, 809, 819 · `take` 656, 946 · `clone` 659, 790, 792, 854, 856, 875, 910, 915, 923, 934, 934 · `restore` 661 · `matches!` 665 · `unwrap_or_default` 669 · `cached` 669 · `create` 673 · `save` 678, 950 · `build` 680, 724 · `icon_name` 680 · `default_height` 680 · `default_width` 680 · `title` 680 · `builder` 680, 724 · `set_focusable` 687 · `downgrade` 689, 729, 795, 832, 836, 855 · `connect_pressed` 690 · `closure` 690, 720, 730, 743, 832, 837, 857, 873, 911, 916, 924 · `upgrade` 691, 731, 838, 859 · `grab_focus` 692, 890, 931 · `add_controller` 695, 913 · `set_vexpand` 696, 754, 757 · `set_size_request` 697 · `set_overflow` 698 · `set` 699 · `theme` 700 · `set_margin_start` 702 · `set_margin_end` 703 · `set_margin_bottom` 704 · `set_child` 706, 707, 715, 716, 758, 785 · `set_valign` 709, 753, 768 · `set_halign` 710, 723, 741, 762 · `set_margin_top` 711, 721 · `set_can_target` 712 · `revealer` 713, 714, 784 · `label` 715, 716, 742, 742, 742, 744, 775, 779 · `append` 717, 718, 739, 747, 748, 755, 759, 771, 773, 780, 781, 782, 786 · `add_overlay` 719, 769 · `connect_fullscreened_notify` 720 · `set_reveal_child` 720 · `is_fullscreen` 720, 882 · `hscrollbar_policy` 724 · `vscrollbar_policy` 724 · `child` 724, 764 · `connect_changed` 730 · `hadjustment` 730 · `page_size` 732 · `add_css_class` 733, 761 · `remove_css_class` 735 · `from_fn` 743 · `set_width_chars` 745 · `set_xalign` 746, 776 · `set_height_request` 752 · `button` 760 · `set_visible` 763 · `call` 764 · `set_wrap` 765 · `set_justify` 766 · `set_measure_overlay` 770 · `set_hexpand` 777 · `set_ellipsize` 778 · `upcast` 788, 789, 790, 791, 792 · `default` 797, 806, 823, 953 · `rules` 801 · `continuing` 809 · `collect` 832 · `map` 832 · `iter` 832, 865 · `connect_clicked` 837 · `advance` 839, 879, 903 · `rebuild` 842 · `refresh` 843 · `set_text` 845, 848 · `t` 849 · `connect_key_pressed` 857 · `unwrap` 859, 865, 918, 946, 948, 953 · `match` 860 · `contains` 862, 892 · `get` 864, 943, 947 · `position` 865 · `borrow` 875, 940 · `emit_clicked` 876 · `is_visible` 879 · `toggle_zen` 880 · `unfullscreen` 883 · `fullscreen` 885 · `quit` 892, 925 · `has_focus` 894 · `intersects` 895 · `key` 904, 911 · `connect_key_released` 911 · `connect_is_active_notify` 916 · `is_active` 917 · `blur` 918 · `as_mut` 918 · `borrow_mut` 918 · `imp` 918 · `connect_close_request` 924 · `elapsed` 929, 932 · `present` 930 · `schedule` 934 · `complete` 936 · `next` 937 · `run` 939 · `is_empty` 940 · `Err` 941 · `into` 941 · `flush` 944 · `close` 946 · `lock` 948 · `disk_config` 950 · `destroy` 952 · `style_context_remove_provider_for_display` 953 · `Ok` 955

### R136 · `crates/octotype-desktop/src/main.rs:957–1007` · `main`

`now` 958 · `collect` 959 · `args` 959 · `is_some_and` 960 · `get` 960, 967, 975 · `closure` 960, 982 · `if` 961, 967, 987, 991, 996, 999, 1001 · `Some` 962, 981 · `isolate` 962 · `load` 966 · `open` 970, 990, 1000 · `join` 970, 990, 1000 · `dir` 970, 990, 1000 · `match` 971 · `as_str` 971 · `export` 972 · `stdout` 972 · `backup` 973 · `new` 975 · `ok_or` 975 · `Err` 977 · `into` 977 · `Ok` 979 · `set_prgname` 981 · `map_err` 982 · `init` 982 · `set_application_name` 983 · `for_display` 984 · `unwrap` 984 · `default` 984 · `add_search_path` 985 · `clone` 986, 988 · `take` 987 · `set_rules` 989 · `is_some` 991 · `resume` 991, 1001 · `profile` 991, 1001 · `is_none` 1001 · `run` 1006

### R137 · `crates/octotype-desktop/src/options.rs:5–121` · `controls`

`new` 6, 11, 12, 37, 59, 59, 62, 63, 71 · `set_halign` 7 · `build` 8 · `label` 8, 38, 55, 57, 65 · `builder` 8 · `t` 9, 26, 28, 31, 32, 33, 34, 35, 55, 57 · `from_strings` 13, 60 · `set_selected` 15, 61 · `with_rgba` 16 · `resolved` 16 · `closure` 17, 71, 78, 79, 82, 82, 84, 85, 97, 98, 112, 113 · `with_range` 18 · `set_value` 19 · `into` 19, 86 · `set_width_chars` 20 · `spin` 23, 24, 25, 53, 54 · `with_label` 26, 28, 50 · `set_active` 27, 29, 51 · `for` 30, 92, 110 · `call` 31 · `upcast_ref` 32, 33, 34, 35 · `set_hexpand` 39 · `set_xalign` 40, 66 · `append` 41, 42, 43, 45, 46, 49, 52, 55, 56, 57, 58, 67, 68, 69, 70 · `set_child` 47 · `Some` 47, 48 · `set_popover` 48 · `clone` 59, 75, 77, 81, 83, 88, 96, 111 · `set_homogeneous` 64 · `borrow_mut` 72 · `edit` 73 · `save` 75 · `connect_selected_notify` 78, 82 · `f` 79, 82, 85, 98, 113 · `selected` 79, 82 · `connect_color_set` 84 · `insert` 86 · `hex` 86 · `rgba` 86 · `if` 87 · `enumerate` 92, 110 · `into_iter` 92, 110 · `connect_value_changed` 97 · `value_as_int` 99 · `match` 100, 113 · `connect_toggled` 112 · `is_active` 114, 115, 116

### R138 · `crates/octotype-desktop/src/palette.rs:246–248` · `parse`

`filter` 247 · `ok` 247 · `parse` 247 · `closure` 247 · `alpha` 247

### R139 · `crates/octotype-desktop/src/palette.rs:249–257` · `hex`

`closure` 250 · `round` 250 · `format!` 251

### R140 · `crates/octotype-desktop/src/palette.rs:258–274` · `resolved`

`collect` 259 · `map` 259 · `iter` 259 · `closure` 261, 269, 270, 271 · `match` 262 · `unwrap_or_else` 267 · `or_else` 267 · `and_then` 267 · `get` 267 · `parse` 269, 270, 271 · `unwrap` 271

### R141 · `crates/octotype-desktop/src/palette.rs:275–288` · `stylesheet`

`include_str!` 276 · `collect` 277 · `map` 277 · `zip` 277 · `iter` 277 · `closure` 280 · `hex` 280 · `with_capacity` 282 · `len` 282 · `for` 284 · `enumerate` 284 · `split` 284 · `push_str` 285 · `if` 285

### R142 · `crates/octotype-desktop/src/palette.rs:289–299` · `apply`

`resolved` 290 · `stylesheet` 291 · `configure` 292 · `set_style` 293 · `load_from_data` 298

### R143 · `crates/octotype-desktop/src/palette.rs:300–309` · `theme`

`new` 301 · `apply` 302 · `style_context_add_provider_for_display` 303 · `unwrap` 304 · `default` 304

### R144 · `crates/octotype-desktop/src/palette.rs:310–316` · `snapshot_colors`

`collect` 311 · `map` 311 · `zip` 311 · `iter` 311 · `resolved` 313 · `closure` 314 · `to_owned` 314 · `hex` 314

### R145 · `crates/octotype-desktop/src/palette.rs:317–593` · `editor`

`modal` 324 · `t` 324, 330, 339, 343, 344, 345, 363, 370, 375, 381, 433, 501, 569 · `new` 325, 325, 331, 335, 337, 347, 357, 365, 366, 366, 367, 367, 369, 376, 431, 440 · `clone` 325, 335, 389, 390, 391, 392, 393, 394, 437, 438, 439, 449, 450, 459, 460, 475, 491, 492, 493, 494, 519, 531, 539, 539, 539, 555 · `build` 326, 423 · `row_spacing` 326 · `column_spacing` 326 · `builder` 326, 423 · `button` 330, 343, 344, 345, 363, 433 · `for` 332, 349, 368, 443, 490 · `append` 333, 355, 359, 360, 361, 362, 396, 397, 398, 430, 434, 435, 436, 525, 553 · `Some` 335, 339, 381, 567, 583 · `set_selected` 336, 526, 535 · `map_or` 336, 498 · `closure` 336, 383, 400, 402, 440, 451, 462, 495, 499, 512, 532, 540, 545, 554, 567 · `len` 336, 402, 465, 465, 473, 523, 523, 537, 583 · `set_max_length` 338, 378 · `set_placeholder_text` 339 · `if` 340, 384, 403, 404, 405, 412, 414, 465, 468, 474, 484, 497, 505, 546, 557, 558, 561, 580, 588 · `set_text` 341, 379, 385, 444, 478, 482, 569 · `set_sensitive` 346, 410, 485 · `is_some` 346, 485, 557 · `set_hexpand` 348, 358, 372 · `call` 350 · `upcast_ref` 351, 352, 353 · `add_css_class` 364, 380, 406 · `enumerate` 368, 563 · `zip` 368, 443 · `iter` 368, 443, 512, 563 · `resolved` 368, 443 · `label` 370, 551 · `set_xalign` 371 · `with_rgba` 373 · `set_use_alpha` 374 · `set_title` 375 · `set_width_chars` 377 · `hex` 379, 385, 416, 444 · `set_tooltip_text` 381 · `downgrade` 382, 461, 544, 550 · `connect_color_set` 383 · `upgrade` 384, 484, 546, 588 · `rgba` 385 · `attach` 399 · `connect_changed` 400 · `text` 401, 507, 508, 510, 556 · `filter` 402 · `parse` 402 · `starts_with` 402 · `has_css_class` 403 · `is_none` 403, 404, 405, 506, 558 · `set` 404, 442, 446 · `get` 404, 410, 414 · `remove_css_class` 408 · `set_rgba` 413 · `borrow_mut` 415, 452, 464, 496, 536 · `insert` 416 · `into` 416 · `apply` 417, 447, 541 · `push` 421, 518, 584 · `max_content_height` 423 · `propagate_natural_height` 423 · `min_content_height` 423 · `hscrollbar_policy` 423 · `child` 423 · `set_halign` 432 · `borrow` 441, 533, 534, 555 · `connect_clicked` 451, 495, 532, 545, 554 · `clear` 453, 454, 455, 471, 472, 481 · `drop` 456, 487, 524 · `r` 457 · `connect_selected_notify` 462 · `selected` 463 · `snapshot_colors` 469, 516, 578 · `checked_sub` 473 · `reload` 488 · `as_str` 499, 562 · `format!` 504, 514, 559 · `is_empty` 507, 557, 557, 558, 561 · `trim` 507, 508, 510, 556 · `contains` 508, 562 · `to_owned` 510, 556 · `while` 512 · `any` 512, 563 · `grab_focus` 527 · `select_region` 528 · `remove` 536, 537 · `connect_close_request` 540 · `close` 547 · `set_wrap` 552 · `save` 587 · `destroy` 589 · `present` 592

### R146 · `crates/octotype-desktop/src/palette.rs:596–622` · `palettes_and_legacy_settings`

`unwrap` 597, 619, 619 · `from_str` 597, 619 · `for` 598, 605, 609 · `len` 598 · `resolved` 600 · `assert_eq!` 601, 602, 603, 608, 620, 621 · `to_owned` 604 · `include_str!` 604 · `zip` 605 · `iter` 605 · `replace` 606 · `format!` 606 · `hex` 606 · `assert!` 610 · `insert` 617, 618 · `into` 617, 617, 618, 618 · `to_string` 619

### R147 · `crates/octotype-desktop/src/reset.rs:8–10` · `exact`

Нет отдельных вызовов.

### R148 · `crates/octotype-desktop/src/reset.rs:11–80` · `dialog`

`modal` 12 · `set_default_width` 13 · `label` 14, 20, 23 · `set_wrap` 18 · `append` 19, 20, 22, 36, 60 · `button` 21, 27, 53 · `set_selectable` 24 · `new` 25 · `set_placeholder_text` 26 · `Some` 26 · `add_css_class` 28 · `set_sensitive` 29, 50 · `for` 30 · `call` 31 · `upcast_ref` 32, 33 · `set_visible` 35, 41, 42, 43, 44 · `clone` 38, 39 · `connect_clicked` 40, 55, 64 · `closure` 40, 48, 55, 64 · `grab_focus` 45, 79 · `downgrade` 47, 54, 61, 62, 63 · `connect_changed` 48 · `if` 49, 56, 65, 68, 69, 72 · `upgrade` 49, 56, 68, 69, 72 · `exact` 50, 65 · `text` 50, 65 · `close` 57 · `is_visible` 65 · `destroy` 70, 73 · `prepare` 75 · `present` 78

### R149 · `crates/octotype-desktop/src/reset.rs:82–94` · `confirmation_requires_exact_text`

`assert!` 83, 92 · `for` 84 · `into` 85 · `to_lowercase` 86 · `format!` 87, 88 · `replace` 89, 90

### R150 · `crates/octotype-desktop/src/toolbar.rs:8–16` · `tool`

`button` 9 · `add_css_class` 10, 12 · `if` 11 · `set_valign` 14

### R151 · `crates/octotype-desktop/src/toolbar.rs:17–30` · `action`

`clone` 23, 24, 26 · `connect_clicked` 25 · `closure` 25 · `update` 27 · `change` 28

### R152 · `crates/octotype-desktop/src/toolbar.rs:31–55` · `icon`

`from_icon_name` 32 · `add_css_class` 33, 34 · `set_tooltip_text` 35 · `Some` 35, 49 · `update_property` 36 · `Label` 36 · `set_valign` 37 · `if` 38, 51 · `new` 39 · `set_size_request` 40 · `set_draw_func` 41 · `closure` 41 · `color` 42 · `style_context` 42 · `set_source_rgb` 43 · `red` 43 · `green` 43 · `blue` 43 · `for` 44 · `rectangle` 45 · `fill` 47 · `set_child` 49 · `call` 51 · `child` 51 · `set_pixel_size` 52

### R153 · `crates/octotype-desktop/src/toolbar.rs:56–61` · `divider`

`new` 57 · `set_margin_top` 58 · `set_margin_bottom` 59 · `append` 60

### R154 · `crates/octotype-desktop/src/toolbar.rs:62–88` · `header`

`new` 70 · `set_halign` 71 · `set_margin_top` 72 · `from_icon_name` 73 · `set_pixel_size` 74 · `append` 75, 76, 79, 80, 81, 82, 83, 86 · `label` 76 · `tool` 77 · `t` 77, 84 · `action` 78 · `closure` 78 · `icon` 84 · `set_widget_name` 85

### R155 · `crates/octotype-desktop/src/toolbar.rs:89–267` · `deck`

`new` 96, 98, 99, 100, 263 · `add_css_class` 97, 101, 134, 137, 164, 170, 219 · `for` 102, 121, 182, 243 · `t` 102, 102, 113, 123, 124, 125, 132, 149, 168, 196, 209, 211, 218, 252 · `tool` 103, 112, 127, 141, 183, 195, 251 · `timed` 103, 175 · `action` 104, 114, 128, 150, 166, 172, 184, 253 · `closure` 104, 114, 128, 150, 166, 172, 184, 205, 224, 253 · `append` 108, 110, 120, 129, 138, 158, 167, 173, 174, 193, 217, 220, 241, 257, 261, 263, 264 · `divider` 111, 140, 242 · `if` 112, 116, 131, 143, 151, 163, 169, 176, 181, 186, 199, 208, 225, 231, 262 · `set_tooltip_text` 113, 149, 252 · `Some` 113, 149, 252 · `set_label` 131, 200 · `contains` 131, 197, 199 · `modes` 135 · `icon` 159, 168 · `to_string` 183 · `format!` 200 · `clone` 202, 203, 221, 222, 228 · `downgrade` 204, 223 · `connect_clicked` 205, 224 · `modal` 206 · `unwrap` 207 · `upgrade` 207, 225 · `set_default_width` 214 · `with_range` 215 · `set_value` 216 · `button` 218 · `destroy` 226 · `value_as_int` 230 · `cb` 237 · `present` 239 · `set_halign` 259, 260

### R156 · `crates/octotype-desktop/src/toolbar.rs:269–310` · `full`

`new` 270, 273, 274 · `add_css_class` 271, 272 · `for` 275, 279, 293 · `set_halign` 276 · `append` 277, 287, 289, 307 · `enumerate` 279, 293 · `iter` 279 · `tool` 280, 301 · `if` 281, 286 · `set_sensitive` 282 · `set_tooltip_text` 283 · `Some` 283 · `action` 285, 302 · `closure` 285, 302 · `toggle` 285 · `divider` 292 · `into_iter` 293 · `match` 302

### R157 · `crates/octotype-desktop/src/ui.rs:4–8` · `label`

`new` 5 · `Some` 5 · `add_css_class` 6

### R158 · `crates/octotype-desktop/src/ui.rs:9–13` · `set_changed`

`if` 10 · `as_str` 10 · `text` 10 · `set_text` 11

### R159 · `crates/octotype-desktop/src/ui.rs:14–16` · `button`

`with_label` 15

### R160 · `crates/octotype-desktop/src/ui.rs:22–76` · `new`

`new` 23, 25, 32 · `set_halign` 24, 33, 71 · `if` 26, 36, 42, 44, 68 · `for` 31, 34 · `enumerate` 34 · `chars` 34 · `label` 35, 69 · `to_string` 35 · `to_uppercase` 35 · `unwrap_or_default` 37 · `copied` 37 · `get` 37 · `code` 39 · `add_css_class` 42, 57 · `risk` 44 · `set_tooltip_text` 49 · `Some` 49 · `format!` 49 · `saturating_sub` 60 · `from` 60 · `starts_with` 60 · `append` 63, 66, 72 · `push` 64, 73 · `is_none` 68 · `set_size_request` 70

### R161 · `crates/octotype-desktop/src/ui.rs:77–90` · `light`

`map` 78, 78 · `if` 79, 83, 86 · `for` 82 · `Some` 83, 86 · `code` 83, 86 · `remove_css_class` 84 · `add_css_class` 87

### R162 · `crates/octotype-desktop/src/ui.rs:92–97` · `weak`

`join` 93 · `call` 93 · `filter_map` 93 · `closure` 94 · `map` 94 · `weakest` 94

### R163 · `crates/octotype-desktop/src/ui.rs:98–130` · `modal`

`build` 99 · `default_width` 99 · `destroy_with_parent` 99 · `modal` 99 · `transient_for` 99 · `title` 99 · `builder` 99 · `new` 106, 115 · `for` 107 · `f` 113 · `downgrade` 116 · `connect_key_pressed` 117 · `closure` 117 · `if` 118 · `upgrade` 119 · `close` 121 · `add_controller` 126 · `set_child` 127 · `Some` 127 · `fade` 128

### R164 · `crates/octotype-desktop/src/ui.rs:131–194` · `stats`

`modal` 132 · `t` 132, 146, 147, 148, 184 · `append` 133, 150, 160, 170, 181, 183, 188, 189 · `label` 133, 150, 170, 181, 183, 189 · `format!` 134, 151, 171, 181, 190 · `new` 143, 188 · `set_homogeneous` 144 · `for` 145 · `zip` 145 · `iter` 145, 162, 163, 169 · `closure` 161, 165, 169, 169 · `fold` 162 · `copied` 162 · `call` 163 · `map` 163, 169 · `if` 168 · `first` 168 · `spark` 169 · `collect` 169 · `rev` 169 · `Some` 188 · `present` 193

### R165 · `crates/octotype-desktop/src/ui.rs:195–231` · `modes`

`if` 196

### R166 · `crates/octotype-desktop/src/ui.rs:232–375` · `settings`

`clone` 237, 238, 309, 352 · `borrow` 237, 238, 309, 315, 352 · `modal` 239 · `set_default_width` 240 · `new` 241, 267, 273, 281, 305, 328 · `build` 242 · `hscrollbar_policy` 242 · `vexpand` 242 · `propagate_natural_height` 242 · `max_content_height` 242 · `min_content_height` 242 · `child` 242 · `builder` 242 · `append` 250, 261, 285, 286, 287, 292, 305, 307, 327, 333, 336, 337, 347 · `button` 251, 334, 345 · `t` 251, 271, 276, 277, 278, 279, 295, 296, 299 · `downgrade` 252, 306, 338, 339, 348, 349 · `connect_clicked` 253, 340, 350 · `closure` 253, 289, 307, 340, 350 · `if` 254, 257, 308, 317, 341, 356, 360, 369 · `upgrade` 254, 257, 308, 341, 341, 351, 369 · `close` 255 · `emit_clicked` 258 · `from_strings` 262, 264 · `modes` 262 · `set_selected` 263, 265, 358 · `set_text` 268, 274 · `set_max_length` 269 · `set_placeholder_text` 270 · `Some` 270, 372 · `for` 275 · `call` 276 · `upcast_ref` 277, 278, 279 · `set_homogeneous` 282 · `label` 283, 323, 330 · `set_xalign` 284, 332 · `with_label` 290 · `set_active` 291 · `check` 295, 296, 298 · `controls` 307 · `apply` 314 · `replace` 316 · `rebuild` 318 · `persist` 320 · `add_css_class` 329, 335, 346 · `set_hexpand` 331 · `dialog` 342 · `selected` 353, 354 · `is_empty` 360 · `trim` 360 · `text` 360, 368, 372 · `grab_focus` 361 · `is_active` 364, 365, 367 · `to_string` 368, 372 · `destroy` 370 · `update` 372 · `present` 374

### R167 · `crates/octotype-desktop/src/ui.rs:378–393` · `fade`

`if` 379, 387 · `is_gtk_enable_animations` 379 · `settings` 379 · `set_opacity` 382, 386 · `now` 383 · `add_tick_callback` 384 · `closure` 384 · `min` 385 · `as_secs_f64` 385 · `elapsed` 385 · `powi` 386

### R168 · `crates/octotype-desktop/src/ui.rs:395–400` · `revealer`

`build` 396 · `transition_duration` 396 · `transition_type` 396 · `builder` 396

### R169 · `crates/octotype-storage/examples/measure.rs:10–24` · `measure`

`with_capacity` 11 · `for` 12 · `now` 13 · `f` 14 · `push` 15 · `as_secs_f64` 15 · `elapsed` 15 · `sort_unstable_by` 17 · `println!` 18

### R170 · `crates/octotype-storage/examples/measure.rs:25–114` · `main`

`join` 26, 34 · `temp_dir` 26 · `format!` 26, 103 · `create_dir` 33 · `open` 35, 38, 40, 104, 108 · `new` 36, 40, 58 · `measure` 37, 48, 51, 55, 60, 83, 103 · `closure` 37, 48, 51, 55, 60, 83, 86, 103 · `black_box` 38, 49, 52, 106 · `unwrap` 38, 40, 43, 49, 84, 104, 106 · `default` 41, 58, 67, 76 · `for` 42, 44, 88 · `size` 42 · `word` 43 · `grams` 44 · `observe` 45 · `pick` 49 · `block` 52 · `collect` 54 · `chars` 54 · `learn` 56 · `repeat` 58 · `input` 62, 71 · `Some` 66 · `take` 81 · `truncate` 82 · `write` 84 · `if` 86, 89 · `any` 86 · `args` 86 · `execute` 90 · `assert_eq!` 97 · `drop` 102, 111 · `assert!` 105 · `cached` 106 · `remove_dir_all` 112 · `Ok` 113

### R171 · `crates/octotype-storage/src/lib.rs:14–33` · `open`

`open` 15 · `busy_timeout` 16 · `from_secs` 16 · `execute_batch` 17, 22, 23, 25, 30 · `pragma_update` 18 · `if` 18, 29 · `pragma_query_value` 19 · `closure` 19 · `call` 19 · `match` 20 · `include_str!` 22, 23, 25, 30 · `Err` 27 · `Ok` 32

### R172 · `crates/octotype-storage/src/lib.rs:34–56` · `load`

`default` 35 · `prepare` 36 · `for` 39 · `query_map` 39 · `closure` 39 · `Ok` 40, 55 · `get` 41, 43, 44, 45, 46, 47, 48 · `insert` 53

### R173 · `crates/octotype-storage/src/lib.rs:57–73` · `reserve`

`transaction` 58 · `unwrap_or` 59 · `optional` 59 · `query_row` 59 · `params!` 62, 69 · `closure` 63 · `call` 63 · `execute` 67 · `commit` 71 · `Ok` 72

### R174 · `crates/octotype-storage/src/lib.rs:74–77` · `hash`

`fold` 75 · `bytes` 75 · `closure` 76 · `wrapping_add` 76 · `wrapping_mul` 76

### R175 · `crates/octotype-storage/src/lib.rs:78–90` · `cached`

`optional` 79 · `query_row` 79 · `closure` 83, 86, 88 · `call` 83 · `Ok` 86 · `and_then` 86 · `split_once` 87 · `then` 88 · `len` 88 · `is_empty` 88 · `ok` 88 · `parse` 88 · `Some` 88 · `hash` 88 · `to_owned` 88

### R176 · `crates/octotype-storage/src/lib.rs:96–110` · `resume`

`optional` 97 · `query_row` 97 · `params!` 102 · `closure` 103, 106 · `Ok` 103, 106 · `get` 103, 103 · `call` 103 · `and_then` 106 · `ok` 107 · `from_slice` 107 · `then_some` 108 · `valid` 108

### R177 · `crates/octotype-storage/src/lib.rs:126–144` · `take`

`clamp` 128 · `len` 128 · `replace` 129 · `with_capacity` 129 · `changes` 136 · `complete` 138, 141 · `then` 141, 142 · `closure` 141, 142 · `capture` 141 · `checkpoint` 142

### R178 · `crates/octotype-storage/src/lib.rs:146–248` · `write`

`map_err` 148 · `transpose` 148 · `map` 148, 167 · `as_ref` 148 · `closure` 153 · `ToSqlConversionFailure` 153 · `new` 153 · `transaction` 154 · `if` 156, 219, 226, 229, 236, 243, 246 · `execute` 159, 160, 168, 196, 216, 220, 223, 232, 237 · `params!` 162, 173, 196, 216, 221, 234, 239 · `last_insert_rowid` 164 · `prepare_cached` 168, 193, 214, 220, 223 · `for` 194, 215 · `insert` 227 · `commit` 242 · `send` 244 · `Some` 246 · `Ok` 247

### R179 · `crates/octotype-storage/src/lib.rs:249–251` · `prune`

`execute` 250

### R180 · `crates/octotype-storage/src/lib.rs:253–265` · `reset_statistics`

`transaction` 254 · `execute_batch` 255 · `commit` 264

### R181 · `crates/octotype-storage/src/lib.rs:272–276` · `send`

`map_err` 273 · `send` 273 · `Save` 274 · `closure` 275

### R182 · `crates/octotype-storage/src/lib.rs:278–284` · `reset`

`channel` 279 · `map_err` 280, 283 · `send` 280 · `Reset` 281 · `closure` 282, 283 · `recv` 283

### R183 · `crates/octotype-storage/src/lib.rs:291–293` · `start`

`continuing` 292

### R184 · `crates/octotype-storage/src/lib.rs:294–314` · `continuing`

`call` 295 · `spawn` 296 · `closure` 296 · `for` 298 · `match` 299 · `write` 300 · `reset_statistics` 302 · `if` 303 · `is_ok` 303 · `send` 306 · `prune` 310 · `Ok` 311

### R185 · `crates/octotype-storage/src/lib.rs:315–317` · `sender`

`Writer` 316 · `clone` 316

### R186 · `crates/octotype-storage/src/lib.rs:318–324` · `send`

`map_err` 319 · `try_send` 319 · `Save` 319 · `closure` 319 · `match` 319 · `Full` 320 · `Disconnected` 321 · `unreachable!` 322

### R187 · `crates/octotype-storage/src/lib.rs:325–330` · `close`

`drop` 326 · `map_err` 327 · `join` 327 · `closure` 329

### R188 · `crates/octotype-storage/src/lib.rs:340–363` · `stats`

`default` 341 · `for` 342, 350, 354 · `enumerate` 342, 350 · `iter` 342, 357 · `query_row` 343, 345 · `params!` 343 · `closure` 343, 345 · `Ok` 343, 345, 362 · `get` 343, 343, 343, 345, 345, 351 · `prepare` 346 · `query` 347 · `while` 348 · `next` 348 · `iter_mut` 350, 354 · `push` 353 · `zip` 354 · `call` 357, 357 · `from_le_bytes` 359

### R189 · `crates/octotype-storage/src/lib.rs:364–367` · `backup`

`execute` 365 · `as_ref` 365 · `to_string_lossy` 365 · `Ok` 366

### R190 · `crates/octotype-storage/src/lib.rs:368–391` · `export`

`prepare` 372 · `column_count` 373 · `writeln!` 374, 388 · `query` 375 · `while` 376 · `next` 376 · `for` 377 · `if` 379 · `write!` 380, 383, 384 · `match` 382 · `get_ref` 382 · `Ok` 390

### R191 · `crates/octotype-storage/src/lib.rs:393–395` · `drain`

`send` 394 · `sender` 394

### R192 · `crates/octotype-storage/src/lib.rs:396–398` · `failed`

`is_finished` 397

### R193 · `crates/octotype-storage/src/lib.rs:401–435` · `backpressure`

`sync_channel` 402, 419 · `spawn` 405, 422 · `closure` 405, 411, 422 · `drop` 406 · `unwrap` 406, 424, 429, 433, 434 · `recv` 406 · `Ok` 407, 422 · `new` 410, 412, 413, 426 · `default` 410, 413, 425 · `take` 412, 426 · `send` 424, 426 · `b` 424 · `push` 425 · `match` 426 · `assert_eq!` 428 · `drain` 429 · `panic!` 431 · `close` 433, 434

### R194 · `crates/octotype-storage/src/lib.rs:437–440` · `copy_legacy`

`open_with_flags` 438 · `backup` 439

### R195 · `crates/octotype-storage/src/runs.rs:23–36` · `capture`

`then` 25 · `closure` 25, 31 · `collect` 25, 26 · `iter` 25, 26 · `filter_map` 26 · `enumerate` 26 · `zip` 26 · `then_some` 31 · `default` 33 · `clone` 34

### R196 · `crates/octotype-storage/src/runs.rs:37–53` · `insert`

`execute` 42 · `params!` 44 · `Ok` 52

### R197 · `crates/octotype-storage/src/runs.rs:38–41` · `json`

`map_err` 39 · `to_string` 39 · `closure` 40 · `ToSqlConversionFailure` 40 · `new` 40

### R198 · `crates/octotype-storage/src/runs.rs:67–96` · `runs`

`prepare` 68 · `collect` 70 · `query_map` 70 · `closure` 71 · `if` 72 · `call` 72, 76, 77, 86, 90 · `Some` 73 · `get` 74, 83, 84, 85, 87, 88, 89, 91 · `unwrap_or_default` 75, 76, 77 · `from_str` 75, 76, 77 · `Ok` 82

### R199 · `crates/octotype-storage/tests/storage.rs:8–64` · `restart_and_prune`

`join` 9 · `temp_dir` 9 · `format!` 9, 41 · `unwrap` 17, 35, 42, 44, 45, 47, 52, 55, 60, 63 · `open` 17, 45 · `start` 18 · `for` 19, 21 · `new` 20, 42 · `default` 20, 27 · `enumerate` 21 · `chars` 21 · `input` 22 · `Some` 26, 41 · `take` 32 · `as_secs` 35 · `duration_since` 35 · `now` 35 · `drain` 42 · `close` 44 · `assert_eq!` 46, 50, 53, 54, 56, 57, 58, 59, 61 · `execute` 47, 60 · `assert!` 49, 51 · `stats` 52 · `runs` 55 · `drop` 62 · `remove_file` 63

### R200 · `crates/octotype-storage/tests/storage.rs:67–143` · `migrate_resume_and_finish_once`

`join` 68 · `temp_dir` 68 · `format!` 68 · `unwrap` 76, 77, 79, 82, 106, 108, 109, 110, 113, 113, 115, 129, 142 · `open` 76, 82, 110 · `execute_batch` 77 · `include_str!` 77 · `execute` 79 · `drop` 81, 141 · `assert_eq!` 83, 114, 116, 117, 119, 121, 126, 127, 135, 137 · `new` 84, 108 · `default` 84, 90 · `closure` 85 · `Some` 89, 129 · `input` 92, 93 · `for` 102, 122, 131 · `enumerate` 102, 122 · `chars` 102, 122 · `press` 103, 120, 123 · `take` 105, 128 · `as_mut` 106 · `into` 106 · `start` 107 · `drain` 108 · `close` 109 · `assert!` 111, 112, 125, 130 · `resume` 113 · `restore` 115 · `load` 115 · `assert_ne!` 118 · `write` 129 · `remove_file` 142

### R201 · `crates/octotype-storage/tests/storage.rs:146–166` · `corrupt_checkpoint_does_not_replace_skills`

`unwrap` 147, 157, 158 · `open` 147 · `new` 147, 148 · `default` 148, 152 · `input` 149 · `Some` 151 · `take` 156 · `write` 157 · `execute` 158 · `assert!` 159, 161 · `assert_eq!` 160

### R202 · `crates/octotype-storage/tests/storage.rs:169–198` · `successive_autosaves_replace_mask_and_preserve_bin_bytes`

`unwrap` 170, 185, 186, 186 · `open` 170 · `new` 170, 171 · `default` 171, 179, 188 · `for` 173 · `enumerate` 173 · `chars` 173 · `input` 174 · `Some` 177 · `take` 184 · `write` 185 · `resume` 186 · `assert_eq!` 187, 189, 190, 192 · `restore` 188

### R203 · `crates/octotype-storage/tests/storage.rs:201–234` · `history_keeps_unicode_positions_and_respects_private_text`

`unwrap` 202, 220, 223, 227 · `open` 202 · `new` 202, 204 · `for` 203, 206 · `default` 204, 212 · `enumerate` 206 · `chars` 206 · `input` 207 · `Some` 211, 218 · `take` 216 · `if` 217 · `write` 220 · `runs` 223 · `assert_eq!` 224, 228, 229, 230, 231, 232, 233 · `assert!` 225 · `as_ref` 227

### R204 · `crates/octotype-storage/tests/storage.rs:237–302` · `reset_is_atomic_behind_queued_writes_and_preserves_settings`

`join` 238 · `temp_dir` 238 · `format!` 238 · `unwrap` 239, 240, 251, 267, 277, 280, 281, 282, 301 · `open` 239, 282 · `execute_batch` 240, 267 · `new` 243, 269, 278 · `default` 243, 247, 269, 273 · `input` 244, 270 · `Some` 246, 272 · `write` 251 · `take` 254, 278 · `assert!` 257, 299 · `assert_eq!` 258, 291, 298 · `start` 268 · `drain` 277 · `reset` 280 · `sender` 280 · `close` 281 · `for` 283 · `drop` 300 · `remove_file` 301

### R205 · `crates/octotype-storage/tests/storage.rs:305–353` · `v2_history_remains_readable_with_v3_and_new_full_text_parameters`

`join` 306 · `temp_dir` 306 · `format!` 306 · `unwrap` 307, 308, 310, 312, 319, 326, 342, 343, 345, 346, 348, 352 · `open` 307, 319, 345 · `execute_batch` 308, 310, 312 · `include_str!` 308, 310 · `drop` 318, 344, 351 · `assert_eq!` 320, 347, 349, 350 · `assert!` 325 · `execute` 326 · `new` 331 · `default` 331, 335, 340 · `input` 332 · `Some` 334, 342 · `take` 339 · `toggle` 341 · `as_mut` 342 · `write` 343 · `runs` 346 · `as_ref` 348 · `remove_file` 352

### R206 · `tools/corpus-compiler/src/main.rs:2–14` · `main`

`collect` 3 · `args_os` 3 · `if` 4 · `len` 4 · `Err` 5 · `into` 5 · `compile` 7 · `read_to_string` 7 · `with_extension` 8 · `from` 8 · `format!` 8 · `create_new` 9 · `write_all` 10 · `sync_all` 11 · `rename` 12 · `Ok` 13
