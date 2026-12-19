# Операции Rust · after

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

`max` 53, 91, 93 · `min` 53, 64, 66 · `size` 53 · `random` 54, 131 · `clear` 57 · `if` 58, 63, 73, 104, 107, 110, 113, 114, 116, 119, 128, 132 · `extend` 59, 64, 66 · `take_while` 59, 124 · `take` 59 · `matching` 59 · `closure` 59, 66, 88, 89, 90, 121, 126 · `map` 66 · `sort_unstable` 67 · `dedup` 68 · `for` 69, 78 · `iter` 69, 88, 124 · `word` 70, 136 · `grams` 78 · `unwrap_or_default` 79 · `copied` 79 · `get` 79 · `skills` 79 · `deficit` 80 · `retention` 81 · `confidence` 82 · `risk` 83 · `sqrt` 84 · `Some` 86, 136 · `position` 88 · `rev` 88 · `map_or` 89, 90 · `back` 90 · `count_ones` 91, 91 · `abs` 100 · `matches!` 104 · `sort_unstable_by` 121 · `total_cmp` 121 · `count` 124 · `is_finite` 126 · `len` 132 · `pop_front` 133 · `push_back` 135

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

`bytes` 129 · `if` 130, 134 · `len` 130, 130, 136 · `read` 130, 133, 133, 133 · `checked_add` 135, 136 · `checked_mul` 135, 136 · `Some` 141

### R014 · `crates/octotype-core/src/corpus.rs:143–150` · `builtin`

`if` 144 · `include_str!` 145, 147 · `unwrap` 149, 149 · `parse` 149 · `Built` 149 · `compile` 149

### R015 · `crates/octotype-core/src/corpus.rs:151–157` · `open`

`ok` 152, 155 · `open` 152 · `unsafe` 155 · `map` 155 · `parse` 156 · `File` 156

### R016 · `crates/octotype-core/src/corpus.rs:158–160` · `size`

Нет отдельных вызовов.

### R017 · `crates/octotype-core/src/corpus.rs:161–193` · `word`

`if` 162, 170, 175, 181 · `bytes` 165 · `read` 167 · `checked_add` 168, 170 · `ok` 173 · `from_utf8` 173 · `is_empty` 175 · `eq` 175 · `map` 175 · `chars` 175 · `copied` 175 · `iter` 175 · `closure` 178 · `from_le_bytes` 178, 187 · `unwrap` 178, 187 · `try_into` 178, 187 · `val` 179, 180 · `is_finite` 181, 181 · `Some` 184

### R018 · `crates/octotype-core/src/corpus.rs:194–217` · `matching`

`bytes` 195 · `while` 198 · `match` 201 · `cmp` 201 · `read` 201, 205, 206, 215 · `saturating_mul` 206 · `unwrap_or_default` 207 · `get` 207 · `saturating_add` 207 · `filter` 212 · `map` 212 · `iter` 212 · `call` 212 · `closure` 215, 216

### R019 · `crates/octotype-core/src/corpus.rs:220–244` · `bounds`

`unwrap` 221 · `compile` 221 · `assert!` 222, 225, 233, 235, 242, 243 · `clone` 223, 231 · `copy_from_slice` 224, 232 · `to_le_bytes` 224, 232 · `fill` 234 · `pop` 241

### R020 · `crates/octotype-core/src/corpus.rs:247–272` · `expanded_vocabularies_are_unique_and_indexed`

`for` 248, 256, 258 · `include_str!` 249, 250 · `unwrap` 252, 253, 257 · `compile` 252 · `parse` 253 · `Built` 253 · `assert_eq!` 254, 255 · `word` 257 · `grams` 258 · `assert!` 259, 265 · `collect` 262 · `take` 262 · `split_whitespace` 262 · `new` 263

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

### R030 · `crates/octotype-core/src/learner.rs:49–56` · `right`

`positions` 50 · `code` 50 · `if` 51 · `matches!` 52, 54

### R031 · `crates/octotype-core/src/learner.rs:57–66` · `gram`

`for` 59 · `get` 59 · `checked_sub` 59 · `if` 60 · `is_whitespace` 60 · `code` 60, 63 · `Some` 65

### R032 · `crates/octotype-core/src/learner.rs:128–143` · `observe`

`or_default` 129 · `entry` 129 · `if` 133, 134 · `push` 142

### R033 · `crates/octotype-core/src/learner.rs:144–174` · `learn`

`code` 146 · `if` 147, 152, 163, 171 · `observe` 150, 153, 162, 164, 172 · `for` 151 · `gram` 152 · `count` 156 · `take_while` 156 · `take` 156 · `rev` 156 · `iter` 156 · `closure` 160 · `is_whitespace` 160 · `is_alphabetic` 163, 163 · `right` 165, 165 · `is_uppercase` 171

### R034 · `crates/octotype-core/src/learner.rs:175–187` · `weakest`

`if` 176 · `unwrap_or_else` 177 · `refreshed_focus` 177 · `closure` 177, 186 · `scan` 178, 184 · `len` 179 · `set` 181 · `Some` 181 · `map` 186

### R035 · `crates/octotype-core/src/learner.rs:201–210` · `changes`

`set` 202 · `map` 203, 206 · `refreshed_focus` 203 · `closure` 203, 208 · `sort_unstable` 204 · `dedup` 205 · `collect` 206 · `drain` 206

### R036 · `crates/octotype-core/src/learner.rs:213–223` · `posterior_and_decay`

`default` 214 · `observe` 215, 218 · `assert!` 217, 220

### R037 · `crates/octotype-core/src/learner.rs:226–247` · `keyboard_positions_match_both_layouts`

`for` 227, 229, 230 · `alphabet` 228 · `chars` 229, 231 · `format!` 229 · `unwrap` 230 · `next` 230 · `to_uppercase` 230 · `unwrap_or` 231 · `position` 231 · `closure` 233 · `code` 233, 233 · `assert_eq!` 235, 236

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

### R056 · `crates/octotype-core/src/typing.rs:169–191` · `new`

`collect` 170 · `chars` 170 · `reserve_skills` 171 · `with_capacity` 173, 178 · `len` 173 · `default` 175, 188 · `new` 176

### R057 · `crates/octotype-core/src/typing.rs:192–208` · `checkpoint`

`collect` 194, 195 · `iter` 194, 195 · `map` 195 · `zip` 195 · `closure` 199 · `clone` 202, 206 · `new` 203

### R058 · `crates/octotype-core/src/typing.rs:209–221` · `restore`

`new` 210 · `for` 211 · `zip` 211 · `iter` 211 · `push` 212 · `if` 212

### R059 · `crates/octotype-core/src/typing.rs:222–224` · `elapsed_at`

`map_or` 223 · `closure` 223 · `saturating_sub` 223

### R060 · `crates/octotype-core/src/typing.rs:225–230` · `blur`

`fill` 226

### R061 · `crates/octotype-core/src/typing.rs:231–233` · `complete`

`len` 232

### R062 · `crates/octotype-core/src/typing.rs:234–341` · `input`

`len` 235, 334 · `copied` 239 · `get` 239 · `default` 240 · `get_mut` 242 · `if` 244, 245, 247, 257, 259, 265, 274, 275, 280, 290, 303, 307, 310, 314, 316, 334 · `and_then` 245 · `saturating_sub` 246, 283, 294, 298 · `push` 252, 266, 271, 287, 291, 336, 338, 339 · `is_some_and` 256 · `closure` 256, 298 · `is_control` 256 · `is_some` 258 · `Some` 260, 300 · `pop` 275 · `code` 279, 318 · `record_fix` 281 · `get_or_insert` 283, 294 · `is_none` 290 · `map_or` 295 · `replace` 295 · `min` 308 · `accept` 310 · `observe` 317 · `from` 318 · `learn` 324 · `net` 336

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

### R071 · `crates/octotype-desktop/src/area.rs:28–126` · `new`

`get` 29, 35, 78 · `imp` 29, 31 · `if` 30, 40, 43, 54, 57, 75, 77, 87, 92 · `borrow_mut` 31 · `get_or_insert_with` 32 · `closure` 32, 34, 58, 61, 67, 109 · `segments` 32, 42 · `min` 33 · `saturating_sub` 33 · `len` 33, 37, 43, 62, 72, 90, 113 · `partition_point` 34 · `unwrap_or` 35 · `cloned` 35 · `clone` 39 · `to_vec` 41 · `for` 42, 73, 109, 110 · `collect` 47, 49, 59 · `into_iter` 47 · `iter` 49, 66 · `create_pango_layout` 51 · `Some` 51, 52, 78 · `set_font_description` 52 · `from_string` 52 · `set_wrap` 53 · `set_width` 55 · `set_spacing` 57 · `chain` 59 · `map` 59 · `char_indices` 59 · `all` 67 · `chars` 67 · `is_ascii` 68 · `contains` 69 · `matches!` 70 · `with_capacity` 72 · `windows` 73 · `index` 75, 88 · `index_to_pos` 76, 95 · `as_bytes` 77, 78 · `char_extents` 81 · `next_char` 82 · `cluster_extents` 85 · `next_cluster` 86 · `push` 98, 114 · `new` 98, 106 · `px` 99, 100, 101, 102 · `x` 99 · `y` 100, 109, 109, 111 · `max` 101, 111 · `width` 101 · `height` 102, 111 · `chunk_by` 109 · `default` 124

### R072 · `crates/octotype-desktop/src/area.rs:128–183` · `half_blind`

`first_visible` 138 · `y` 138, 142, 142, 148, 148, 167 · `while` 140 · `len` 140, 146 · `if` 142, 145, 151, 158, 164, 171 · `height` 142, 167 · `partition_point` 148 · `closure` 148 · `index_to_line_x` 150 · `line_readonly` 151 · `for` 154, 161 · `min` 155 · `max` 156 · `call` 161 · `x_ranges` 161 · `intersection` 167 · `new` 167 · `mosaic` 172 · `push_clip` 174 · `paint` 175 · `pop` 176

### R073 · `crates/octotype-desktop/src/area.rs:184–193` · `first_visible`

`partition_point` 185 · `closure` 187 · `if` 188

### R074 · `crates/octotype-desktop/src/area.rs:196–206` · `paint`

`if` 198, 203 · `is_none` 198 · `new` 199 · `append_layout` 200 · `to_node` 201 · `append_node` 204

### R075 · `crates/octotype-desktop/src/area.rs:210–233` · `mosaic`

`append_cairo` 211 · `from` 212, 213, 214, 215, 218, 220 · `floor` 213 · `x` 213, 215 · `y` 214 · `height` 214, 218 · `width` 215 · `while` 216, 218 · `wrapping_mul` 219, 219 · `set_source_rgba` 221 · `into` 222, 223, 224 · `red` 222 · `green` 223 · `blue` 224 · `rectangle` 227 · `fill` 228

### R076 · `crates/octotype-desktop/src/area.rs:235–252` · `draw_cursor`

`y` 236 · `width` 236 · `height` 236 · `min` 237, 237 · `from` 237, 238 · `set_alpha` 238 · `closure` 240 · `append_color` 240 · `new` 240 · `match` 241 · `fill` 242, 243, 245, 246, 247, 248, 250

### R077 · `crates/octotype-desktop/src/area.rs:261–265` · `sample`

`min` 263 · `as_secs_f32` 263 · `saturating_duration_since` 263 · `powi` 264

### R078 · `crates/octotype-desktop/src/area.rs:266–288` · `update`

`now` 267 · `if` 268, 273, 282 · `default` 271 · `sample` 275, 281 · `Some` 277 · `abs` 282

### R079 · `crates/octotype-desktop/src/area.rs:316–320` · `dispose`

`if` 317 · `take` 317 · `remove` 318

### R080 · `crates/octotype-desktop/src/area.rs:323–523` · `snapshot`

`obj` 324 · `borrow` 325, 354, 364, 490, 496, 496, 501, 501 · `as_ref` 326, 342, 351 · `get` 327, 494, 509, 520 · `unwrap_or` 329, 368 · `filter` 329 · `map` 329, 372 · `upgrade` 329 · `closure` 332, 333, 342, 353, 371, 373, 421, 458, 499 · `width` 332, 335, 387, 458, 472, 512 · `min` 335, 347, 365, 378, 385, 385 · `if` 336, 338, 349, 355, 360, 376, 377, 379, 393, 405, 410, 424, 427, 439, 452, 457, 473, 475, 476, 486, 496, 501, 509, 511, 520 · `borrow_mut` 341, 394, 400, 487, 488, 491 · `is_none_or` 342 · `contains` 345 · `saturating_sub` 347 · `len` 347, 365, 452 · `is_some_and` 351 · `Some` 354, 418, 521 · `new` 354, 372, 409, 415, 433, 449, 451, 474, 479, 512 · `fade` 356 · `unwrap` 359 · `as_mut` 359 · `is_empty` 360 · `height` 366, 373, 376, 379, 384, 385, 403, 415, 424, 435, 473, 474, 479, 512 · `pixel_size` 367, 406, 431 · `and_then` 368 · `call` 368 · `root` 368 · `compute_point` 372 · `y` 373, 398, 415, 424, 427, 435, 439, 439, 468, 468, 473, 473, 474, 479, 512 · `clamp` 384, 386, 398 · `floor` 384 · `max` 386, 399, 406 · `is_gtk_enable_animations` 389 · `settings` 389 · `x` 392, 394, 458, 458, 472, 472, 474, 479, 511 · `update` 394, 400, 491 · `push_clip` 409, 474, 512 · `set_alpha` 412 · `append_color` 413, 477 · `create_pango_layout` 417 · `set_font_description` 418 · `from_string` 418 · `partition_point` 421, 458 · `for` 422 · `skip` 422 · `enumerate` 422 · `iter` 422 · `set_text` 430 · `to_string` 430 · `save` 432, 448 · `translate` 433, 449 · `append_layout` 437 · `restore` 445, 518 · `half_blind` 453 · `paint` 455, 475, 513 · `first_visible` 460 · `clone` 463 · `while` 464, 468 · `pop` 482, 514, 519 · `complete` 486 · `from` 493 · `is_some` 496, 496 · `replace` 497 · `add_tick_callback` 499 · `imp` 500 · `is_none` 501, 501, 520 · `set` 502, 521 · `queue_draw` 505 · `draw_cursor` 510 · `now` 521

### R081 · `crates/octotype-desktop/src/area.rs:528–555` · `configure`

`imp` 529, 542 · `set` 530, 531, 532, 543 · `if` 533, 541, 549 · `is_none` 533 · `borrow` 533 · `downgrade` 534 · `replace` 535 · `Some` 535 · `timeout_add_local` 535 · `from_millis` 536 · `closure` 537 · `upgrade` 538 · `has_focus` 541 · `get` 543 · `queue_draw` 544, 554 · `take` 550 · `remove` 552

### R082 · `crates/octotype-desktop/src/area.rs:556–571` · `set_style`

`imp` 557 · `borrow_mut` 558 · `if` 559, 563, 565 · `borrow` 559, 563 · `replace` 560, 564 · `to_owned` 560 · `to_vec` 564 · `as_mut` 565 · `default` 566 · `set` 569 · `queue_draw` 570

### R083 · `crates/octotype-desktop/src/area.rs:572–583` · `extend`

`borrow_mut` 573 · `imp` 573, 577, 578 · `unwrap` 574 · `as_mut` 574 · `push` 575 · `extend` 576 · `chars` 576 · `take` 577 · `replace` 578 · `update_property` 579 · `Label` 579 · `call` 580 · `iter` 580 · `queue_draw` 582

### R084 · `crates/octotype-desktop/src/area.rs:584–591` · `set`

`collect` 585 · `iter` 585 · `update_property` 586 · `Label` 586 · `replace` 587, 589 · `imp` 587, 588, 589 · `Some` 587 · `take` 588 · `queue_draw` 590

### R085 · `crates/octotype-desktop/src/area.rs:596–728` · `render_profiles_and_carets`

`unwrap` 598, 631, 662, 692, 708, 709, 721 · `init` 598 · `new` 599, 607, 607, 611, 627, 659, 662, 684, 704 · `build` 600 · `default_height` 600 · `default_width` 600 · `child` 600 · `builder` 600 · `default` 605, 611, 613, 659, 684, 698 · `theme` 606 · `clone` 608 · `connect_parsing_error` 609 · `closure` 609 · `set` 609, 611, 659, 684 · `get` 609 · `repeat` 610 · `present` 612 · `while` 614 · `pending` 614 · `iteration` 615 · `assert!` 617, 629, 706, 719 · `for` 619, 621, 623, 648, 651, 661, 663, 679, 686 · `apply` 626, 683 · `snapshot` 628, 705 · `imp` 628, 630, 660, 691, 705, 707 · `borrow` 630, 660, 707 · `as_ref` 631, 662, 708 · `assert_eq!` 632, 633, 640, 666, 711, 712, 714, 715, 717, 722, 726 · `settings` 645 · `is_gtk_enable_animations` 646 · `set_gtk_enable_animations` 647, 725 · `configure` 650 · `zip` 663 · `iter` 663 · `index_to_pos` 664 · `enumerate` 686 · `into_iter` 686 · `borrow_mut` 691 · `as_mut` 692 · `input` 693 · `Some` 697, 702 · `match` 710 · `destroy` 727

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

### R103 · `crates/octotype-desktop/src/controls.rs:4–9` · `persist`

`set` 5 · `get` 5 · `if` 6 · `replace` 6 · `write_config` 7

### R104 · `crates/octotype-desktop/src/controls.rs:41–48` · `disk_config`

`clone` 42 · `borrow` 42 · `if` 43 · `then_some` 46 · `get` 46, 46 · `rules` 46

### R105 · `crates/octotype-desktop/src/controls.rs:49–76` · `update`

`is_some_and` 50 · `closure` 50 · `borrow` 51, 56 · `replace` 52, 67 · `rules` 55 · `get` 55 · `unwrap` 56 · `as_ref` 56 · `imp` 56 · `apply` 66 · `persist` 68 · `rebuild` 69 · `if` 70 · `next` 71 · `refresh` 73 · `grab_focus` 75

### R106 · `crates/octotype-desktop/src/controls.rs:77–218` · `rebuild`

`upgrade` 78, 84, 117, 123, 129, 130, 137, 138, 142, 152, 153, 164, 175, 175, 180 · `new` 81, 83, 212 · `clone` 81, 155, 166 · `borrow` 81, 132, 141, 185, 208 · `downgrade` 82, 115, 121, 127, 135, 140, 149, 150, 159, 168 · `closure` 83, 116, 122, 128, 136, 141, 151, 160, 170, 172, 208 · `if` 84, 111, 117, 123, 129, 137, 142, 152, 161, 179, 195, 208, 209 · `update` 85, 143 · `icon` 88, 92, 96, 100 · `t` 90, 94, 96, 97, 99, 100, 196, 198, 200 · `button` 97, 101 · `add_css_class` 98 · `set_tooltip_text` 99 · `Some` 99, 104, 214 · `header` 102 · `deck` 103 · `set` 104, 205, 215 · `imp` 104, 185 · `while` 105 · `first_child` 105 · `remove` 106, 210 · `append` 108, 109, 112, 213 · `fade` 110 · `full` 112 · `connect_clicked` 116, 122, 128, 136, 151, 160 · `toggle_zen` 118 · `advance` 124 · `show` 132 · `editor` 141 · `for` 148 · `settings` 155 · `is_sensitive` 161 · `profile` 165 · `active_config` 165, 184 · `set_sensitive` 167, 178 · `spawn_future_local` 169 · `async` 169 · `spawn_blocking` 170 · `and_then` 171 · `open` 171 · `join` 171 · `dir` 171 · `stats` 172, 182 · `unwrap` 185, 201 · `as_ref` 185, 208 · `set_text` 189, 195, 200 · `replace` 193, 214 · `vec!` 193 · `get` 194, 207 · `set_visible` 201 · `parent` 201 · `is_none_or` 208 · `take` 209 · `set_reveal_child` 217

### R107 · `crates/octotype-desktop/src/controls.rs:219–228` · `advance`

`if` 220, 221, 225 · `is_visible` 220 · `is_sensitive` 221 · `set_visible` 222 · `grab_focus` 224 · `get` 225 · `next` 226

### R108 · `crates/octotype-desktop/src/history.rs:45–162` · `detail`

`modal` 46 · `unwrap_or` 47 · `copied` 47, 105 · `get` 47 · `modes` 47 · `if` 48, 64, 67, 68, 83, 98, 104, 117 · `append` 49, 53, 97, 99, 115, 139, 147, 153 · `label` 49, 53, 95, 99, 115, 118, 147, 153 · `format!` 50, 54, 66, 69, 71, 78, 90, 100, 115 · `push_str` 69, 71, 78, 90 · `join` 84 · `call` 84, 110 · `filter_map` 84 · `enumerate` 84 · `iter` 84, 105, 110 · `closure` 87, 109 · `then_some` 87 · `set_wrap` 96, 136 · `is_empty` 104 · `fold` 105 · `collect` 106 · `map` 106 · `chunks` 106 · `div_ceil` 108 · `len` 108, 110 · `min` 112 · `round` 112 · `new` 119 · `resolved` 120 · `for` 121 · `error_ranges` 121 · `new_foreground` 122 · `red` 123 · `green` 124 · `blue` 125 · `set_start_index` 127, 131 · `set_end_index` 128, 132 · `insert` 129, 133 · `new_underline` 130 · `set_attributes` 135 · `Some` 135 · `set_wrap_mode` 137 · `set_selectable` 138 · `build` 140 · `hscrollbar_policy` 140 · `min_content_height` 140 · `child` 140 · `builder` 140 · `t` 148, 154 · `present` 161

### R109 · `crates/octotype-desktop/src/history.rs:164–248` · `show`

`modal` 165 · `t` 165, 174, 198, 205, 236 · `new` 166, 176, 176, 178 · `set_selection_mode` 167 · `build` 168 · `vexpand` 168 · `min_content_height` 168 · `child` 168 · `builder` 168 · `append` 173, 175, 204, 242 · `button` 174, 214 · `downgrade` 177 · `clone` 178, 183, 184, 185, 186, 187, 221, 221, 223, 223, 223 · `connect_clicked` 179, 222 · `closure` 179, 190, 192, 222, 226, 228, 232 · `set_sensitive` 180, 199, 210, 224, 231 · `get` 181, 213 · `spawn_future_local` 189, 225 · `async` 189, 225 · `spawn_blocking` 190, 226 · `and_then` 191, 227 · `open` 191, 227 · `join` 191, 227 · `dir` 191, 227 · `summaries` 192 · `match` 195, 233 · `set_label` 198, 235 · `if` 203, 232 · `is_empty` 203 · `label` 204 · `set_visible` 209 · `len` 209 · `for` 211 · `set` 212 · `unwrap_or` 213 · `copied` 213 · `modes` 213 · `format!` 214 · `add_css_class` 220 · `run` 228 · `filter` 232 · `upgrade` 232 · `is_visible` 232 · `detail` 234 · `emit_clicked` 246 · `present` 247

### R110 · `crates/octotype-desktop/src/lesson.rs:8–18` · `corpus`

`if` 9 · `map` 10 · `ok` 10 · `current_exe` 10 · `closure` 12, 16, 16, 17 · `with_file_name` 12 · `unwrap_or_else` 13 · `find_map` 13 · `chain` 13, 13 · `once` 13 · `join` 13, 16 · `dir` 13 · `from` 15 · `filter` 16 · `open` 16 · `is_some` 16 · `word` 16 · `builtin` 17

### R111 · `crates/octotype-desktop/src/lesson.rs:19–48` · `selector`

`new` 20 · `corpus` 21 · `call` 22 · `map` 22 · `values` 22 · `skills` 22, 37 · `closure` 22, 36, 39, 45 · `if` 27, 29 · `positions` 28 · `count` 34 · `take_while` 34 · `chars` 34, 42 · `is_some_and` 37 · `get` 37 · `code` 38, 45 · `risk` 39 · `sqrt` 39 · `fold` 42 · `take` 42

### R112 · `crates/octotype-desktop/src/lesson.rs:49–152` · `passage`

`match` 50 · `if` 142 · `Err` 143 · `into` 143 · `Ok` 146 · `format!` 146

### R113 · `crates/octotype-desktop/src/lesson.rs:153–170` · `join_words`

`with_capacity` 155 · `for` 156 · `enumerate` 156 · `if` 157, 161 · `push` 158, 163, 164 · `push_str` 160 · `match` 162

### R114 · `crates/octotype-desktop/src/lesson.rs:172–178` · `punctuate`

`if` 173 · `join_words` 174 · `split_whitespace` 174 · `len` 174

### R115 · `crates/octotype-desktop/src/lesson.rs:180–258` · `create`

`match` 188 · `generate` 189 · `join_words` 190, 244 · `split_whitespace` 190, 239, 246 · `len` 190, 210, 247, 247 · `if` 192, 217, 223, 232, 234, 241, 252 · `wrapping_add` 209 · `to_owned` 210 · `open` 213 · `join` 213 · `dir` 213 · `reserve` 214 · `profile` 216 · `selector` 226 · `create` 227 · `passage` 229 · `timed` 234 · `take` 239 · `block` 240 · `now` 240 · `count` 240 · `clone` 240 · `is_empty` 241, 252 · `punctuate` 242 · `chain` 246 · `Err` 253 · `into` 253 · `new` 255 · `matches!` 256 · `Ok` 257

### R116 · `crates/octotype-desktop/src/lesson.rs:264–274` · `unseen_banks`

`for` 265, 267, 268 · `new` 266 · `assert!` 269, 272

### R117 · `crates/octotype-desktop/src/lesson.rs:276–301` · `generate_each_mode`

`unwrap` 277, 285, 288 · `isolate` 277 · `for` 278, 279 · `enumerate` 279 · `iter` 279 · `default` 283, 286 · `create_dir_all` 285 · `dir` 285 · `selector` 287 · `create` 288 · `assert!` 289, 292 · `assert_eq!` 290 · `if` 291

### R118 · `crates/octotype-desktop/src/lesson.rs:305–330` · `reserve_limit_punctuation_and_unicode_spaces`

`default` 309, 311 · `selector` 312 · `unwrap` 314, 328 · `create` 314, 328 · `assert_eq!` 322, 326, 329

### R119 · `crates/octotype-desktop/src/main.rs:27–32` · `now`

`as_secs` 28 · `unwrap_or_default` 28 · `duration_since` 28 · `now` 28

### R120 · `crates/octotype-desktop/src/main.rs:33–35` · `layout_mismatch`

`is_alphabetic` 34 · `is_ascii` 34 · `code` 34

### R121 · `crates/octotype-desktop/src/main.rs:37–42` · `latin_and_cyrillic`

`assert!` 38, 39

### R122 · `crates/octotype-desktop/src/main.rs:87–100` · `toggle_zen`

`set` 88 · `get` 88, 89, 90, 94, 96 · `set_reveal_child` 89 · `if` 90, 96 · `fade` 91 · `for` 93 · `filter_map` 93 · `iter` 93 · `closure` 93 · `upgrade` 93 · `set_visible` 94 · `refresh` 97 · `grab_focus` 99

### R123 · `crates/octotype-desktop/src/main.rs:101–191` · `refresh`

`if` 102, 113, 114, 115, 121, 125, 130, 134, 137, 142, 167, 178, 180 · `get` 102, 109, 122, 126, 137 · `borrow` 105, 108, 121 · `imp` 105 · `unwrap` 106 · `as_ref` 106 · `complete` 110 · `replace` 113, 123 · `Some` 113, 113 · `parent` 115 · `set_opacity` 116, 118, 119 · `copied` 122 · `light` 123 · `timed` 125 · `min` 126 · `len` 128 · `fraction` 130 · `set_fraction` 131 · `set_changed` 133, 181, 183, 189 · `format!` 133, 168, 185 · `refresh_meters` 135 · `rules` 137 · `t` 138, 143, 146, 150, 154, 155, 159, 164 · `match` 145 · `safe` 150 · `matches!` 167 · `set_text` 168 · `weak` 179 · `is_empty` 180

### R124 · `crates/octotype-desktop/src/main.rs:192–221` · `refresh_meters`

`if` 193, 196, 202, 210 · `into` 194, 194, 194, 206 · `timed` 196 · `saturating_sub` 197 · `from` 197 · `get` 197 · `safe` 204 · `format!` 208, 211, 213, 215 · `for` 218 · `zip` 218 · `iter` 218 · `set_changed` 219

### R125 · `crates/octotype-desktop/src/main.rs:222–224` · `micros`

`as_micros` 223 · `elapsed` 223

### R126 · `crates/octotype-desktop/src/main.rs:225–228` · `timed`

`get` 226

### R127 · `crates/octotype-desktop/src/main.rs:229–233` · `active_config`

`clone` 230 · `borrow` 230 · `set_rules` 231 · `get` 231

### R128 · `crates/octotype-desktop/src/main.rs:234–238` · `complete`

`borrow` 235 · `imp` 235 · `unwrap` 236 · `as_ref` 236 · `timed` 237 · `complete` 237

### R129 · `crates/octotype-desktop/src/main.rs:239–288` · `batch`

`borrow_mut` 240 · `imp` 240 · `as_mut` 241 · `get` 242, 254 · `borrow` 244, 277, 278, 285 · `if` 245, 248, 255, 258, 260, 269, 273, 276, 281, 284 · `is_empty` 245, 249 · `matches!` 250 · `new` 254 · `take` 254 · `timed` 258 · `then_some` 265, 266 · `Some` 270, 274, 285, 287 · `collect` 270 · `iter` 270 · `checkpoint` 274 · `as_ref` 277 · `clone` 278, 285 · `micros` 279 · `clear` 282 · `rules` 284

### R130 · `crates/octotype-desktop/src/main.rs:289–312` · `flush`

`borrow` 290, 295 · `complete` 294 · `get` 295 · `batch` 296 · `if` 299, 300, 303 · `is_err` 300 · `drain` 300 · `eprintln!` 301 · `send` 303 · `borrow_mut` 306 · `imp` 306 · `unwrap` 307 · `as_mut` 307 · `requeue` 309 · `set_text` 310

### R131 · `crates/octotype-desktop/src/main.rs:313–391` · `schedule`

`if` 314, 319, 321, 331, 345, 352, 355, 357, 367, 369, 373, 378, 381, 383 · `replace` 314, 378 · `downgrade` 317, 379 · `idle_add_local_once` 318 · `closure` 318, 380 · `upgrade` 319, 381 · `set` 320, 382 · `get` 321, 348, 383 · `borrow_mut` 324, 344 · `as_mut` 325 · `borrow` 328 · `imp` 328 · `unwrap` 329 · `as_ref` 329 · `take` 330, 368 · `matches!` 332 · `safe` 343 · `min` 348 · `saturating_sub` 350 · `count` 350 · `split_whitespace` 350 · `for` 351 · `pick` 355 · `now` 355 · `is_empty` 357, 369 · `push` 358 · `push_str` 360 · `timed` 364 · `len` 364 · `drop` 365, 366 · `extend` 370 · `punctuate` 370 · `active_config` 370 · `complete` 373 · `next` 374 · `refresh` 377 · `timeout_add_local_once` 380 · `from_millis` 380 · `flush` 384

### R132 · `crates/octotype-desktop/src/main.rs:392–394` · `next`

`prepare` 393

### R133 · `crates/octotype-desktop/src/main.rs:395–531` · `prepare`

`if` 396, 397, 408, 419, 431, 447, 454, 457, 463, 471, 475, 490, 496, 501, 504, 509, 512 · `replace` 396, 487, 488 · `set` 398, 402, 403, 434, 443, 489, 493, 494 · `get` 402 · `set_sensitive` 404, 435, 495, 500, 526 · `active_config` 405 · `clone` 406, 441 · `borrow` 406, 414, 441 · `complete` 407 · `set_visible` 409, 436, 523, 527 · `batch` 412 · `sender` 414 · `unwrap` 414, 415, 418 · `as_ref` 414 · `take` 415, 439, 442, 496 · `borrow_mut` 417, 502 · `imp` 417 · `as_mut` 418 · `set_label` 421, 525 · `format!` 421 · `parent` 431 · `set_opacity` 432 · `fade` 437, 491 · `downgrade` 444 · `spawn_blocking` 445 · `closure` 445, 450, 455, 459, 460, 474, 476 · `channel` 448 · `Some` 449, 451, 488 · `map_err` 450, 455, 458, 460, 467, 476 · `send` 450 · `reset` 455 · `to_string` 455, 459, 460, 474 · `default` 456 · `profile` 457, 457, 460 · `open` 458 · `join` 458 · `dir` 458 · `load` 460 · `rules` 462, 462, 478 · `selector` 464 · `create` 467 · `recv` 476 · `Ok` 478 · `spawn_future_local` 480 · `async` 480 · `upgrade` 482 · `match` 485, 518 · `now` 493 · `prepare` 497 · `rebuild` 505 · `persist` 506 · `refresh` 508 · `set_text` 510, 513, 522 · `grab_focus` 515 · `into` 520 · `eprintln!` 524

### R134 · `crates/octotype-desktop/src/main.rs:532–637` · `key`

`if` 533, 537, 544, 553, 556, 561, 571, 587, 590, 593, 600, 605, 614, 616, 625, 629, 632 · `get` 533, 558, 571, 591, 595, 600, 600, 609 · `is_visible` 533 · `now` 536, 588 · `Some` 538 · `filter` 540 · `to_unicode` 540 · `closure` 540, 596 · `is_control` 540 · `borrow_mut` 542, 603, 633 · `imp` 542, 603, 626 · `as_mut` 543, 604 · `is_none` 544 · `matches!` 545 · `complete` 553, 590 · `timed` 553, 571, 593 · `layout_mismatch` 559 · `set_text` 561 · `blur` 566 · `as_micros` 570 · `duration_since` 570 · `elapsed_at` 571, 610 · `from` 571, 609 · `input` 576 · `into_glib` 580 · `bits` 581 · `set` 588, 591, 606, 626 · `is_whitespace` 590 · `replace` 593 · `downgrade` 594 · `timeout_add_local` 596 · `from_millis` 596 · `upgrade` 597 · `unwrap` 604 · `min` 610 · `micros` 610 · `drop` 615 · `next` 617 · `refresh` 620 · `queue_draw` 627 · `len` 629 · `schedule` 630 · `push` 633 · `as_secs_f64` 635 · `elapsed` 635

### R135 · `crates/octotype-desktop/src/main.rs:704–1025` · `run`

`join` 706 · `dir` 706 · `open` 707 · `startup_rules` 708 · `closure` 708, 758, 788, 798, 811, 901, 906, 926, 942, 980, 985, 993 · `Ok` 709, 1024 · `resume` 709 · `profile` 709, 712, 737 · `load` 712 · `selector` 713 · `now` 715, 881, 884 · `new` 717, 718, 739, 754, 756, 769, 773, 776, 790, 808, 819, 824, 840, 842, 851, 862, 869, 870, 871, 872, 873, 874, 878, 879, 882, 883, 885, 886, 887, 888, 889, 893, 896, 897, 900, 903, 903, 920, 921 · `is_some` 719 · `if` 720, 726, 736, 744, 759, 799, 800, 832, 907, 913, 916, 933, 951, 986, 1002, 1005, 1009, 1012, 1016 · `Some` 721, 774, 775, 783, 784, 826, 853, 878, 888 · `take` 724, 1015 · `clone` 727, 858, 860, 923, 925, 944, 979, 984, 992, 1003, 1003 · `restore` 729 · `matches!` 733 · `unwrap_or_default` 737 · `cached` 737 · `create` 741 · `save` 746, 1019 · `build` 748, 792 · `icon_name` 748 · `default_height` 748 · `default_width` 748 · `title` 748 · `builder` 748, 792 · `set_focusable` 755 · `downgrade` 757, 797, 863, 901, 905, 924 · `connect_pressed` 758 · `upgrade` 759, 799, 907, 928 · `grab_focus` 760, 959, 1000 · `add_controller` 763, 982 · `set_vexpand` 764, 822, 825 · `set_size_request` 765 · `set_overflow` 766 · `set` 767 · `theme` 768 · `set_margin_start` 770 · `set_margin_end` 771 · `set_margin_bottom` 772 · `set_child` 774, 775, 783, 784, 826, 853 · `set_valign` 777, 821, 836 · `set_halign` 778, 791, 809, 830 · `set_margin_top` 779, 789 · `set_can_target` 780 · `revealer` 781, 782, 852 · `label` 783, 784, 810, 810, 810, 812, 843, 847 · `append` 785, 786, 807, 815, 816, 823, 827, 839, 841, 848, 849, 850, 854 · `add_overlay` 787, 837 · `connect_fullscreened_notify` 788 · `set_reveal_child` 788 · `is_fullscreen` 788, 951 · `hscrollbar_policy` 792 · `vscrollbar_policy` 792 · `child` 792, 832 · `connect_changed` 798 · `hadjustment` 798 · `page_size` 800 · `add_css_class` 801, 829 · `remove_css_class` 803 · `from_fn` 811 · `set_width_chars` 813 · `set_xalign` 814, 844 · `set_height_request` 820 · `button` 828 · `set_visible` 831 · `call` 832 · `set_wrap` 833 · `set_justify` 834 · `set_measure_overlay` 838 · `set_hexpand` 845 · `set_ellipsize` 846 · `upcast` 856, 857, 858, 859, 860 · `default` 865, 875, 892, 1022 · `rules` 869 · `continuing` 878 · `collect` 901 · `map` 901 · `iter` 901, 934 · `connect_clicked` 906 · `advance` 908, 948, 972 · `rebuild` 911 · `refresh` 912 · `set_text` 914, 917 · `t` 918 · `connect_key_pressed` 926 · `unwrap` 928, 934, 987, 1015, 1017, 1022 · `match` 929 · `contains` 931, 961 · `get` 933, 1012, 1016 · `position` 934 · `borrow` 944, 1009 · `emit_clicked` 945 · `is_visible` 948 · `toggle_zen` 949 · `unfullscreen` 952 · `fullscreen` 954 · `quit` 961, 994 · `has_focus` 963 · `intersects` 964 · `key` 973, 980 · `connect_key_released` 980 · `connect_is_active_notify` 985 · `is_active` 986 · `blur` 987 · `as_mut` 987 · `borrow_mut` 987 · `imp` 987 · `connect_close_request` 993 · `elapsed` 998, 1001 · `present` 999 · `schedule` 1003 · `complete` 1005 · `next` 1006 · `run` 1008 · `is_empty` 1009 · `Err` 1010 · `into` 1010 · `flush` 1013 · `close` 1015 · `lock` 1017 · `disk_config` 1019 · `destroy` 1021 · `style_context_remove_provider_for_display` 1022

### R136 · `crates/octotype-desktop/src/main.rs:1026–1056` · `main`

`now` 1027 · `collect` 1028 · `args` 1028 · `is_some_and` 1029 · `get` 1029, 1036, 1044 · `closure` 1029, 1051 · `if` 1030, 1036 · `Some` 1031, 1050 · `isolate` 1031 · `load` 1035 · `open` 1039 · `join` 1039 · `dir` 1039 · `match` 1040 · `as_str` 1040 · `export` 1041 · `stdout` 1041 · `backup` 1042 · `new` 1044 · `ok_or` 1044 · `Err` 1046 · `into` 1046 · `Ok` 1048 · `set_prgname` 1050 · `map_err` 1051 · `init` 1051 · `set_application_name` 1052 · `for_display` 1053 · `unwrap` 1053 · `default` 1053 · `add_search_path` 1054 · `run` 1055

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

### R145 · `crates/octotype-desktop/src/palette.rs:317–595` · `editor`

`modal` 324 · `t` 324, 330, 339, 343, 344, 345, 363, 370, 375, 381, 433, 501, 571 · `new` 325, 325, 331, 335, 337, 347, 357, 365, 366, 366, 367, 367, 369, 376, 431, 440 · `clone` 325, 335, 389, 390, 391, 392, 393, 394, 437, 438, 439, 449, 450, 459, 460, 475, 491, 492, 493, 494, 521, 533, 541, 541, 541, 557 · `build` 326, 423 · `row_spacing` 326 · `column_spacing` 326 · `builder` 326, 423 · `button` 330, 343, 344, 345, 363, 433 · `for` 332, 349, 368, 443, 490 · `append` 333, 355, 359, 360, 361, 362, 396, 397, 398, 430, 434, 435, 436, 527, 555 · `Some` 335, 339, 381, 569, 585 · `set_selected` 336, 528, 537 · `map_or` 336, 498 · `closure` 336, 383, 400, 402, 440, 451, 462, 495, 499, 513, 534, 542, 547, 556, 569 · `len` 336, 402, 465, 465, 473, 525, 525, 539, 585 · `set_max_length` 338, 378 · `set_placeholder_text` 339 · `if` 340, 384, 403, 404, 405, 412, 414, 465, 468, 474, 484, 497, 505, 548, 559, 560, 563, 582, 590 · `set_text` 341, 379, 385, 444, 478, 482, 571 · `set_sensitive` 346, 410, 485 · `is_some` 346, 485, 559 · `set_hexpand` 348, 358, 372 · `call` 350 · `upcast_ref` 351, 352, 353 · `add_css_class` 364, 380, 406 · `enumerate` 368, 565 · `zip` 368, 443 · `iter` 368, 443, 513, 565 · `resolved` 368, 443 · `label` 370, 553 · `set_xalign` 371 · `with_rgba` 373 · `set_use_alpha` 374 · `set_title` 375 · `set_width_chars` 377 · `hex` 379, 385, 416, 444 · `set_tooltip_text` 381 · `downgrade` 382, 461, 546, 552 · `connect_color_set` 383 · `upgrade` 384, 484, 548, 590 · `rgba` 385 · `attach` 399 · `connect_changed` 400 · `text` 401, 507, 508, 510, 558 · `filter` 402 · `parse` 402 · `starts_with` 402 · `has_css_class` 403 · `is_none` 403, 404, 405, 506, 560 · `set` 404, 442, 446 · `get` 404, 410, 414 · `remove_css_class` 408 · `set_rgba` 413 · `borrow_mut` 415, 452, 464, 496, 538 · `insert` 416 · `into` 416 · `apply` 417, 447, 543 · `push` 421, 520, 586 · `max_content_height` 423 · `propagate_natural_height` 423 · `min_content_height` 423 · `hscrollbar_policy` 423 · `child` 423 · `set_halign` 432 · `borrow` 441, 535, 536, 557 · `connect_clicked` 451, 495, 534, 547, 556 · `clear` 453, 454, 455, 471, 472, 481 · `drop` 456, 487, 526 · `r` 457 · `connect_selected_notify` 462 · `selected` 463 · `snapshot_colors` 469, 518, 580 · `checked_sub` 473 · `reload` 488 · `as_str` 499, 513, 514, 564 · `format!` 504, 516, 561 · `is_empty` 507, 559, 559, 560, 563 · `trim` 507, 508, 510, 558 · `contains` 508, 514, 564 · `to_owned` 510, 558 · `collect` 513 · `map` 513 · `while` 514 · `grab_focus` 529 · `select_region` 530 · `remove` 538, 539 · `connect_close_request` 542 · `close` 549 · `set_wrap` 554 · `any` 565 · `save` 589 · `destroy` 591 · `present` 594

### R146 · `crates/octotype-desktop/src/palette.rs:598–624` · `palettes_and_legacy_settings`

`unwrap` 599, 621, 621 · `from_str` 599, 621 · `for` 600, 607, 611 · `len` 600 · `resolved` 602 · `assert_eq!` 603, 604, 605, 610, 622, 623 · `to_owned` 606 · `include_str!` 606 · `zip` 607 · `iter` 607 · `replace` 608 · `format!` 608 · `hex` 608 · `assert!` 612 · `insert` 619, 620 · `into` 619, 619, 620, 620 · `to_string` 621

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

### R160 · `crates/octotype-desktop/src/ui.rs:23–77` · `new`

`new` 24, 33 · `set_halign` 25, 34, 72 · `with_capacity` 26 · `if` 27, 37, 43, 45, 69 · `for` 32, 35 · `enumerate` 35 · `chars` 35 · `label` 36, 70 · `to_string` 36 · `to_uppercase` 36 · `unwrap_or_default` 38 · `copied` 38 · `get` 38 · `skills` 38 · `code` 40, 65, 74 · `add_css_class` 43, 58 · `risk` 45 · `set_tooltip_text` 50 · `Some` 50 · `format!` 50 · `saturating_sub` 61 · `from` 61 · `starts_with` 61 · `append` 64, 67, 73 · `insert` 65, 74 · `is_none` 69 · `set_size_request` 71

### R161 · `crates/octotype-desktop/src/ui.rs:78–89` · `light`

`map` 79, 79 · `if` 80, 83, 86 · `and_then` 83, 86 · `closure` 83, 86 · `get` 83, 86 · `remove_css_class` 84 · `add_css_class` 87

### R162 · `crates/octotype-desktop/src/ui.rs:91–96` · `weak`

`join` 92 · `call` 92 · `filter_map` 92 · `closure` 93 · `map` 93 · `weakest` 93

### R163 · `crates/octotype-desktop/src/ui.rs:97–129` · `modal`

`build` 98 · `default_width` 98 · `destroy_with_parent` 98 · `modal` 98 · `transient_for` 98 · `title` 98 · `builder` 98 · `new` 105, 114 · `for` 106 · `f` 112 · `downgrade` 115 · `connect_key_pressed` 116 · `closure` 116 · `if` 117 · `upgrade` 118 · `close` 120 · `add_controller` 125 · `set_child` 126 · `Some` 126 · `fade` 127

### R164 · `crates/octotype-desktop/src/ui.rs:130–193` · `stats`

`modal` 131 · `t` 131, 145, 146, 147, 183 · `append` 132, 149, 159, 169, 180, 182, 187, 188 · `label` 132, 149, 169, 180, 182, 188 · `format!` 133, 150, 170, 180, 189 · `new` 142, 187 · `set_homogeneous` 143 · `for` 144 · `zip` 144 · `iter` 144, 161, 162, 168 · `closure` 160, 164, 168, 168 · `fold` 161 · `copied` 161 · `call` 162 · `map` 162, 168 · `if` 167 · `first` 167 · `spark` 168 · `collect` 168 · `rev` 168 · `Some` 187 · `present` 192

### R165 · `crates/octotype-desktop/src/ui.rs:194–230` · `modes`

`if` 195

### R166 · `crates/octotype-desktop/src/ui.rs:231–374` · `settings`

`clone` 236, 237, 308, 351 · `borrow` 236, 237, 308, 314, 351 · `modal` 238 · `set_default_width` 239 · `new` 240, 266, 272, 280, 304, 327 · `build` 241 · `hscrollbar_policy` 241 · `vexpand` 241 · `propagate_natural_height` 241 · `max_content_height` 241 · `min_content_height` 241 · `child` 241 · `builder` 241 · `append` 249, 260, 284, 285, 286, 291, 304, 306, 326, 332, 335, 336, 346 · `button` 250, 333, 344 · `t` 250, 270, 275, 276, 277, 278, 294, 295, 298 · `downgrade` 251, 305, 337, 338, 347, 348 · `connect_clicked` 252, 339, 349 · `closure` 252, 288, 306, 339, 349 · `if` 253, 256, 307, 316, 340, 355, 359, 368 · `upgrade` 253, 256, 307, 340, 340, 350, 368 · `close` 254 · `emit_clicked` 257 · `from_strings` 261, 263 · `modes` 261 · `set_selected` 262, 264, 357 · `set_text` 267, 273 · `set_max_length` 268 · `set_placeholder_text` 269 · `Some` 269, 371 · `for` 274 · `call` 275 · `upcast_ref` 276, 277, 278 · `set_homogeneous` 281 · `label` 282, 322, 329 · `set_xalign` 283, 331 · `with_label` 289 · `set_active` 290 · `check` 294, 295, 297 · `controls` 306 · `apply` 313 · `replace` 315 · `rebuild` 317 · `persist` 319 · `add_css_class` 328, 334, 345 · `set_hexpand` 330 · `dialog` 341 · `selected` 352, 353 · `is_empty` 359 · `trim` 359 · `text` 359, 367, 371 · `grab_focus` 360 · `is_active` 363, 364, 366 · `to_string` 367, 371 · `destroy` 369 · `update` 371 · `present` 373

### R167 · `crates/octotype-desktop/src/ui.rs:377–392` · `fade`

`if` 378, 386 · `is_gtk_enable_animations` 378 · `settings` 378 · `set_opacity` 381, 385 · `now` 382 · `add_tick_callback` 383 · `closure` 383 · `min` 384 · `as_secs_f64` 384 · `elapsed` 384 · `powi` 385

### R168 · `crates/octotype-desktop/src/ui.rs:394–399` · `revealer`

`build` 395 · `transition_duration` 395 · `transition_type` 395 · `builder` 395

### R169 · `crates/octotype-storage/examples/measure.rs:10–24` · `measure`

`with_capacity` 11 · `for` 12 · `now` 13 · `f` 14 · `push` 15 · `as_secs_f64` 15 · `elapsed` 15 · `sort_unstable_by` 17 · `println!` 18

### R170 · `crates/octotype-storage/examples/measure.rs:25–114` · `main`

`join` 26, 34 · `temp_dir` 26 · `format!` 26, 103 · `create_dir` 33 · `open` 35, 38, 40, 104, 108 · `new` 36, 40, 58 · `measure` 37, 48, 51, 55, 60, 83, 103 · `closure` 37, 48, 51, 55, 60, 83, 86, 103 · `black_box` 38, 49, 52, 106 · `unwrap` 38, 40, 43, 49, 84, 104, 106 · `default` 41, 58, 67, 76 · `for` 42, 44, 88 · `size` 42 · `word` 43 · `grams` 44 · `observe` 45 · `pick` 49 · `block` 52 · `collect` 54 · `chars` 54 · `learn` 56 · `repeat` 58 · `input` 62, 71 · `Some` 66 · `take` 81 · `truncate` 82 · `write` 84 · `if` 86, 89 · `any` 86 · `args` 86 · `execute` 90 · `assert_eq!` 97 · `drop` 102, 111 · `assert!` 105 · `cached` 106 · `remove_dir_all` 112 · `Ok` 113

### R171 · `crates/octotype-storage/src/lib.rs:14–33` · `open`

`open` 15 · `busy_timeout` 16 · `from_secs` 16 · `execute_batch` 17, 22, 23, 25, 30 · `pragma_update` 18 · `if` 18, 29 · `pragma_query_value` 19 · `closure` 19 · `call` 19 · `match` 20 · `include_str!` 22, 23, 25, 30 · `Err` 27 · `Ok` 32

### R172 · `crates/octotype-storage/src/lib.rs:34–56` · `load`

`default` 35 · `prepare` 36 · `for` 39 · `query_map` 39 · `closure` 39 · `Ok` 40, 55 · `get` 41, 43, 44, 45, 46, 47, 48 · `restore_skill` 53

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

### R198 · `crates/octotype-storage/src/runs.rs:127–132` · `runs`

`prepare` 128 · `format!` 128 · `collect` 131 · `query_map` 131

### R199 · `crates/octotype-storage/tests/storage.rs:8–64` · `restart_and_prune`

`join` 9 · `temp_dir` 9 · `format!` 9, 41 · `unwrap` 17, 35, 42, 44, 45, 47, 52, 55, 60, 63 · `open` 17, 45 · `start` 18 · `for` 19, 21 · `new` 20, 42 · `default` 20, 27 · `enumerate` 21 · `chars` 21 · `input` 22 · `Some` 26, 41 · `take` 32 · `as_secs` 35 · `duration_since` 35 · `now` 35 · `drain` 42 · `close` 44 · `assert_eq!` 46, 50, 53, 54, 56, 57, 58, 59, 61 · `execute` 47, 60 · `assert!` 49, 51 · `stats` 52 · `runs` 55 · `drop` 62 · `remove_file` 63

### R200 · `crates/octotype-storage/tests/storage.rs:67–143` · `migrate_resume_and_finish_once`

`join` 68 · `temp_dir` 68 · `format!` 68 · `unwrap` 76, 77, 79, 82, 106, 108, 109, 110, 113, 113, 115, 129, 142 · `open` 76, 82, 110 · `execute_batch` 77 · `include_str!` 77 · `execute` 79 · `drop` 81, 141 · `assert_eq!` 83, 114, 116, 117, 119, 121, 126, 127, 135, 137 · `new` 84, 108 · `default` 84, 90 · `closure` 85 · `Some` 89, 129 · `input` 92, 93 · `for` 102, 122, 131 · `enumerate` 102, 122 · `chars` 102, 122 · `press` 103, 120, 123 · `take` 105, 128 · `as_mut` 106 · `into` 106 · `start` 107 · `drain` 108 · `close` 109 · `assert!` 111, 112, 125, 130 · `resume` 113 · `restore` 115 · `load` 115 · `assert_ne!` 118 · `write` 129 · `remove_file` 142

### R201 · `crates/octotype-storage/tests/storage.rs:146–166` · `corrupt_checkpoint_does_not_replace_skills`

`unwrap` 147, 157, 158 · `open` 147 · `new` 147, 148 · `default` 148, 152 · `input` 149 · `Some` 151 · `take` 156 · `write` 157 · `execute` 158 · `assert!` 159, 161 · `assert_eq!` 160

### R202 · `crates/octotype-storage/tests/storage.rs:169–198` · `successive_autosaves_replace_mask_and_preserve_bin_bytes`

`unwrap` 170, 185, 186, 186 · `open` 170 · `new` 170, 171 · `default` 171, 179, 188 · `for` 173 · `enumerate` 173 · `chars` 173 · `input` 174 · `Some` 177 · `take` 184 · `write` 185 · `resume` 186 · `assert_eq!` 187, 189, 190, 192 · `restore` 188

### R203 · `crates/octotype-storage/tests/storage.rs:201–250` · `history_keeps_unicode_positions_and_respects_private_text`

`unwrap` 202, 220, 223, 225, 237, 243 · `open` 202 · `new` 202, 204 · `for` 203, 206 · `default` 204, 212 · `enumerate` 206 · `chars` 206 · `input` 207 · `Some` 211, 218 · `take` 216 · `if` 217 · `write` 220 · `runs` 223 · `assert_eq!` 224, 226, 227, 238, 239, 244, 245, 246, 247, 248, 249 · `summaries` 225 · `assert!` 228, 229, 240, 241 · `run` 237 · `as_ref` 243

### R204 · `crates/octotype-storage/tests/storage.rs:253–318` · `reset_is_atomic_behind_queued_writes_and_preserves_settings`

`join` 254 · `temp_dir` 254 · `format!` 254 · `unwrap` 255, 256, 267, 283, 293, 296, 297, 298, 317 · `open` 255, 298 · `execute_batch` 256, 283 · `new` 259, 285, 294 · `default` 259, 263, 285, 289 · `input` 260, 286 · `Some` 262, 288 · `write` 267 · `take` 270, 294 · `assert!` 273, 315 · `assert_eq!` 274, 307, 314 · `start` 284 · `drain` 293 · `reset` 296 · `sender` 296 · `close` 297 · `for` 299 · `drop` 316 · `remove_file` 317

### R205 · `crates/octotype-storage/tests/storage.rs:321–369` · `v2_history_remains_readable_with_v3_and_new_full_text_parameters`

`join` 322 · `temp_dir` 322 · `format!` 322 · `unwrap` 323, 324, 326, 328, 335, 342, 358, 359, 361, 362, 364, 368 · `open` 323, 335, 361 · `execute_batch` 324, 326, 328 · `include_str!` 324, 326 · `drop` 334, 360, 367 · `assert_eq!` 336, 363, 365, 366 · `assert!` 341 · `execute` 342 · `new` 347 · `default` 347, 351, 356 · `input` 348 · `Some` 350, 358 · `take` 355 · `toggle` 357 · `as_mut` 358 · `write` 359 · `runs` 362 · `as_ref` 364 · `remove_file` 368

### R206 · `tools/corpus-compiler/src/main.rs:2–14` · `main`

`collect` 3 · `args_os` 3 · `if` 4 · `len` 4 · `Err` 5 · `into` 5 · `compile` 7 · `read_to_string` 7 · `with_extension` 8 · `from` 8 · `format!` 8 · `create_new` 9 · `write_all` 10 · `sync_all` 11 · `rename` 12 · `Ok` 13

### N01 · `crates/octotype-core/src/learner.rs:67–69` · `outranks`

`then` 68 · `total_cmp` 68 · `cmp` 68

### N02 · `crates/octotype-core/src/learner.rs:72–74` · `skills`

Нет отдельных вызовов.

### N03 · `crates/octotype-core/src/learner.rs:76–79` · `reserve_skills`

`reserve` 77, 78

### N04 · `crates/octotype-core/src/learner.rs:81–84` · `restore_skill`

`take` 82 · `insert` 83

### N05 · `crates/octotype-core/src/learner.rs:86–91` · `record_fix`

`if` 87 · `get_mut` 87 · `push` 89

### N06 · `crates/octotype-core/src/learner.rs:94–96` · `requeue`

`extend` 95 · `map` 95 · `into_iter` 95 · `closure` 95

### N07 · `crates/octotype-core/src/learner.rs:100–126` · `refreshed_focus`

`get` 101 · `if` 103, 107, 111, 115, 120 · `len` 103, 124 · `capacity` 103 · `for` 106 · `contains` 107 · `deficit` 114 · `is_none_or` 115 · `closure` 117, 120 · `is_lt` 117 · `outranks` 117 · `Some` 119, 125 · `is_some_and` 120

### N08 · `crates/octotype-core/src/learner.rs:189–200` · `scan`

`max_by` 190 · `map` 190 · `filter` 190 · `iter` 190 · `closure` 192, 198, 199 · `ilog2` 196 · `deficit` 198 · `outranks` 199

### N09 · `crates/octotype-core/src/learner.rs:250–274` · `cached_focus_matches_scan_after_each_mutation`

`default` 251, 272 · `assert_eq!` 252, 268, 269 · `for` 253 · `observe` 255 · `if` 256, 259, 261, 265 · `record_fix` 257 · `changes` 260 · `requeue` 262 · `unwrap` 271 · `weakest` 271 · `restore_skill` 272 · `assert_ne!` 273

### N10 · `crates/octotype-desktop/src/controls.rs:13–40` · `write_config`

`get` 14, 29 · `disk_config` 15 · `clone` 16 · `downgrade` 17 · `spawn_blocking` 18 · `closure` 18, 24 · `unwrap` 19 · `lock` 19 · `if` 20, 29 · `Ok` 21 · `map_err` 24 · `save` 24 · `to_string` 24 · `spawn_future_local` 26 · `async` 26 · `upgrade` 28 · `write_config` 30 · `set` 33 · `match` 34 · `set_text` 36, 37

### N11 · `crates/octotype-desktop/src/history.rs:10–28` · `error_ranges`

`enumerate` 14 · `char_indices` 14 · `filter_map` 15 · `chunk_by` 15 · `closure` 16, 17, 19 · `checked_add` 16 · `Some` 16, 26 · `find` 19 · `if` 20 · `len` 20, 23 · `len_utf8` 21, 24 · `nth` 23

### N12 · `crates/octotype-desktop/src/history.rs:31–43` · `unicode_error_ranges`

`assert_eq!` 33, 37, 41, 42

### N13 · `crates/octotype-desktop/src/main.rs:641–666` · `startup_rules`

`take` 645 · `clone` 646 · `if` 647, 651, 654, 658, 662 · `set_rules` 648, 653 · `read` 650, 655, 660 · `is_none` 651, 658 · `rules` 651, 651, 653 · `profile` 652, 654 · `Ok` 665

### N14 · `crates/octotype-desktop/src/main.rs:669–702` · `pending_settings_reuse_checkpoint_and_fallback`

`default` 672, 683 · `rules` 674 · `Some` 676, 680, 692 · `unwrap` 678, 694 · `startup_rules` 678, 694 · `closure` 678, 694 · `Ok` 680, 696 · `checkpoint` 683 · `new` 683, 693 · `assert_eq!` 687, 688, 689, 690, 700, 701 · `push` 695 · `assert!` 699

### N15 · `crates/octotype-storage/src/runs.rs:76–92` · `summaries`

`prepare` 77 · `collect` 81 · `query_map` 81 · `closure` 82 · `Ok` 83 · `get` 84, 85, 86, 87, 88

### N16 · `crates/octotype-storage/src/runs.rs:98–121` · `read_run`

`if` 99 · `call` 99, 103, 104, 113, 117 · `Some` 100 · `get` 101, 110, 111, 112, 114, 115, 116, 118 · `unwrap_or_default` 102, 103, 104 · `from_str` 102, 103, 104 · `Ok` 109

### N17 · `crates/octotype-storage/src/runs.rs:123–125` · `run`

`query_row` 124 · `format!` 124
