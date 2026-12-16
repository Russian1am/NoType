# Индекс операций Rust

Координаты относятся к указанной версии до раскрытия макросов. Первая строка функции задаёт её область. Замыкания и итераторы учитываются внутри владельца. Отдельные строки A141–A188 уточняют наиболее важные части. Вложенный put также входит в compile. У каждого замыкания и цикла есть локальный идентификатор вида «файл / функция / строка / порядковый номер в строке». Вызовы перечислены по началу выражения, включая цепочки. Ветвления — структурная оценка 1 + if, циклы, дополнительные ветви match, &&, || и ?. В неё включены замыкания, порождённый машинный код не анализируется.


## crates/vektortype-core/benches/selection.rs

### R001 bench · 3 – 7 · ветвления 1 

- Вызовы · ‘4·Selector::new’ ‘4·Corpus::builtin’ ‘5·Model::default’ ‘6·bench_function’ ‘6·iter’ ‘6·block’
- Замыкания · ‘6’ ‘6’

## crates/vektortype-core/src/adaptive.rs

- Строка 5 · struct Weights · см. объявление

- Строка 11 · struct Selector · corpus, weights, seed, allowed, limit, mode, ease, recent, candidates

### R002 default · 7 – 9 · ветвления 1 

- Вызовы · ‘8·Self’

### R003 new · 23 – 35 · ветвления 1 

- Вызовы · ‘27·Weights::default’ ‘32·VecDeque::with_capacity’ ‘33·Vec::new’

### R004 random · 36 – 39 · ветвления 1 

- Вызовы · ‘37·wrapping_add’ ‘37·wrapping_mul’

### R005 focus · 40 – 46 · ветвления 2 

- Вызовы · ‘42·or_else’ ‘42·weakest’ ‘42·weakest’ ‘44·weakest’
- Замыкания · ‘42’

### R006 pick · 48 – 50 · ветвления 1 

- Вызовы · ‘49·pick_focused’ ‘49·focus’

### R007 pick_focused · 52 – 137 · ветвления 18 

- Вызовы · ‘53·max’ ‘53·min’ ‘53·size’ ‘54·random’ ‘57·clear’ ‘59·extend’ ‘59·take_while’ ‘59·take’ ‘59·matching’ ‘64·extend’ ‘64·min’ ‘66·extend’ ‘66·map’ ‘66·min’ ‘67·sort_unstable’ ‘68·dedup’ ‘69·iter’ ‘70·word’ ‘78·grams’ ‘79·unwrap_or_default’ ‘79·copied’ ‘79·get’ ‘80·deficit’ ‘81·retention’ ‘82·confidence’ ‘83·risk’ ‘84·sqrt’ ‘86·Some’ ‘88·position’ ‘88·rev’ ‘88·iter’ ‘89·map_or’ ‘90·map_or’ ‘90·back’ ‘91·count_ones’ ‘91·max’ ‘91·count_ones’ ‘93·max’ ‘100·abs’ ‘121·sort_unstable_by’ ‘121·total_cmp’ ‘124·count’ ‘124·take_while’ ‘124·iter’ ‘126·is_finite’ ‘131·random’ ‘132·len’ ‘133·pop_front’ ‘135·push_back’ ‘136·Some’ ‘136·word’
- Замыкания · ‘59’ ‘66’ ‘88’ ‘89’ ‘90’ ‘121’ ‘126’
- Циклы · ‘69’ ‘78’
- Макросы · ‘104·matches’

### R008 block · 138 – 154 · ветвления 5 

- Вызовы · ‘140·String::new’ ‘143·focus’ ‘144·String::with_capacity’ ‘144·min’ ‘146·pick_focused’ ‘147·is_empty’ ‘148·push’ ‘150·push_str’
- Циклы · ‘145’

## crates/vektortype-core/src/corpus.rs

- Строка 9 · const HEADER · см. объявление

- Строка 10 · const ROW · см. объявление

- Строка 11 · struct Word · text, ids, mask, frequency, transfer, difficulty, punctuation

- Строка 102 · enum Data · см. объявление

- Строка 106 · struct Corpus · data, n, start, count

### R009 compile · 20 – 101 · ветвления 14 

- Вызовы · ‘21·Vec::new’ ‘22·HashSet::new’ ‘23·BTreeMap::<u32, Vec<u32>>::new’ ‘24·split_whitespace’ ‘25·insert’ ‘28·collect’ ‘28·map’ ‘28·chars’ ‘29·len’ ‘30·all’ ‘30·chars’ ‘32·contains’ ‘32·alphabet’ ‘34·Err’ ‘36·len’ ‘37·grams’ ‘38·or_default’ ‘38·entry’ ‘39·last’ ‘39·Some’ ‘40·push’ ‘43·push’ ‘45·len’ ‘47·Err’ ‘47·into’ ‘50·copy_from_slice’ ‘53·copy_from_slice’ ‘53·to_le_bytes’ ‘55·put’ ‘56·crate::positions’ ‘57·ln’ ‘58·enumerate’ ‘58·iter’ ‘60·len’ ‘61·put’ ‘62·len’ ‘63·len’ ‘64·min’ ‘64·len’ ‘65·contains’ ‘66·fold’ ‘66·iter’ ‘69·copy_from_slice’ ‘69·to_le_bytes’ ‘70·ln’ ‘73·grams’ ‘74·ln’ ‘74·len’ ‘78·copy_from_slice’ ‘78·to_le_bytes’ ‘79·copy_from_slice’ ‘79·to_le_bytes’ ‘80·extend’ ‘80·as_bytes’ ‘81·extend’ ‘83·len’ ‘84·put’ ‘85·put’ ‘85·len’ ‘86·resize’ ‘86·len’ ‘87·enumerate’ ‘87·into_iter’ ‘89·len’ ‘90·put’ ‘91·put’ ‘92·put’ ‘92·len’ ‘94·extend’ ‘94·to_le_bytes’ ‘97·len’ ‘98·map_err’ ‘98·u32::try_from’ ‘99·put’ ‘100·Ok’
- Циклы · ‘24’ ‘37’ ‘58’ ‘73’ ‘87’ ‘93’
- Замыкания · ‘32’ ‘68’ ‘98’
- Макросы · ‘32·matches’ ‘34·format’ ‘49·vec’

### R010 put · 52 – 54 · ветвления 1 

- Вызовы · ‘53·copy_from_slice’ ‘53·to_le_bytes’

### R011 read · 112 – 114 · ветвления 1 

- Вызовы · ‘113·u32::from_le_bytes’ ‘113·unwrap’ ‘113·try_into’

### R012 bytes · 116 – 121 · ветвления 2 


### R013 parse · 122 – 142 · ветвления 11 

- Вызовы · ‘129·bytes’ ‘130·len’ ‘130·read’ ‘130·len’ ‘133·read’ ‘133·read’ ‘133·read’ ‘135·checked_mul’ ‘136·checked_add’ ‘136·checked_mul’ ‘136·len’ ‘141·Some’

### R014 builtin · 143 – 150 · ветвления 2 

- Макросы · ‘145·include_str’ ‘147·include_str’
- Вызовы · ‘149·unwrap’ ‘149·Self::parse’ ‘149·Data::Built’ ‘149·unwrap’ ‘149·compile’

### R015 open · 151 – 157 · ветвления 3 

- Вызовы · ‘152·ok’ ‘152·File::open’ ‘155·ok’ ‘155·Mmap::map’ ‘156·Self::parse’ ‘156·Data::File’

### R016 size · 158 – 160 · ветвления 1 


### R017 word · 161 – 188 · ветвления 11 

- Вызовы · ‘165·bytes’ ‘167·read’ ‘168·checked_add’ ‘170·checked_add’ ‘173·ok’ ‘173·std::str::from_utf8’ ‘175·is_empty’ ‘175·eq’ ‘175·map’ ‘175·chars’ ‘175·copied’ ‘175·iter’ ‘178·f32::from_le_bytes’ ‘178·unwrap’ ‘178·try_into’ ‘179·Some’ ‘182·u64::from_le_bytes’ ‘182·unwrap’ ‘182·try_into’ ‘183·val’ ‘184·val’
- Замыкания · ‘178’

### R018 matching · 189 – 212 · ветвления 4 

- Вызовы · ‘190·bytes’ ‘196·cmp’ ‘196·read’ ‘200·read’ ‘201·saturating_mul’ ‘201·read’ ‘202·unwrap_or_default’ ‘202·get’ ‘202·saturating_add’ ‘207·filter’ ‘207·map’ ‘207·iter’ ‘207·data.as_chunks::<4>’ ‘210·read’
- Циклы · ‘193’
- Замыкания · ‘210’ ‘211’

### R019 bounds · 215 – 228 · ветвления 1 

- Вызовы · ‘216·unwrap’ ‘216·compile’ ‘218·fill’ ‘225·pop’
- Макросы · ‘217·assert’ ‘219·assert’ ‘226·assert’ ‘227·assert’

### R020 expanded_vocabularies_are_unique_and_indexed · 231 – 256 · ветвления 4 

- Циклы · ‘232’ ‘240’ ‘242’
- Макросы · ‘233·include_str’ ‘234·include_str’ ‘238·assert_eq’ ‘239·assert_eq’ ‘243·assert’ ‘249·assert’
- Вызовы · ‘236·unwrap’ ‘236·compile’ ‘237·unwrap’ ‘237·Corpus::parse’ ‘237·Data::Built’ ‘241·unwrap’ ‘241·word’ ‘242·grams’ ‘246·collect’ ‘246·take’ ‘246·split_whitespace’ ‘247·crate::adaptive::Selector::new’

## crates/vektortype-core/src/learner.rs

- Строка 4 · struct Skill · n, errors, mean, var, last, fixes

- Строка 35 · struct Model · skills, dirty

- Строка 39 · const CONTEXT · см. объявление

### R021 risk · 13 – 15 · ветвления 1 


### R022 confidence · 16 – 18 · ветвления 1 


### R023 retention · 19 – 25 · ветвления 2 

- Вызовы · ‘23·exp’ ‘23·max’

### R024 deficit · 26 – 32 · ветвления 1 

- Вызовы · ‘27·min’ ‘27·risk’ ‘29·sqrt’

### R025 right · 40 – 47 · ветвления 2 

- Вызовы · ‘41·positions’ ‘41·code’
- Макросы · ‘43·matches’ ‘45·matches’

### R026 gram · 48 – 57 · ветвления 6 

- Циклы · ‘50’
- Вызовы · ‘50·get’ ‘50·checked_sub’ ‘51·is_whitespace’ ‘51·code’ ‘54·code’ ‘56·Some’

### R027 observe · 59 – 74 · ветвления 4 

- Вызовы · ‘60·or_default’ ‘60·entry’ ‘73·push’

### R028 learn · 75 – 105 · ветвления 8 

- Вызовы · ‘77·code’ ‘81·observe’ ‘83·gram’ ‘84·observe’ ‘87·count’ ‘87·take_while’ ‘87·take’ ‘87·rev’ ‘87·iter’ ‘91·is_whitespace’ ‘93·observe’ ‘94·is_alphabetic’ ‘94·is_alphabetic’ ‘95·observe’ ‘96·right’ ‘96·right’ ‘102·is_uppercase’ ‘103·observe’
- Циклы · ‘82’
- Замыкания · ‘91’

### R029 weakest · 106 – 118 · ветвления 5 

- Вызовы · ‘107·map’ ‘107·max_by’ ‘107·map’ ‘107·filter’ ‘107·iter’ ‘113·ilog2’ ‘115·deficit’ ‘116·then’ ‘116·total_cmp’ ‘116·cmp’
- Замыкания · ‘109’ ‘115’ ‘116’ ‘117’

### R030 changes · 119 – 126 · ветвления 1 

- Вызовы · ‘120·sort_unstable’ ‘121·dedup’ ‘122·collect’ ‘122·map’ ‘122·drain’
- Замыкания · ‘124’

### R031 posterior_and_decay · 129 – 139 · ветвления 1 

- Вызовы · ‘130·Model::default’ ‘131·observe’ ‘134·observe’
- Макросы · ‘133·assert’ ‘136·assert’

### R032 keyboard_positions_match_both_layouts · 142 – 163 · ветвления 4 

- Циклы · ‘143’ ‘145’ ‘146’
- Вызовы · ‘144·crate::alphabet’ ‘145·chars’ ‘146·unwrap’ ‘146·next’ ‘146·to_uppercase’ ‘147·unwrap_or’ ‘147·position’ ‘147·chars’ ‘149·code’ ‘149·code’
- Макросы · ‘145·format’ ‘151·assert_eq’ ‘152·assert_eq’
- Замыкания · ‘149’

## crates/vektortype-core/src/lib.rs

- Строка 6 · const RU · см. объявление

- Строка 7 · const EN · см. объявление

- Строка 14 · static POSITIONS · map, chars, enumerate

- Строка 56 · enum Mode · см. объявление

- Строка 71 · const MODES · см. объявление

### R033 alphabet · 8 – 10 · ветвления 2 


### R034 positions · 12 – 24 · ветвления 2 

- Вызовы · ‘14·LazyLock::new’ ‘15·map’ ‘17·enumerate’ ‘17·chars’ ‘18·code’
- Замыкания · ‘14’ ‘15’
- Циклы · ‘17’

### R035 code · 26 – 35 · ветвления 6 

- Вызовы · ‘32·is_ascii’ ‘32·to_ascii_lowercase’

### R036 decode · 36 – 46 · ветвления 3 

- Вызовы · ‘37·collect’ ‘37·map’ ‘37·filter’ ‘37·into_iter’ ‘37·to_be_bytes’ ‘41·unwrap’ ‘41·char::from_u32’ ‘41·u32::from’
- Замыкания · ‘39’ ‘40’

### R037 grams · 47 – 53 · ветвления 1 

- Вызовы · ‘48·flat_map’ ‘49·map’ ‘49·windows’ ‘51·fold’ ‘51·iter’ ‘51·u32::from’
- Замыкания · ‘48’ ‘51’ ‘51’

## crates/vektortype-core/src/typing.rs

- Строка 3 · struct Key · us, physical, logical, ch, mods, up

- Строка 12 · struct Event · key, at, expected, repeat, overlap, interruption, hold, iki

- Строка 23 · struct Metrics · elapsed, printable, correct, keys, attempts, first, fixes, pos, overlaps, hold, releases, bins, consistency, fatigue

- Строка 80 · struct Rhythm · samples, n, baseline, error

- Строка 122 · struct Progress · target, matched, metrics, rhythm, reserve, seed, last_us

- Строка 147 · struct Session · target, typed, m, events, model, ru, train, held, active, start, carry, expired, last, rhythm, clean

### R038 ratio · 39 – 41 · ветвления 2 


### R039 cpm · 43 – 49 · ветвления 2 


### R040 net · 50 – 52 · ветвления 1 

- Вызовы · ‘51·cpm’

### R041 gross · 53 – 59 · ветвления 2 


### R042 first_pass · 60 – 62 · ветвления 1 

- Вызовы · ‘61·ratio’

### R043 accuracy · 63 – 65 · ветвления 1 

- Вызовы · ‘64·ratio’

### R044 corrections · 66 – 68 · ветвления 1 

- Вызовы · ‘67·ratio’

### R045 kspc · 69 – 71 · ветвления 1 

- Вызовы · ‘70·ratio’

### R046 safe · 72 – 77 · ветвления 4 

- Вызовы · ‘74·first_pass’ ‘75·corrections’

### R047 accept · 87 – 117 · ветвления 6 

- Вызовы · ‘88·ln’ ‘89·min’ ‘92·sort_unstable_by’ ‘95·abs’ ‘97·sort_unstable_by’ ‘98·abs’ ‘98·max’ ‘104·min’ ‘106·s.iter().sum::<f32>’ ‘106·iter’ ‘107·sqrt’ ‘107·s.iter().map(¦x¦ (x - avg).powi(2)).sum::<f32>’ ‘107·map’ ‘107·iter’ ‘107·powi’ ‘109·exp’ ‘112·get_or_insert’ ‘114·clamp’
- Циклы · ‘94’
- Замыкания · ‘107’

### R048 valid · 132 – 145 · ветвления 10 

- Вызовы · ‘133·count’ ‘133·chars’ ‘135·contains’ ‘136·contains’ ‘137·len’ ‘141·count’ ‘141·filter’ ‘141·iter’ ‘142·len’
- Замыкания · ‘141’

### R049 new · 165 – 186 · ветвления 1 

- Вызовы · ‘166·collect’ ‘166·chars’ ‘167·reserve’ ‘168·reserve’ ‘170·Vec::with_capacity’ ‘170·len’ ‘172·Metrics::default’ ‘173·Vec::with_capacity’ ‘183·Rhythm::default’

### R050 checkpoint · 187 – 202 · ветвления 1 

- Вызовы · ‘189·collect’ ‘189·iter’ ‘190·collect’ ‘190·map’ ‘190·zip’ ‘190·iter’ ‘197·clone’ ‘198·String::new’
- Замыкания · ‘194’

### R051 restore · 203 – 213 · ветвления 3 

- Вызовы · ‘204·Self::new’ ‘205·zip’ ‘205·iter’ ‘206·push’
- Циклы · ‘205’

### R052 elapsed_at · 214 – 216 · ветвления 1 

- Вызовы · ‘215·map_or’ ‘215·saturating_sub’
- Замыкания · ‘215’

### R053 blur · 217 – 222 · ветвления 1 

- Вызовы · ‘218·fill’

### R054 complete · 223 – 225 · ветвления 2 

- Вызовы · ‘224·len’

### R055 input · 226 – 330 · ветвления 22 

- Вызовы · ‘227·len’ ‘231·copied’ ‘231·get’ ‘232·Default::default’ ‘234·get_mut’ ‘237·and_then’ ‘238·saturating_sub’ ‘244·push’ ‘248·is_some_and’ ‘248·is_control’ ‘250·is_some’ ‘252·Some’ ‘258·push’ ‘263·push’ ‘267·pop’ ‘271·code’ ‘273·get_mut’ ‘276·push’ ‘278·saturating_sub’ ‘278·get_or_insert’ ‘282·push’ ‘285·is_none’ ‘286·push’ ‘289·saturating_sub’ ‘289·get_or_insert’ ‘290·map_or’ ‘290·replace’ ‘293·saturating_sub’ ‘295·Some’ ‘303·min’ ‘305·accept’ ‘312·observe’ ‘313·u32::from’ ‘313·code’ ‘319·learn’ ‘327·push’ ‘328·push’
- Замыкания · ‘248’ ‘293’

## crates/vektortype-core/tests/practice.rs

### R056 press · 2 – 18 · ветвления 1 

- Вызовы · ‘4·Some’ ‘7·Key::default’ ‘9·input’ ‘10·input’

### R057 corrections · 20 – 34 · ветвления 2 

- Вызовы · ‘21·Session::new’ ‘21·Model::default’ ‘22·enumerate’ ‘22·chars’ ‘23·press’
- Циклы · ‘22’
- Макросы · ‘25·assert_eq’ ‘26·assert_eq’ ‘27·assert_eq’ ‘28·assert_eq’ ‘29·assert_eq’ ‘30·assert_eq’ ‘31·assert_eq’ ‘32·assert’ ‘33·assert_eq’

### R058 repeat_overlap_and_blur · 36 – 52 · ветвления 1 

- Вызовы · ‘37·Session::new’ ‘37·Model::default’ ‘40·Some’ ‘41·Default::default’ ‘43·input’ ‘44·input’ ‘46·input’ ‘47·blur’ ‘48·input’
- Макросы · ‘45·assert’ ‘49·assert_eq’ ‘50·assert’ ‘51·assert_eq’

### R059 indexed_drill · 54 – 67 · ветвления 2 

- Вызовы · ‘55·Corpus::builtin’ ‘56·unwrap’ ‘56·gram’ ‘58·Model::default’ ‘60·observe’ ‘62·Selector::new’ ‘64·to_owned’ ‘64·unwrap’ ‘64·pick’
- Макросы · ‘57·assert’ ‘65·assert’ ‘66·assert_ne’
- Циклы · ‘59’

### R060 long_session · 69 – 82 · ветвления 3 

- Вызовы · ‘70·Session::new’ ‘70·repeat’ ‘70·Model::default’ ‘73·press’ ‘75·clear’ ‘76·changes’
- Циклы · ‘71’
- Макросы · ‘79·assert’ ‘80·assert_eq’ ‘81·assert_eq’

### R061 deterministic_selection · 85 – 98 · ветвления 1 

- Вызовы · ‘86·Model::default’ ‘87·Selector::new’ ‘87·Corpus::builtin’ ‘88·Selector::new’ ‘88·Corpus::builtin’ ‘89·block’
- Макросы · ‘90·assert_eq’ ‘91·assert_eq’

### R062 first_error_survives_retries · 100 – 111 · ветвления 2 

- Вызовы · ‘101·Session::new’ ‘101·Model::default’ ‘103·enumerate’ ‘103·chars’ ‘104·press’
- Макросы · ‘102·assert_eq’ ‘106·assert_eq’ ‘107·assert_eq’ ‘108·assert_eq’ ‘109·assert_eq’ ‘110·assert_eq’
- Циклы · ‘103’

### R063 block_preserves_pick_order_and_adapts_between_blocks · 114 – 142 · ветвления 5 

- Циклы · ‘115’ ‘126’ ‘128’
- Замыкания · ‘116’ ‘127’ ‘133’
- Вызовы · ‘117·Selector::new’ ‘117·Corpus::builtin’ ‘124·selector’ ‘124·selector’ ‘125·Model::default’ ‘127·fold’ ‘127·bytes’ ‘127·u32::from’ ‘129·observe’ ‘132·join’ ‘132·.collect::<Vec<_>>’ ‘132·filter_map’ ‘133·map’ ‘133·pick’
- Макросы · ‘131·assert’ ‘136·assert_eq’ ‘137·assert_eq’ ‘140·assert_eq’

## crates/vektortype-desktop/src/area.rs

- Строка 14 · struct Geometry · width, layout, boxes, rows, layers

- Строка 86 · struct Area · session, cache, font, colors, first, animated, caret, dest, tick

- Строка 99 · const NAME · см. объявление

- Строка 100 · type Type · см. объявление

- Строка 101 · type ParentType · см. объявление

### R064 new · 23 – 56 · ветвления 3 

- Вызовы · ‘24·collect’ ‘24·iter’ ‘25·create_pango_layout’ ‘25·Some’ ‘26·set_font_description’ ‘26·Some’ ‘26·pango::FontDescription::from_string’ ‘27·set_wrap’ ‘28·set_width’ ‘29·set_spacing’ ‘31·collect’ ‘31·map’ ‘31·char_indices’ ‘34·index_to_pos’ ‘35·Rect::new’ ‘35·px’ ‘35·x’ ‘35·px’ ‘35·y’ ‘35·max’ ‘35·px’ ‘35·width’ ‘35·px’ ‘35·height’ ‘39·Vec::new’ ‘42·chunk_by’ ‘42·y’ ‘42·y’ ‘44·max’ ‘44·y’ ‘44·height’ ‘46·len’ ‘47·push’ ‘54·Default::default’
- Замыкания · ‘30’ ‘33’ ‘42’
- Циклы · ‘42’ ‘43’

### R065 first_visible · 58 – 67 · ветвления 2 

- Вызовы · ‘59·partition_point’
- Замыкания · ‘61’

### R066 paint · 70 – 80 · ветвления 3 

- Вызовы · ‘72·is_none’ ‘73·gtk::Snapshot::new’ ‘74·append_layout’ ‘75·to_node’ ‘78·append_node’

### R067 snapshot · 105 – 189 · ветвления 22 

- Вызовы · ‘106·obj’ ‘107·borrow’ ‘108·as_ref’ ‘109·width’ ‘113·borrow_mut’ ‘114·is_none_or’ ‘114·as_ref’ ‘115·Some’ ‘115·Geometry::new’ ‘115·borrow’ ‘117·unwrap’ ‘117·as_mut’ ‘118·is_empty’ ‘121·borrow’ ‘122·min’ ‘122·len’ ‘123·height’ ‘124·pixel_size’ ‘128·clamp’ ‘128·y’ ‘128·height’ ‘130·save’ ‘131·translate’ ‘131·Point::new’ ‘132·paint’ ‘133·first_visible’ ‘138·y’ ‘138·y’ ‘142·x’ ‘142·width’ ‘142·x’ ‘143·y’ ‘143·height’ ‘143·y’ ‘144·push_clip’ ‘144·Rect::new’ ‘144·x’ ‘144·y’ ‘144·height’ ‘145·paint’ ‘147·append_color’ ‘149·Rect::new’ ‘149·x’ ‘149·y’ ‘149·height’ ‘152·pop’ ‘156·complete’ ‘157·set’ ‘157·x’ ‘158·get’ ‘158·get’ ‘158·x’ ‘159·set’ ‘159·x’ ‘161·get’ ‘161·x’ ‘161·replace’ ‘162·add_tick_callback’ ‘163·imp’ ‘164·get’ ‘164·get’ ‘165·abs’ ‘166·set’ ‘167·get’ ‘169·get’ ‘171·queue_draw’ ‘172·set’ ‘180·append_color’ ‘182·Rect::new’ ‘182·get’ ‘182·y’ ‘182·height’ ‘185·restore’ ‘186·is_none’ ‘186·get’ ‘187·set’ ‘187·Some’ ‘187·Instant::now’
- Замыкания · ‘114’ ‘162’
- Циклы · ‘134’ ‘138’

### R068 set_style · 194 – 209 · ветвления 4 

- Вызовы · ‘195·imp’ ‘196·borrow_mut’ ‘197·borrow’ ‘198·replace’ ‘198·to_owned’ ‘201·borrow’ ‘202·replace’ ‘202·to_vec’ ‘203·as_mut’ ‘204·Default::default’ ‘207·set’ ‘208·queue_draw’

### R069 extend · 210 – 220 · ветвления 1 

- Вызовы · ‘211·borrow_mut’ ‘211·imp’ ‘212·unwrap’ ‘212·as_mut’ ‘213·push’ ‘214·extend’ ‘214·chars’ ‘215·replace’ ‘215·imp’ ‘216·update_property’ ‘216·gtk::accessible::Property::Label’ ‘217·s.target.iter().collect::<String>’ ‘217·iter’ ‘219·queue_draw’

### R070 set · 221 – 227 · ветвления 1 

- Вызовы · ‘222·collect’ ‘222·iter’ ‘223·update_property’ ‘223·gtk::accessible::Property::Label’ ‘224·replace’ ‘224·imp’ ‘224·Some’ ‘225·replace’ ‘225·imp’ ‘226·queue_draw’

## crates/vektortype-desktop/src/benchmark.rs

### R071 schedule · 2 – 76 · ветвления 7 

- Вызовы · ‘9·glib::timeout_add_local_once’ ‘9·Duration::from_millis’ ‘10·get’ ‘10·imp’ ‘11·quit’ ‘20·lines’ ‘20·unwrap_or_default’ ‘20·std::fs::read_to_string’ ‘24·starts_with’ ‘24·starts_with’ ‘25·split_whitespace’ ‘26·to_lowercase’ ‘26·trim_end_matches’ ‘26·unwrap’ ‘26·next’ ‘27·unwrap’ ‘27·parts.next().unwrap().parse::<f64>’ ‘27·unwrap’ ‘27·next’ ‘32·clone’ ‘32·unwrap’ ‘32·as_ref’ ‘32·borrow’ ‘32·imp’ ‘43·benchmark_key’ ‘44·key’ ‘44·gdk::ModifierType::empty’ ‘45·key’ ‘45·gdk::ModifierType::empty’ ‘51·borrow_mut’ ‘52·sort_unstable_by’ ‘59·quit’ ‘61·is_some’ ‘61·env::var_os’ ‘62·Instant::now’ ‘63·cpu_ticks’ ‘64·glib::timeout_add_local_once’ ‘64·Duration::from_secs’ ‘65·unwrap’ ‘65·env::var("VT_IDLE").unwrap().parse::<f64>’ ‘65·unwrap’ ‘65·env::var’ ‘70·finish’ ‘73·finish’
- Замыкания · ‘9’ ‘31’ ‘64’
- Макросы · ‘14·println’ ‘28·println’ ‘47·assert_eq’ ‘54·println’ ‘66·println’
- Циклы · ‘20’ ‘41’ ‘53’

### R072 benchmark_key · 77 – 94 · ветвления 4 

- Вызовы · ‘87·to_owned’ ‘88·to_owned’ ‘91·expect’ ‘91·gdk::Key::from_name’
- Макросы · ‘89·format’ ‘92·assert_eq’

### R073 cpu_ticks · 95 – 106 · ветвления 1 

- Вызовы · ‘96·sum’ ‘96·map’ ‘96·take’ ‘96·skip’ ‘96·split_whitespace’ ‘96·unwrap’ ‘96·rsplit_once’ ‘96·unwrap’ ‘96·std::fs::read_to_string’ ‘104·unwrap’ ‘104·v.parse::<u64>’
- Замыкания · ‘104’

## crates/vektortype-desktop/src/config.rs

- Строка 6 · struct Config · ru, english, theme, font, good, bad, keyboard, metrics, smooth, full_sync, raw_days, weights, seed, mode, words, seconds, vocabulary, punctuation, remember_free, colors

- Строка 126 · static TEMP · см. объявление

- Строка 127 · struct Sandbox · см. объявление

### R074 default · 29 – 52 · ветвления 1 

- Вызовы · ‘34·into’ ‘35·String::new’ ‘36·String::new’ ‘42·Weights::default’ ‘50·Default::default’

### R075 dir · 54 – 71 · ветвления 5 

- Вызовы · ‘55·get’ ‘56·join’ ‘58·PathBuf::from’ ‘58·expect’ ‘58·env::var_os’ ‘59·join’ ‘59·unwrap_or_else’ ‘59·filter’ ‘59·map’ ‘59·env::var_os’ ‘61·is_absolute’ ‘63·join’
- Макросы · ‘59·format’
- Замыкания · ‘61’ ‘62’

### R076 load · 73 – 90 · ветвления 7 

- Циклы · ‘74’
- Вызовы · ‘75·fs::create_dir_all’ ‘75·dir’ ‘77·join’ ‘77·dir’ ‘78·exists’ ‘79·Self::default’ ‘80·save’ ‘81·Ok’ ‘83·toml::from_str’ ‘83·fs::read_to_string’ ‘84·min’ ‘85·clamp’ ‘86·min’ ‘87·clamp’ ‘88·min’ ‘89·Ok’

### R077 save · 91 – 97 · ветвления 4 

- Вызовы · ‘92·dir’ ‘93·join’ ‘94·fs::write’ ‘94·toml::to_string_pretty’ ‘95·fs::rename’ ‘95·join’ ‘96·Ok’
- Макросы · ‘93·format’

### R078 t · 98 – 100 · ветвления 2 


### R079 timed · 101 – 103 · ветвления 2 


### R080 same_lesson · 104 – 120 · ветвления 1 


### R081 profile · 121 – 123 · ветвления 1 


### R082 drop · 129 – 133 · ветвления 2 

- Вызовы · ‘130·get’ ‘131·fs::remove_dir_all’

### R083 isolate · 135 – 144 · ветвления 2 

- Вызовы · ‘136·join’ ‘136·env::temp_dir’ ‘141·fs::create_dir’ ‘142·expect’ ‘142·set’ ‘143·Ok’
- Макросы · ‘136·format’

## crates/vektortype-desktop/src/lesson.rs

### R084 corpus · 8 – 14 · ветвления 2 

- Вызовы · ‘10·unwrap_or_else’ ‘10·find_map’ ‘10·into_iter’ ‘10·join’ ‘10·dir’ ‘10·into’ ‘12·filter’ ‘12·Corpus::open’ ‘12·join’ ‘12·is_some’ ‘12·word’ ‘13·Corpus::builtin’
- Замыкания · ‘12’ ‘12’ ‘13’

### R085 selector · 15 – 43 · ветвления 5 

- Вызовы · ‘16·Selector::new’ ‘17·corpus’ ‘18·m.skills.values().map(¦s¦ s.n as u64).sum::<u64>’ ‘18·map’ ‘18·values’ ‘24·alphabet’ ‘30·count’ ‘30·take_while’ ‘30·chars’ ‘33·is_some_and’ ‘33·get’ ‘34·code’ ‘35·risk’ ‘35·sqrt’ ‘38·fold’ ‘38·take’ ‘38·chars’ ‘39·unwrap’ ‘39·position’ ‘39·chars’
- Замыкания · ‘18’ ‘32’ ‘35’ ‘38’ ‘39’

### R086 passage · 44 – 147 · ветвления 5 

- Вызовы · ‘138·Err’ ‘138·into’ ‘141·Ok’
- Макросы · ‘141·format’

### R087 join_words · 148 – 165 · ветвления 7 

- Вызовы · ‘150·String::with_capacity’ ‘151·enumerate’ ‘153·push’ ‘155·push_str’ ‘158·push’ ‘159·push’
- Циклы · ‘151’

### R088 punctuate · 167 – 173 · ветвления 3 

- Вызовы · ‘169·join_words’ ‘169·split_whitespace’ ‘169·len’

### R089 create · 174 – 248 · ветвления 13 

- Вызовы · ‘183·join_words’ ‘183·split_whitespace’ ‘183·len’ ‘202·wrapping_add’ ‘203·to_owned’ ‘203·len’ ‘206·db::open’ ‘206·join’ ‘206·dir’ ‘207·passage’ ‘210·db::reserve’ ‘212·profile’ ‘224·timed’ ‘229·take’ ‘229·split_whitespace’ ‘230·block’ ‘230·now’ ‘230·count’ ‘230·clone’ ‘231·is_empty’ ‘232·punctuate’ ‘234·join_words’ ‘236·chain’ ‘236·split_whitespace’ ‘237·len’ ‘237·len’ ‘242·is_empty’ ‘243·Err’ ‘243·into’ ‘245·Session::new’ ‘247·Ok’
- Макросы · ‘246·matches’

### R090 unseen_banks · 254 – 264 · ветвления 4 

- Циклы · ‘255’ ‘257’ ‘258’
- Вызовы · ‘256·std::collections::HashSet::new’
- Макросы · ‘259·assert’ ‘262·assert’

### R091 generate_each_mode · 266 – 291 · ветвления 5 

- Вызовы · ‘267·unwrap’ ‘267·crate::config::isolate’ ‘269·enumerate’ ‘269·iter’ ‘273·Default::default’ ‘275·unwrap’ ‘275·std::fs::create_dir_all’ ‘275·dir’ ‘276·Model::default’ ‘277·selector’ ‘278·unwrap’ ‘278·create’
- Циклы · ‘268’ ‘269’
- Макросы · ‘279·assert’ ‘280·assert_eq’ ‘282·assert’

### R092 reserve_limit_punctuation_and_unicode_spaces · 295 – 313 · ветвления 1 

- Вызовы · ‘299·Config::default’ ‘301·Model::default’ ‘302·selector’ ‘304·unwrap’ ‘304·create’ ‘311·unwrap’ ‘311·create’
- Макросы · ‘305·assert_eq’ ‘309·assert_eq’ ‘312·assert_eq’

## crates/vektortype-desktop/src/main.rs

- Строка 22 · type Result · см. объявление

- Строка 39 · struct Practice · area, sel, config, worker, started, origin, offset, epoch, saving, clock, reserve, pending, completed_words, free, numbers, hint, keyboard, showing_metrics, bar, lit, zen, chrome, count, bench, samples

### R093 now · 23 – 28 · ветвления 1 

- Вызовы · ‘24·as_secs’ ‘24·unwrap_or_default’ ‘24·duration_since’ ‘24·SystemTime::now’

### R094 layout_mismatch · 29 – 31 · ветвления 5 

- Вызовы · ‘30·is_alphabetic’ ‘30·is_ascii’ ‘30·code’

### R095 latin_and_cyrillic · 33 – 38 · ветвления 1 

- Макросы · ‘34·assert’ ‘35·assert’

### R096 toggle_zen · 67 – 76 · ветвления 3 

- Вызовы · ‘68·set’ ‘68·get’ ‘69·filter_map’ ‘69·iter’ ‘69·upgrade’ ‘70·set_visible’ ‘70·get’ ‘72·get’ ‘73·refresh’ ‘75·grab_focus’
- Циклы · ‘69’
- Замыкания · ‘69’

### R097 refresh · 77 – 167 · ветвления 23 

- Вызовы · ‘78·get’ ‘81·borrow’ ‘81·imp’ ‘82·unwrap’ ‘82·as_ref’ ‘86·complete’ ‘89·replace’ ‘89·Some’ ‘89·Some’ ‘91·parent’ ‘92·set_opacity’ ‘94·set_opacity’ ‘95·set_opacity’ ‘98·copied’ ‘98·get’ ‘99·light’ ‘99·replace’ ‘101·timed’ ‘102·min’ ‘104·len’ ‘106·fraction’ ‘107·set_fraction’ ‘109·set_changed’ ‘111·refresh_meters’ ‘114·t’ ‘119·t’ ‘122·t’ ‘126·safe’ ‘126·t’ ‘130·t’ ‘131·t’ ‘135·t’ ‘140·t’ ‘144·set_text’ ‘155·weak’ ‘156·is_empty’ ‘157·set_changed’ ‘159·set_changed’ ‘165·set_changed’
- Макросы · ‘109·format’ ‘143·matches’ ‘144·format’ ‘161·format’

### R098 refresh_meters · 168 – 198 · ветвления 10 

- Вызовы · ‘171·into’ ‘171·into’ ‘171·into’ ‘173·timed’ ‘174·saturating_sub’ ‘174·u64::from’ ‘181·safe’ ‘183·into’ ‘195·zip’ ‘195·iter’ ‘196·set_changed’
- Макросы · ‘185·format’ ‘188·format’ ‘190·format’ ‘192·format’
- Циклы · ‘195’

### R099 micros · 199 – 201 · ветвления 1 

- Вызовы · ‘200·as_micros’ ‘200·elapsed’

### R100 flush · 202 – 252 · ветвления 18 

- Вызовы · ‘203·borrow_mut’ ‘203·imp’ ‘204·as_mut’ ‘205·borrow’ ‘208·failed’ ‘209·set_text’ ‘212·is_empty’ ‘216·is_empty’ ‘225·Box::new’ ‘225·db::Batch::take’ ‘225·get’ ‘227·Some’ ‘227·checkpoint’ ‘230·borrow’ ‘231·clone’ ‘231·borrow’ ‘232·micros’ ‘235·clear’ ‘238·Some’ ‘238·clone’ ‘238·borrow’ ‘241·is_err’ ‘241·drain’ ‘244·send’ ‘248·extend’ ‘248·map’ ‘248·into_iter’ ‘249·set_text’
- Макросы · ‘217·matches’ ‘242·eprintln’
- Замыкания · ‘248’

### R101 schedule · 253 – 319 · ветвления 17 

- Вызовы · ‘254·replace’ ‘257·Rc::downgrade’ ‘258·glib::idle_add_local_once’ ‘259·upgrade’ ‘260·set’ ‘261·refresh’ ‘262·borrow_mut’ ‘263·borrow’ ‘263·imp’ ‘264·unwrap’ ‘264·as_ref’ ‘265·take’ ‘278·safe’ ‘279·borrow_mut’ ‘283·min’ ‘285·saturating_sub’ ‘285·count’ ‘285·split_whitespace’ ‘290·pick’ ‘290·now’ ‘292·is_empty’ ‘293·push’ ‘295·push_str’ ‘299·timed’ ‘299·len’ ‘300·drop’ ‘301·drop’ ‘303·take’ ‘304·is_empty’ ‘305·extend’ ‘305·lesson::punctuate’ ‘308·replace’ ‘309·Rc::downgrade’ ‘310·glib::timeout_add_local_once’ ‘310·Duration::from_millis’ ‘311·upgrade’ ‘312·set’ ‘313·flush’
- Замыкания · ‘258’ ‘310’
- Макросы · ‘267·matches’
- Циклы · ‘286’

### R102 next · 320 – 347 · ветвления 3 

- Вызовы · ‘321·flush’ ‘322·unwrap’ ‘322·map’ ‘322·as_mut’ ‘322·borrow_mut’ ‘322·imp’ ‘328·std::mem::take’ ‘332·borrow_mut’ ‘332·lesson::selector’ ‘334·lesson::create’ ‘337·borrow_mut’ ‘338·take’ ‘341·set’ ‘342·set’ ‘343·set’ ‘343·now’ ‘344·refresh’ ‘345·grab_focus’ ‘346·Ok’
- Замыкания · ‘328’

### R103 key · 348 – 443 · ветвления 29 

- Вызовы · ‘349·Instant::now’ ‘351·Some’ ‘353·filter’ ‘353·to_unicode’ ‘353·is_control’ ‘355·borrow_mut’ ‘355·imp’ ‘356·as_mut’ ‘357·is_none’ ‘366·complete’ ‘372·layout_mismatch’ ‘374·set_text’ ‘379·blur’ ‘383·as_micros’ ‘383·duration_since’ ‘385·timed’ ‘386·elapsed_at’ ‘386·u64::from’ ‘391·input’ ‘395·into_glib’ ‘396·bits’ ‘402·complete’ ‘402·is_whitespace’ ‘403·set’ ‘403·get’ ‘405·timed’ ‘405·replace’ ‘406·Rc::downgrade’ ‘407·glib::timeout_add_local’ ‘407·Duration::from_millis’ ‘408·upgrade’ ‘411·borrow_mut’ ‘411·imp’ ‘412·unwrap’ ‘412·as_mut’ ‘413·complete’ ‘414·set’ ‘417·u64::from’ ‘418·min’ ‘418·elapsed_at’ ‘418·micros’ ‘423·drop’ ‘424·refresh’ ‘426·queue_draw’ ‘433·queue_draw’ ‘435·len’ ‘436·schedule’ ‘439·push’ ‘439·borrow_mut’ ‘441·as_secs_f64’ ‘441·elapsed’
- Замыкания · ‘353’ ‘407’
- Макросы · ‘358·matches’

### R104 run · 445 – 830 · ветвления 49 

- Вызовы · ‘452·join’ ‘452·dir’ ‘453·db::open’ ‘454·db::load’ ‘454·profile’ ‘455·lesson::selector’ ‘456·db::resume’ ‘456·profile’ ‘458·now’ ‘460·String::new’ ‘461·to_owned’ ‘462·is_some’ ‘464·Some’ ‘467·std::mem::take’ ‘470·clone’ ‘472·vektortype_core::typing::Session::restore’ ‘480·unwrap_or_default’ ‘480·db::cached’ ‘480·profile’ ‘482·String::new’ ‘484·lesson::create’ ‘486·build’ ‘486·fullscreened’ ‘486·maximized’ ‘486·default_height’ ‘486·default_width’ ‘486·title’ ‘486·gtk::Window::builder’ ‘493·glib::Object::new’ ‘494·set_focusable’ ‘495·gtk::GestureClick::new’ ‘496·downgrade’ ‘497·connect_pressed’ ‘498·upgrade’ ‘499·grab_focus’ ‘502·add_controller’ ‘503·set_vexpand’ ‘504·set_size_request’ ‘505·set_overflow’ ‘506·set’ ‘507·theme’ ‘508·Panel::new’ ‘509·set_child’ ‘509·Some’ ‘510·glib::MainLoop::new’ ‘511·Rc::new’ ‘511·RefCell::new’ ‘513·clone’ ‘514·clone’ ‘515·clone’ ‘516·Rc::new’ ‘517·replace’ ‘517·Some’ ‘517·clone’ ‘518·quit’ ‘521·toolbar::icon’ ‘523·t’ ‘525·toolbar::icon’ ‘527·t’ ‘529·toolbar::icon’ ‘529·t’ ‘530·Rc::new’ ‘530·clone’ ‘531·toolbar::header’ ‘532·append’ ‘533·Panel::new’ ‘534·set_margin_start’ ‘535·set_margin_end’ ‘536·set_margin_top’ ‘537·set_margin_bottom’ ‘538·append’ ‘539·button’ ‘540·toolbar::icon’ ‘542·t’ ‘544·toolbar::deck’ ‘545·append’ ‘546·Panel::new’ ‘547·set_halign’ ‘548·set_margin_top’ ‘549·Panel::new’ ‘550·std::array::from_fn’ ‘551·label’ ‘552·set_width_chars’ ‘553·set_xalign’ ‘554·append’ ‘555·append’ ‘555·label’ ‘559·t’ ‘561·t’ ‘563·t’ ‘569·append’ ‘570·set_visible’ ‘571·append’ ‘572·append’ ‘573·gtk::ProgressBar::new’ ‘574·append’ ‘575·Panel::new’ ‘576·label’ ‘577·set_xalign’ ‘578·set_hexpand’ ‘579·label’ ‘580·append’ ‘581·append’ ‘582·append’ ‘590·then’ ‘593·Keyboard::new’ ‘594·set_margin_top’ ‘595·append’ ‘596·push’ ‘596·upcast’ ‘596·clone’ ‘599·Rc::new’ ‘602·RefCell::new’ ‘602·Some’ ‘602·db::Worker::continuing’ ‘603·Cell::new’ ‘605·now’ ‘606·Cell::new’ ‘607·Cell::new’ ‘608·Instant::now’ ‘609·RefCell::new’ ‘610·Cell::new’ ‘611·Cell::new’ ‘612·RefCell::new’ ‘617·Cell::new’ ‘620·Cell::new’ ‘621·Cell::new’ ‘622·collect’ ‘622·map’ ‘622·iter’ ‘622·downgrade’ ‘624·RefCell::new’ ‘624·Vec::new’ ‘626·Rc::new’ ‘626·RefCell::new’ ‘626·clone’ ‘627·refresh’ ‘629·set_text’ ‘630·t’ ‘633·clone’ ‘634·connect_clicked’ ‘634·toggle_zen’ ‘637·clone’ ‘638·clone’ ‘639·downgrade’ ‘640·clone’ ‘641·connect_clicked’ ‘642·clone’ ‘643·clone’ ‘643·borrow’ ‘644·palette::editor’ ‘645·unwrap’ ‘645·upgrade’ ‘650·replace’ ‘656·downgrade’ ‘657·clone’ ‘658·clone’ ‘659·clone’ ‘660·downgrade’ ‘661·connect_clicked’ ‘662·clone’ ‘663·clone’ ‘664·settings’ ‘665·unwrap’ ‘665·upgrade’ ‘668·clone’ ‘670·replace’ ‘670·Some’ ‘671·quit’ ‘677·downgrade’ ‘678·clone’ ‘679·connect_clicked’ ‘680·is_sensitive’ ‘683·set_sensitive’ ‘684·downgrade’ ‘685·Rc::downgrade’ ‘686·clone’ ‘687·profile’ ‘688·clone’ ‘689·glib::spawn_future_local’ ‘691·gtk::gio::spawn_blocking’ ‘692·and_then’ ‘692·db::open’ ‘692·db::stats’ ‘696·upgrade’ ‘696·upgrade’ ‘696·upgrade’ ‘700·set_sensitive’ ‘702·stats’ ‘705·unwrap’ ‘705·as_ref’ ‘705·borrow’ ‘705·imp’ ‘708·set_text’ ‘708·to_string’ ‘709·set_text’ ‘711·t’ ‘717·clone’ ‘718·clone’ ‘719·connect_clicked’ ‘720·next’ ‘722·quit’ ‘726·gtk::EventControllerKey::new’ ‘728·clone’ ‘729·downgrade’ ‘730·clone’ ‘731·connect_key_pressed’ ‘733·unwrap’ ‘733·upgrade’ ‘735·emit_clicked’ ‘736·emit_clicked’ ‘737·contains’ ‘738·emit_clicked’ ‘740·toggle_zen’ ‘742·is_fullscreen’ ‘743·unfullscreen’ ‘745·fullscreen’ ‘748·emit_clicked’ ‘750·grab_focus’ ‘752·contains’ ‘752·quit’ ‘754·has_focus’ ‘755·intersects’ ‘763·emit_clicked’ ‘764·key’ ‘770·clone’ ‘771·connect_key_released’ ‘771·key’ ‘773·add_controller’ ‘775·clone’ ‘776·connect_is_active_notify’ ‘777·is_active’ ‘778·blur’ ‘778·unwrap’ ‘778·as_mut’ ‘778·borrow_mut’ ‘778·imp’ ‘783·clone’ ‘784·connect_close_request’ ‘785·quit’ ‘789·elapsed’ ‘790·present’ ‘791·grab_focus’ ‘792·elapsed’ ‘794·benchmark::schedule’ ‘794·clone’ ‘794·clone’ ‘796·run’ ‘797·is_empty’ ‘797·borrow’ ‘798·Err’ ‘798·into’ ‘800·is_some_and’ ‘800·as_ref’ ‘800·borrow’ ‘801·same_lesson’ ‘803·complete’ ‘803·unwrap’ ‘803·as_ref’ ‘803·borrow’ ‘803·imp’ ‘805·clear’ ‘805·borrow_mut’ ‘807·flush’ ‘811·close’ ‘811·unwrap’ ‘811·take’ ‘812·is_maximized’ ‘813·is_fullscreen’ ‘815·width’ ‘816·height’ ‘818·destroy’ ‘819·gtk::style_context_remove_provider_for_display’ ‘819·unwrap’ ‘819·gdk::Display::default’ ‘821·take’ ‘823·borrow’ ‘824·clone’ ‘826·clone’ ‘827·clone’ ‘829·Ok’
- Макросы · ‘476·matches’ ‘583·vec’ ‘721·eprintln’
- Замыкания · ‘497’ ‘516’ ‘550’ ‘592’ ‘622’ ‘634’ ‘641’ ‘649’ ‘661’ ‘669’ ‘679’ ‘691’ ‘692’ ‘719’ ‘731’ ‘771’ ‘776’ ‘784’ ‘800’
- Циклы · ‘655’

### R105 main · 831 – 874 · ветвления 21 

- Вызовы · ‘832·Instant::now’ ‘833·collect’ ‘833·env::args’ ‘834·is_some_and’ ‘834·get’ ‘836·Some’ ‘836·config::isolate’ ‘840·Config::load’ ‘841·get’ ‘844·db::open’ ‘844·join’ ‘844·dir’ ‘845·as_str’ ‘846·db::export’ ‘846·std::io::stdout’ ‘847·db::backup’ ‘849·Path::new’ ‘849·ok_or’ ‘849·get’ ‘851·Err’ ‘851·into’ ‘853·Ok’ ‘855·map_err’ ‘855·gtk::init’ ‘856·String::new’ ‘858·db::open’ ‘858·join’ ‘858·dir’ ‘859·is_none’ ‘859·db::resume’ ‘859·profile’ ‘864·run’ ‘865·clone’ ‘869·save’ ‘873·Ok’
- Замыкания · ‘834’ ‘855’
- Макросы · ‘857·matches’
- Циклы · ‘864’

## crates/vektortype-desktop/src/palette.rs

- Строка 18 · const ROLES · см. объявление

### R106 parse · 172 – 174 · ветвления 1 

- Вызовы · ‘173·filter’ ‘173·ok’ ‘173·RGBA::parse’ ‘173·alpha’
- Замыкания · ‘173’

### R107 hex · 175 – 183 · ветвления 1 

- Замыкания · ‘176’
- Вызовы · ‘176·round’
- Макросы · ‘177·format’

### R108 resolved · 184 – 200 · ветвления 3 

- Вызовы · ‘185·collect’ ‘185·map’ ‘185·iter’ ‘193·unwrap_or_else’ ‘193·or_else’ ‘193·and_then’ ‘193·get’ ‘195·parse’ ‘196·parse’ ‘197·unwrap’ ‘197·parse’
- Замыкания · ‘187’ ‘195’ ‘196’ ‘197’

### R109 stylesheet · 201 – 214 · ветвления 3 

- Макросы · ‘202·include_str’
- Вызовы · ‘203·collect’ ‘203·map’ ‘203·zip’ ‘203·iter’ ‘206·hex’ ‘208·String::with_capacity’ ‘208·len’ ‘210·enumerate’ ‘210·split’ ‘211·push_str’
- Замыкания · ‘206’
- Циклы · ‘210’

### R110 apply · 215 – 220 · ветвления 1 

- Вызовы · ‘216·resolved’ ‘217·stylesheet’ ‘218·set_style’ ‘219·load_from_data’

### R111 theme · 221 – 230 · ветвления 1 

- Вызовы · ‘222·gtk::CssProvider::new’ ‘223·apply’ ‘224·gtk::style_context_add_provider_for_display’ ‘225·unwrap’ ‘225·gdk::Display::default’

### R112 editor · 231 – 373 · ветвления 13 

- Вызовы · ‘238·modal’ ‘238·t’ ‘239·Rc::new’ ‘239·RefCell::new’ ‘239·clone’ ‘240·build’ ‘240·row_spacing’ ‘240·column_spacing’ ‘240·gtk::Grid::builder’ ‘244·button’ ‘244·t’ ‘246·gtk::DropDown::from_strings’ ‘246·t’ ‘246·t’ ‘247·set_selected’ ‘248·Panel::new’ ‘249·set_hexpand’ ‘250·append’ ‘251·append’ ‘252·append’ ‘253·button’ ‘253·t’ ‘254·add_css_class’ ‘255·Vec::new’ ‘256·Rc::new’ ‘256·Cell::new’ ‘257·Rc::new’ ‘257·Cell::new’ ‘258·enumerate’ ‘258·zip’ ‘258·iter’ ‘258·resolved’ ‘259·Panel::new’ ‘260·label’ ‘260·t’ ‘261·set_xalign’ ‘262·set_hexpand’ ‘263·gtk::ColorButton::with_rgba’ ‘264·set_use_alpha’ ‘265·set_title’ ‘265·t’ ‘266·gtk::Entry::new’ ‘267·set_width_chars’ ‘268·set_max_length’ ‘269·set_text’ ‘269·hex’ ‘270·add_css_class’ ‘271·set_tooltip_text’ ‘271·Some’ ‘271·t’ ‘272·downgrade’ ‘273·connect_color_set’ ‘274·upgrade’ ‘275·set_text’ ‘275·hex’ ‘275·rgba’ ‘279·clone’ ‘280·clone’ ‘281·clone’ ‘282·clone’ ‘283·clone’ ‘284·clone’ ‘286·append’ ‘287·append’ ‘288·append’ ‘289·attach’ ‘290·connect_changed’ ‘291·text’ ‘292·filter’ ‘292·parse’ ‘292·len’ ‘292·starts_with’ ‘293·has_css_class’ ‘293·is_none’ ‘294·set’ ‘294·get’ ‘294·is_none’ ‘295·is_none’ ‘296·add_css_class’ ‘298·remove_css_class’ ‘300·set_sensitive’ ‘300·get’ ‘303·set_rgba’ ‘304·get’ ‘305·borrow_mut’ ‘306·insert’ ‘306·into’ ‘306·hex’ ‘307·apply’ ‘311·push’ ‘313·build’ ‘313·max_content_height’ ‘313·propagate_natural_height’ ‘313·min_content_height’ ‘313·hscrollbar_policy’ ‘313·child’ ‘313·gtk::ScrolledWindow::builder’ ‘320·append’ ‘321·Panel::new’ ‘322·set_halign’ ‘323·button’ ‘323·t’ ‘324·append’ ‘325·append’ ‘326·append’ ‘327·clone’ ‘328·clone’ ‘329·clone’ ‘330·Rc::new’ ‘331·borrow_mut’ ‘332·clear’ ‘333·clear’ ‘334·clear’ ‘336·set’ ‘337·zip’ ‘337·iter’ ‘337·resolved’ ‘338·set_text’ ‘338·hex’ ‘340·set’ ‘341·apply’ ‘343·clone’ ‘344·connect_selected_notify’ ‘344·r’ ‘344·selected’ ‘345·connect_clicked’ ‘345·restore’ ‘345·selected’ ‘346·clone’ ‘346·clone’ ‘346·clone’ ‘347·connect_close_request’ ‘348·apply’ ‘351·downgrade’ ‘352·connect_clicked’ ‘353·upgrade’ ‘354·close’ ‘357·downgrade’ ‘358·label’ ‘359·set_wrap’ ‘360·append’ ‘361·connect_clicked’ ‘362·clone’ ‘362·borrow’ ‘363·save’ ‘364·set_text’ ‘364·to_string’ ‘367·save’ ‘368·upgrade’ ‘369·destroy’ ‘372·present’
- Циклы · ‘258’ ‘337’
- Замыкания · ‘273’ ‘290’ ‘292’ ‘330’ ‘344’ ‘345’ ‘347’ ‘352’ ‘361’

### R113 palettes_and_legacy_settings · 376 – 401 · ветвления 4 

- Вызовы · ‘377·unwrap’ ‘377·toml::from_str’ ‘380·resolved’ ‘384·to_owned’ ‘385·zip’ ‘385·iter’ ‘386·replace’ ‘386·hex’ ‘396·insert’ ‘396·into’ ‘396·into’ ‘397·insert’ ‘397·into’ ‘397·into’ ‘398·unwrap’ ‘398·toml::from_str’ ‘398·unwrap’ ‘398·toml::to_string’
- Циклы · ‘378’ ‘385’ ‘389’
- Макросы · ‘381·assert_eq’ ‘382·assert_eq’ ‘383·assert_eq’ ‘384·include_str’ ‘386·format’ ‘388·assert_eq’ ‘390·assert’ ‘399·assert_eq’ ‘400·assert_eq’

## crates/vektortype-desktop/src/toolbar.rs

- Строка 7 · type Change · см. объявление

### R114 tool · 8 – 16 · ветвления 2 

- Вызовы · ‘9·button’ ‘10·add_css_class’ ‘12·add_css_class’ ‘14·set_valign’

### R115 action · 17 – 30 · ветвления 1 

- Вызовы · ‘23·clone’ ‘24·clone’ ‘25·connect_clicked’ ‘26·clone’ ‘27·update’ ‘28·change’
- Замыкания · ‘25’

### R116 icon · 31 – 55 · ветвления 4 

- Вызовы · ‘32·gtk::Button::from_icon_name’ ‘33·add_css_class’ ‘34·add_css_class’ ‘35·set_tooltip_text’ ‘35·Some’ ‘36·update_property’ ‘36·gtk::accessible::Property::Label’ ‘37·set_valign’ ‘39·gtk::DrawingArea::new’ ‘40·set_size_request’ ‘41·set_draw_func’ ‘42·color’ ‘42·style_context’ ‘43·set_source_rgb’ ‘43·red’ ‘43·green’ ‘43·blue’ ‘45·rectangle’ ‘47·fill’ ‘49·set_child’ ‘49·Some’ ‘51·b.child().and_downcast::<gtk::Image>’ ‘51·child’ ‘52·set_pixel_size’
- Замыкания · ‘41’
- Циклы · ‘44’

### R117 divider · 56 – 63 · ветвления 1 

- Вызовы · ‘57·gtk::Separator::new’ ‘58·set_margin_start’ ‘59·set_margin_end’ ‘60·set_margin_top’ ‘61·set_margin_bottom’ ‘62·append’

### R118 spacer · 64 – 68 · ветвления 1 

- Вызовы · ‘65·Panel::new’ ‘66·set_hexpand’ ‘67·append’

### R119 header · 69 – 116 · ветвления 3 

- Вызовы · ‘76·Panel::new’ ‘77·set_margin_top’ ‘78·set_margin_start’ ‘79·set_margin_end’ ‘80·gtk::Overlay::new’ ‘81·set_size_request’ ‘87·gtk::DrawingArea::new’ ‘88·add_css_class’ ‘89·set_draw_func’ ‘90·color’ ‘90·style_context’ ‘91·set_source_rgb’ ‘91·red’ ‘91·green’ ‘91·blue’ ‘92·set_line_width’ ‘93·set_line_join’ ‘96·line_to’ ‘96·sin’ ‘96·cos’ ‘98·close_path’ ‘99·stroke’ ‘101·add_overlay’ ‘103·append’ ‘104·append’ ‘104·label’ ‘105·spacer’ ‘106·tool’ ‘106·t’ ‘107·action’ ‘108·append’ ‘109·append’ ‘110·append’ ‘111·append’ ‘112·icon’ ‘112·t’ ‘113·set_widget_name’ ‘114·append’
- Циклы · ‘82’ ‘94’
- Замыкания · ‘89’ ‘107’

### R120 deck · 117 – 267 · ветвления 19 

- Вызовы · ‘124·Panel::new’ ‘125·add_css_class’ ‘126·set_margin_start’ ‘127·set_margin_end’ ‘128·Panel::new’ ‘129·Panel::new’ ‘130·Panel::new’ ‘131·add_css_class’ ‘132·t’ ‘132·t’ ‘133·tool’ ‘133·timed’ ‘134·action’ ‘138·append’ ‘140·append’ ‘141·divider’ ‘142·tool’ ‘143·set_tooltip_text’ ‘143·Some’ ‘143·t’ ‘144·action’ ‘150·append’ ‘152·t’ ‘153·t’ ‘154·t’ ‘156·tool’ ‘157·action’ ‘158·append’ ‘160·set_label’ ‘160·contains’ ‘161·t’ ‘163·add_css_class’ ‘164·modes’ ‘166·add_css_class’ ‘167·append’ ‘168·spacer’ ‘169·divider’ ‘170·tool’ ‘171·set_tooltip_text’ ‘171·Some’ ‘171·t’ ‘172·action’ ‘176·append’ ‘177·icon’ ‘177·t’ ‘179·add_css_class’ ‘181·action’ ‘182·append’ ‘183·append’ ‘184·timed’ ‘192·tool’ ‘192·to_string’ ‘193·action’ ‘202·append’ ‘204·tool’ ‘205·t’ ‘206·contains’ ‘208·contains’ ‘209·set_label’ ‘211·clone’ ‘212·clone’ ‘213·downgrade’ ‘214·connect_clicked’ ‘215·modal’ ‘216·unwrap’ ‘216·upgrade’ ‘218·t’ ‘220·t’ ‘223·set_default_width’ ‘224·gtk::SpinButton::with_range’ ‘225·set_value’ ‘226·append’ ‘227·button’ ‘227·t’ ‘228·add_css_class’ ‘229·append’ ‘230·clone’ ‘231·clone’ ‘232·connect_clicked’ ‘233·clone’ ‘235·value_as_int’ ‘242·cb’ ‘244·present’ ‘246·append’ ‘247·divider’ ‘255·tool’ ‘256·set_tooltip_text’ ‘256·Some’ ‘256·t’ ‘257·action’ ‘261·append’ ‘263·append’ ‘264·append’ ‘264·gtk::Separator::new’ ‘265·append’
- Циклы · ‘132’ ‘151’ ‘191’ ‘248’
- Замыкания · ‘134’ ‘144’ ‘157’ ‘172’ ‘181’ ‘193’ ‘214’ ‘232’ ‘257’
- Макросы · ‘209·format’

## crates/vektortype-desktop/src/ui.rs

- Строка 17 · struct Keyboard · view, keys

### R121 label · 4 – 8 · ветвления 1 

- Вызовы · ‘5·gtk::Label::new’ ‘5·Some’ ‘6·add_css_class’

### R122 set_changed · 9 – 13 · ветвления 2 

- Вызовы · ‘10·as_str’ ‘10·text’ ‘11·set_text’

### R123 button · 14 – 16 · ветвления 1 

- Вызовы · ‘15·gtk::Button::with_label’

### R124 new · 22 – 76 · ветвления 8 

- Вызовы · ‘23·Panel::new’ ‘24·set_halign’ ‘25·Vec::new’ ‘32·Panel::new’ ‘33·set_halign’ ‘34·enumerate’ ‘34·chars’ ‘35·label’ ‘35·to_string’ ‘35·to_uppercase’ ‘37·unwrap_or_default’ ‘37·copied’ ‘37·get’ ‘39·code’ ‘42·add_css_class’ ‘44·risk’ ‘49·set_tooltip_text’ ‘49·Some’ ‘57·add_css_class’ ‘60·saturating_sub’ ‘60·usize::from’ ‘60·starts_with’ ‘63·append’ ‘64·push’ ‘66·append’ ‘68·is_none’ ‘69·label’ ‘70·set_size_request’ ‘71·set_halign’ ‘72·append’ ‘73·push’
- Циклы · ‘31’ ‘34’
- Макросы · ‘49·format’

### R125 light · 77 – 90 · ветвления 5 

- Вызовы · ‘78·map’ ‘78·map’ ‘83·Some’ ‘83·code’ ‘84·remove_css_class’ ‘86·Some’ ‘86·code’ ‘87·add_css_class’
- Циклы · ‘82’

### R126 weak · 92 – 97 · ветвления 1 

- Вызовы · ‘93·join’ ‘93·.collect::<Vec<_>>’ ‘93·filter_map’ ‘94·map’ ‘94·weakest’
- Замыкания · ‘94’

### R127 modal · 98 – 129 · ветвления 3 

- Вызовы · ‘99·build’ ‘99·default_width’ ‘99·destroy_with_parent’ ‘99·modal’ ‘99·transient_for’ ‘99·title’ ‘99·gtk::Window::builder’ ‘106·Panel::new’ ‘113·f’ ‘115·gtk::EventControllerKey::new’ ‘116·downgrade’ ‘117·connect_key_pressed’ ‘119·upgrade’ ‘121·close’ ‘126·add_controller’ ‘127·set_child’ ‘127·Some’
- Циклы · ‘107’
- Замыкания · ‘117’

### R128 stats · 130 – 193 · ветвления 3 

- Вызовы · ‘131·modal’ ‘131·t’ ‘132·append’ ‘132·label’ ‘142·Panel::new’ ‘143·set_homogeneous’ ‘144·zip’ ‘144·iter’ ‘145·t’ ‘146·t’ ‘147·t’ ‘149·append’ ‘149·label’ ‘159·append’ ‘161·fold’ ‘161·copied’ ‘161·iter’ ‘162·.collect::<String>’ ‘162·map’ ‘162·iter’ ‘167·first’ ‘168·spark’ ‘168·collect’ ‘168·map’ ‘168·rev’ ‘168·iter’ ‘169·append’ ‘169·label’ ‘180·append’ ‘180·label’ ‘182·append’ ‘182·label’ ‘183·t’ ‘187·append’ ‘187·Keyboard::new’ ‘187·Some’ ‘188·append’ ‘188·label’ ‘192·present’
- Макросы · ‘133·format’ ‘150·format’ ‘170·format’ ‘180·format’ ‘189·format’
- Циклы · ‘144’
- Замыкания · ‘160’ ‘164’ ‘168’ ‘168’

### R129 modes · 194 – 228 · ветвления 2 


### R130 settings · 229 – 318 · ветвления 7 

- Вызовы · ‘236·modal’ ‘236·t’ ‘237·button’ ‘237·t’ ‘238·downgrade’ ‘239·connect_clicked’ ‘240·upgrade’ ‘241·close’ ‘243·upgrade’ ‘244·emit_clicked’ ‘247·append’ ‘248·gtk::DropDown::from_strings’ ‘248·modes’ ‘249·set_selected’ ‘250·gtk::DropDown::from_strings’ ‘251·set_selected’ ‘253·gtk::Entry::new’ ‘254·set_text’ ‘255·set_max_length’ ‘256·set_placeholder_text’ ‘256·Some’ ‘257·t’ ‘259·gtk::Entry::new’ ‘260·set_text’ ‘262·t’ ‘262·mode.upcast_ref::<gtk::Widget>’ ‘263·t’ ‘263·upcast_ref’ ‘264·t’ ‘264·upcast_ref’ ‘265·t’ ‘265·upcast_ref’ ‘267·Panel::new’ ‘268·set_homogeneous’ ‘269·label’ ‘270·set_xalign’ ‘271·append’ ‘272·append’ ‘273·append’ ‘276·gtk::CheckButton::with_label’ ‘277·set_active’ ‘278·append’ ‘281·check’ ‘281·t’ ‘282·check’ ‘282·t’ ‘283·check’ ‘283·t’ ‘284·check’ ‘285·t’ ‘291·check’ ‘292·button’ ‘292·t’ ‘293·add_css_class’ ‘294·append’ ‘295·clone’ ‘296·connect_clicked’ ‘297·clone’ ‘298·selected’ ‘299·selected’ ‘303·set_selected’ ‘305·is_empty’ ‘305·trim’ ‘305·text’ ‘306·grab_focus’ ‘309·is_active’ ‘310·is_active’ ‘311·is_active’ ‘312·is_active’ ‘313·is_active’ ‘314·to_string’ ‘314·text’ ‘315·apply’ ‘315·to_string’ ‘315·text’ ‘317·present’
- Замыкания · ‘239’ ‘275’ ‘296’
- Циклы · ‘261’

## crates/vektortype-storage/examples/measure.rs

### R131 measure · 10 – 24 · ветвления 2 

- Вызовы · ‘11·Vec::with_capacity’ ‘13·Instant::now’ ‘14·f’ ‘15·push’ ‘15·as_secs_f64’ ‘15·elapsed’ ‘17·sort_unstable_by’
- Циклы · ‘12’
- Макросы · ‘18·println’

### R132 main · 25 – 114 · ветвления 11 

- Вызовы · ‘26·join’ ‘26·env::temp_dir’ ‘33·fs::create_dir’ ‘34·join’ ‘35·db::open’ ‘36·Path::new’ ‘37·measure’ ‘38·black_box’ ‘38·unwrap’ ‘38·Corpus::open’ ‘40·Selector::new’ ‘40·unwrap’ ‘40·Corpus::open’ ‘41·Model::default’ ‘42·size’ ‘43·unwrap’ ‘43·word’ ‘44·vektortype_core::grams’ ‘45·observe’ ‘48·measure’ ‘49·black_box’ ‘49·unwrap’ ‘49·pick’ ‘51·measure’ ‘52·black_box’ ‘52·block’ ‘54·collect’ ‘54·chars’ ‘55·measure’ ‘56·learn’ ‘58·Session::new’ ‘58·repeat’ ‘58·Model::default’ ‘60·measure’ ‘62·input’ ‘66·Some’ ‘67·Default::default’ ‘71·input’ ‘76·Default::default’ ‘81·db::Batch::take’ ‘82·truncate’ ‘83·measure’ ‘84·unwrap’ ‘84·db::write’ ‘86·any’ ‘86·env::args’ ‘90·execute’ ‘102·drop’ ‘103·measure’ ‘104·unwrap’ ‘104·db::open’ ‘106·black_box’ ‘106·unwrap’ ‘106·db::cached’ ‘108·db::open’ ‘111·drop’ ‘112·fs::remove_dir_all’ ‘113·Ok’
- Макросы · ‘26·format’ ‘97·assert_eq’ ‘103·format’ ‘105·assert’
- Замыкания · ‘37’ ‘48’ ‘51’ ‘55’ ‘60’ ‘83’ ‘86’ ‘103’
- Циклы · ‘42’ ‘44’ ‘88’

## crates/vektortype-storage/src/lib.rs

- Строка 85 · struct Resume · id, started, state

- Строка 105 · struct Batch · profile, mode, started, m, events, skills, finish, done, next, progress

- Строка 236 · type Job · см. объявление

- Строка 237 · struct Worker · tx, handle

- Строка 268 · struct Stats · periods, practice, transfer, history, bins

### R133 open · 12 – 27 · ветвления 13 

- Вызовы · ‘13·Connection::open’ ‘14·busy_timeout’ ‘14·std::time::Duration::from_secs’ ‘15·execute_batch’ ‘16·pragma_update’ ‘17·pragma_query_value’ ‘17·r.get::<_, i32>’ ‘19·execute_batch’ ‘20·execute_batch’ ‘22·execute_batch’ ‘24·Err’ ‘26·Ok’
- Замыкания · ‘17’
- Макросы · ‘19·include_str’ ‘20·include_str’ ‘22·include_str’

### R134 load · 28 – 50 · ветвления 12 

- Вызовы · ‘29·Model::default’ ‘30·prepare’ ‘33·query_map’ ‘34·Ok’ ‘35·get’ ‘37·get’ ‘38·get’ ‘39·get’ ‘40·get’ ‘41·get’ ‘42·get’ ‘47·insert’ ‘49·Ok’
- Циклы · ‘33’
- Замыкания · ‘33’

### R135 reserve · 51 – 67 · ветвления 5 

- Вызовы · ‘52·transaction’ ‘53·unwrap_or’ ‘53·optional’ ‘53·query_row’ ‘57·r.get::<_, usize>’ ‘61·execute’ ‘65·commit’ ‘66·Ok’
- Макросы · ‘56·params’ ‘63·params’
- Замыкания · ‘57’

### R136 hash · 68 – 71 · ветвления 1 

- Вызовы · ‘69·fold’ ‘69·bytes’ ‘70·wrapping_add’ ‘70·wrapping_mul’
- Замыкания · ‘70’

### R137 cached · 72 – 84 · ветвления 5 

- Вызовы · ‘73·optional’ ‘73·query_row’ ‘77·r.get::<_, String>’ ‘80·Ok’ ‘80·and_then’ ‘81·split_once’ ‘82·then’ ‘82·len’ ‘82·is_empty’ ‘82·ok’ ‘82·parse’ ‘82·Some’ ‘82·hash’ ‘82·to_owned’
- Замыкания · ‘77’ ‘80’ ‘82’

### R138 resume · 90 – 104 · ветвления 6 

- Вызовы · ‘91·optional’ ‘91·query_row’ ‘97·Ok’ ‘97·get’ ‘97·get’ ‘97·r.get::<_, Vec<u8>>’ ‘100·Ok’ ‘100·and_then’ ‘101·ok’ ‘101·serde_json::from_slice’ ‘102·then_some’ ‘102·valid’
- Макросы · ‘96·params’
- Замыкания · ‘97’ ‘100’

### R139 take · 118 – 134 · ветвления 2 

- Вызовы · ‘120·clamp’ ‘120·len’ ‘121·std::mem::replace’ ‘121·Vec::with_capacity’ ‘128·changes’ ‘130·complete’ ‘132·then’ ‘132·checkpoint’
- Замыкания · ‘132’

### R140 write · 136 – 232 · ветвления 28 

- Вызовы · ‘138·map_err’ ‘138·transpose’ ‘138·map’ ‘138·as_ref’ ‘143·rusqlite::Error::ToSqlConversionFailure’ ‘143·Box::new’ ‘144·transaction’ ‘149·execute’ ‘150·execute’ ‘154·last_insert_rowid’ ‘157·map’ ‘158·execute’ ‘158·prepare_cached’ ‘183·prepare_cached’ ‘186·execute’ ‘204·prepare_cached’ ‘206·execute’ ‘210·execute’ ‘210·prepare_cached’ ‘213·execute’ ‘213·prepare_cached’ ‘219·execute’ ‘224·execute’ ‘229·commit’ ‘230·Some’ ‘231·Ok’
- Замыкания · ‘143’
- Макросы · ‘152·params’ ‘163·params’ ‘186·params’ ‘206·params’ ‘211·params’ ‘221·params’ ‘226·params’
- Циклы · ‘184’ ‘205’

### R141 prune · 233 – 235 · ветвления 1 

- Вызовы · ‘234·execute’

### R142 start · 242 – 244 · ветвления 1 

- Вызовы · ‘243·Self::continuing’

### R143 continuing · 245 – 256 · ветвления 4 

- Вызовы · ‘246·mpsc::sync_channel::<Job>’ ‘247·thread::spawn’ ‘250·write’ ‘252·prune’ ‘253·Ok’
- Замыкания · ‘247’
- Циклы · ‘249’

### R144 send · 257 – 259 · ветвления 1 

- Вызовы · ‘258·try_send’

### R145 close · 260 – 265 · ветвления 2 

- Вызовы · ‘261·drop’ ‘262·map_err’ ‘262·join’
- Замыкания · ‘264’

### R146 stats · 275 – 298 · ветвления 17 

- Вызовы · ‘276·Stats::default’ ‘277·enumerate’ ‘277·iter’ ‘278·query_row’ ‘278·Ok’ ‘278·get’ ‘278·get’ ‘278·get’ ‘280·query_row’ ‘280·Ok’ ‘280·get’ ‘280·get’ ‘281·prepare’ ‘282·query’ ‘283·next’ ‘285·enumerate’ ‘285·iter_mut’ ‘286·get’ ‘288·push’ ‘289·zip’ ‘289·iter_mut’ ‘292·iter’ ‘292·r.get::<_, Vec<u8>>(10)?.as_chunks::<4>’ ‘292·r.get::<_, Vec<u8>>’ ‘294·u32::from_le_bytes’ ‘297·Ok’
- Циклы · ‘277’ ‘283’ ‘285’ ‘289’
- Макросы · ‘278·params’
- Замыкания · ‘278’ ‘280’

### R147 backup · 299 – 302 · ветвления 2 

- Вызовы · ‘300·execute’ ‘300·as_ref’ ‘300·to_string_lossy’ ‘301·Ok’

### R148 export · 303 – 326 · ветвления 15 

- Вызовы · ‘307·prepare’ ‘308·column_count’ ‘310·query’ ‘311·next’ ‘317·get_ref’ ‘325·Ok’
- Макросы · ‘309·writeln’ ‘315·write’ ‘318·write’ ‘319·write’ ‘323·writeln’
- Циклы · ‘311’ ‘312’

### R149 drain · 328 – 330 · ветвления 1 

- Вызовы · ‘329·map_err’ ‘329·send’
- Замыкания · ‘329’

### R150 failed · 331 – 333 · ветвления 1 

- Вызовы · ‘332·is_finished’

### R151 backpressure · 336 – 370 · ветвления 2 

- Вызовы · ‘337·mpsc::sync_channel’ ‘340·thread::spawn’ ‘341·drop’ ‘341·unwrap’ ‘341·recv’ ‘342·Ok’ ‘345·Session::new’ ‘345·Model::default’ ‘347·Box::new’ ‘347·Batch::take’ ‘348·Session::new’ ‘348·Model::default’ ‘354·mpsc::sync_channel’ ‘357·thread::spawn’ ‘357·Ok’ ‘359·unwrap’ ‘359·send’ ‘359·b’ ‘360·push’ ‘360·Event::default’ ‘361·send’ ‘361·Box::new’ ‘361·Batch::take’ ‘364·unwrap’ ‘364·drain’ ‘368·unwrap’ ‘368·close’ ‘369·unwrap’ ‘369·close’
- Замыкания · ‘340’ ‘346’ ‘357’
- Макросы · ‘363·assert_eq’ ‘366·panic’

## crates/vektortype-storage/tests/storage.rs

### R152 restart_and_prune · 8 – 61 · ветвления 3 

- Вызовы · ‘9·join’ ‘9·std::env::temp_dir’ ‘17·unwrap’ ‘17·open’ ‘18·Worker::start’ ‘20·Session::new’ ‘20·Model::default’ ‘21·enumerate’ ‘21·chars’ ‘22·input’ ‘26·Some’ ‘27·Default::default’ ‘32·Batch::take’ ‘35·as_secs’ ‘35·unwrap’ ‘35·duration_since’ ‘35·std::time::SystemTime::now’ ‘41·Some’ ‘42·unwrap’ ‘42·drain’ ‘42·Box::new’ ‘44·unwrap’ ‘44·close’ ‘45·unwrap’ ‘45·open’ ‘47·unwrap’ ‘47·execute’ ‘52·unwrap’ ‘52·stats’ ‘57·unwrap’ ‘57·execute’ ‘59·drop’ ‘60·unwrap’ ‘60·std::fs::remove_file’
- Макросы · ‘9·format’ ‘41·format’ ‘46·assert_eq’ ‘49·assert’ ‘50·assert_eq’ ‘51·assert’ ‘53·assert_eq’ ‘54·assert_eq’ ‘55·assert_eq’ ‘56·assert_eq’ ‘58·assert_eq’
- Циклы · ‘19’ ‘21’

### R153 migrate_resume_and_finish_once · 64 – 140 · ветвления 4 

- Вызовы · ‘65·join’ ‘65·std::env::temp_dir’ ‘73·unwrap’ ‘73·rusqlite::Connection::open’ ‘74·unwrap’ ‘74·execute_batch’ ‘76·unwrap’ ‘76·execute’ ‘78·drop’ ‘79·unwrap’ ‘79·open’ ‘81·Session::new’ ‘81·Model::default’ ‘86·Some’ ‘87·Default::default’ ‘89·input’ ‘90·input’ ‘99·enumerate’ ‘99·chars’ ‘100·press’ ‘102·Batch::take’ ‘103·unwrap’ ‘103·as_mut’ ‘103·into’ ‘104·Worker::start’ ‘105·unwrap’ ‘105·drain’ ‘105·Box::new’ ‘106·unwrap’ ‘106·close’ ‘107·unwrap’ ‘107·open’ ‘110·unwrap’ ‘110·unwrap’ ‘110·resume’ ‘112·Session::restore’ ‘112·unwrap’ ‘112·load’ ‘117·press’ ‘119·enumerate’ ‘119·chars’ ‘120·press’ ‘125·Batch::take’ ‘126·unwrap’ ‘126·write’ ‘126·Some’ ‘138·drop’ ‘139·unwrap’ ‘139·std::fs::remove_file’
- Макросы · ‘65·format’ ‘74·include_str’ ‘80·assert_eq’ ‘108·assert’ ‘109·assert’ ‘111·assert_eq’ ‘113·assert_eq’ ‘114·assert_eq’ ‘115·assert_ne’ ‘116·assert_eq’ ‘118·assert_eq’ ‘122·assert’ ‘123·assert_eq’ ‘124·assert_eq’ ‘127·assert’ ‘132·assert_eq’ ‘134·assert_eq’
- Замыкания · ‘82’
- Циклы · ‘99’ ‘119’ ‘128’

### R154 corrupt_checkpoint_does_not_replace_skills · 143 – 163 · ветвления 1 

- Вызовы · ‘144·unwrap’ ‘144·open’ ‘144·std::path::Path::new’ ‘145·Session::new’ ‘145·Model::default’ ‘146·input’ ‘148·Some’ ‘149·Default::default’ ‘153·Batch::take’ ‘154·unwrap’ ‘154·write’ ‘155·unwrap’ ‘155·execute’
- Макросы · ‘156·assert’ ‘157·assert_eq’ ‘158·assert’

### R155 successive_autosaves_replace_mask_and_preserve_bin_bytes · 166 – 195 · ветвления 2 

- Вызовы · ‘167·unwrap’ ‘167·open’ ‘167·std::path::Path::new’ ‘168·Session::new’ ‘168·Model::default’ ‘170·enumerate’ ‘170·chars’ ‘171·input’ ‘174·Some’ ‘176·Default::default’ ‘181·Batch::take’ ‘182·unwrap’ ‘182·write’ ‘183·unwrap’ ‘183·unwrap’ ‘183·resume’ ‘185·Session::restore’ ‘185·Model::default’
- Циклы · ‘170’
- Макросы · ‘184·assert_eq’ ‘186·assert_eq’ ‘187·assert_eq’ ‘189·assert_eq’

## tools/corpus-compiler/src/main.rs

### R156 main · 2 – 14 · ветвления 10 

- Вызовы · ‘3·collect’ ‘3·env::args_os’ ‘4·len’ ‘5·Err’ ‘5·into’ ‘7·vektortype_core::corpus::compile’ ‘7·fs::read_to_string’ ‘8·with_extension’ ‘8·PathBuf::from’ ‘9·fs::File::create_new’ ‘10·write_all’ ‘11·sync_all’ ‘12·fs::rename’ ‘13·Ok’
- Макросы · ‘8·format’
