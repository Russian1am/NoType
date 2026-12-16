# Индекс операций Rust

Координаты относятся к указанной версии до раскрытия макросов. Первая строка функции задаёт её область. Замыкания и итераторы учитываются внутри владельца. Отдельные строки A141–A188 уточняют наиболее важные части. Вложенный put также входит в compile. У каждого замыкания и цикла есть локальный идентификатор вида «файл / функция / строка / порядковый номер в строке». Вызовы перечислены по началу выражения, включая цепочки. Ветвления — структурная оценка 1 + if, циклы, дополнительные ветви match, &&, || и ?. В неё включены замыкания, порождённый машинный код не анализируется.


## crates/vektortype-core/benches/selection.rs

### A001 bench · 3 – 7 · ветвления 1 

- Вызовы · ‘4·Selector::new’ ‘4·Corpus::builtin’ ‘5·Model::default’ ‘6·bench_function’ ‘6·iter’ ‘6·block’
- Замыкания · ‘6’ ‘6’

## crates/vektortype-core/src/adaptive.rs

- Строка 5 · struct Weights · см. объявление

- Строка 11 · struct Selector · corpus, weights, seed, allowed, limit, mode, ease, recent

### A002 default · 7 – 9 · ветвления 1 

- Вызовы · ‘8·Self’

### A003 new · 22 – 33 · ветвления 1 

- Вызовы · ‘26·Weights::default’ ‘31·VecDeque::with_capacity’

### A004 random · 34 – 37 · ветвления 1 

- Вызовы · ‘35·wrapping_add’ ‘35·wrapping_mul’

### A005 pick · 38 – 133 · ветвления 19 

- Вызовы · ‘41·or_else’ ‘41·weakest’ ‘41·weakest’ ‘43·weakest’ ‘45·max’ ‘45·min’ ‘45·size’ ‘46·random’ ‘48·Vec::with_capacity’ ‘50·extend’ ‘50·take_while’ ‘50·take’ ‘50·matching’ ‘55·extend’ ‘55·min’ ‘57·extend’ ‘57·map’ ‘57·min’ ‘58·sort_unstable’ ‘59·dedup’ ‘61·word’ ‘69·grams’ ‘70·unwrap_or_default’ ‘70·copied’ ‘70·get’ ‘71·deficit’ ‘72·retention’ ‘73·confidence’ ‘74·risk’ ‘75·sqrt’ ‘77·Some’ ‘80·map_or’ ‘80·position’ ‘80·rev’ ‘80·iter’ ‘86·map_or’ ‘86·back’ ‘87·count_ones’ ‘87·max’ ‘87·count_ones’ ‘89·max’ ‘96·abs’ ‘112·position’ ‘112·rev’ ‘112·iter’ ‘117·sort_unstable_by’ ‘117·total_cmp’ ‘120·count’ ‘120·take_while’ ‘120·iter’ ‘122·is_finite’ ‘127·random’ ‘128·len’ ‘129·pop_front’ ‘131·push_back’ ‘132·Some’ ‘132·word’
- Замыкания · ‘41’ ‘50’ ‘57’ ‘84’ ‘85’ ‘86’ ‘112’ ‘117’ ‘122’
- Циклы · ‘60’ ‘69’
- Макросы · ‘100·matches’

### A006 block · 134 – 145 · ветвления 4 

- Вызовы · ‘135·String::new’ ‘137·pick’ ‘138·is_empty’ ‘139·push’ ‘141·push_str’
- Циклы · ‘136’

## crates/vektortype-core/src/corpus.rs

- Строка 9 · const HEADER · см. объявление

- Строка 10 · const ROW · см. объявление

- Строка 11 · struct Word · text, ids, mask, frequency, transfer, difficulty, punctuation

- Строка 98 · enum Data · см. объявление

- Строка 102 · struct Corpus · data, n, start, count

### A007 compile · 20 – 97 · ветвления 13 

- Вызовы · ‘21·Vec::new’ ‘22·HashSet::new’ ‘23·BTreeMap::<u32, Vec<u32>>::new’ ‘24·split_whitespace’ ‘25·insert’ ‘28·collect’ ‘28·map’ ‘28·chars’ ‘29·len’ ‘30·all’ ‘30·chars’ ‘32·contains’ ‘32·alphabet’ ‘34·Err’ ‘36·len’ ‘37·grams’ ‘38·or_default’ ‘38·entry’ ‘39·last’ ‘39·Some’ ‘40·push’ ‘43·push’ ‘45·len’ ‘47·Err’ ‘47·into’ ‘50·copy_from_slice’ ‘53·copy_from_slice’ ‘53·to_le_bytes’ ‘55·put’ ‘56·enumerate’ ‘56·iter’ ‘58·len’ ‘59·put’ ‘60·len’ ‘61·len’ ‘62·min’ ‘62·len’ ‘63·contains’ ‘64·fold’ ‘64·chars’ ‘65·unwrap_or’ ‘65·position’ ‘65·chars’ ‘65·alphabet’ ‘67·copy_from_slice’ ‘67·to_le_bytes’ ‘68·ln’ ‘68·ln’ ‘69·.sum::<f32>’ ‘69·map’ ‘69·grams’ ‘70·ln’ ‘70·len’ ‘72·count’ ‘72·grams’ ‘73·ln’ ‘74·copy_from_slice’ ‘74·to_le_bytes’ ‘75·copy_from_slice’ ‘75·to_le_bytes’ ‘76·extend’ ‘76·as_bytes’ ‘77·extend’ ‘79·len’ ‘80·put’ ‘81·put’ ‘81·len’ ‘82·resize’ ‘82·len’ ‘83·enumerate’ ‘83·into_iter’ ‘85·len’ ‘86·put’ ‘87·put’ ‘88·put’ ‘88·len’ ‘90·extend’ ‘90·to_le_bytes’ ‘93·len’ ‘94·map_err’ ‘94·u32::try_from’ ‘95·put’ ‘96·Ok’
- Циклы · ‘24’ ‘37’ ‘56’ ‘83’ ‘89’
- Замыкания · ‘32’ ‘64’ ‘65’ ‘70’ ‘94’
- Макросы · ‘32·matches’ ‘34·format’ ‘49·vec’

### A008 put · 52 – 54 · ветвления 1 

- Вызовы · ‘53·copy_from_slice’ ‘53·to_le_bytes’

### A009 read · 108 – 110 · ветвления 1 

- Вызовы · ‘109·u32::from_le_bytes’ ‘109·unwrap’ ‘109·try_into’

### A010 bytes · 112 – 117 · ветвления 2 


### A011 parse · 118 – 138 · ветвления 11 

- Вызовы · ‘125·bytes’ ‘126·len’ ‘126·read’ ‘126·len’ ‘129·read’ ‘129·read’ ‘129·read’ ‘131·checked_mul’ ‘132·checked_add’ ‘132·checked_mul’ ‘132·len’ ‘137·Some’

### A012 builtin · 139 – 146 · ветвления 2 

- Макросы · ‘141·include_str’ ‘143·include_str’
- Вызовы · ‘145·unwrap’ ‘145·Self::parse’ ‘145·Data::Built’ ‘145·unwrap’ ‘145·compile’

### A013 open · 147 – 153 · ветвления 3 

- Вызовы · ‘148·ok’ ‘148·File::open’ ‘151·ok’ ‘151·Mmap::map’ ‘152·Self::parse’ ‘152·Data::File’

### A014 size · 154 – 156 · ветвления 1 


### A015 word · 157 – 184 · ветвления 11 

- Вызовы · ‘161·bytes’ ‘163·read’ ‘164·checked_add’ ‘166·checked_add’ ‘169·ok’ ‘169·std::str::from_utf8’ ‘171·is_empty’ ‘171·eq’ ‘171·map’ ‘171·chars’ ‘171·copied’ ‘171·iter’ ‘174·f32::from_le_bytes’ ‘174·unwrap’ ‘174·try_into’ ‘175·Some’ ‘178·u64::from_le_bytes’ ‘178·unwrap’ ‘178·try_into’ ‘179·val’ ‘180·val’
- Замыкания · ‘174’

### A016 matching · 185 – 208 · ветвления 4 

- Вызовы · ‘186·bytes’ ‘192·cmp’ ‘192·read’ ‘196·read’ ‘197·saturating_mul’ ‘197·read’ ‘198·unwrap_or_default’ ‘198·get’ ‘198·saturating_add’ ‘203·filter’ ‘203·map’ ‘203·iter’ ‘203·data.as_chunks::<4>’ ‘206·read’
- Циклы · ‘189’
- Замыкания · ‘206’ ‘207’

### A017 bounds · 211 – 224 · ветвления 1 

- Вызовы · ‘212·unwrap’ ‘212·compile’ ‘214·fill’ ‘221·pop’
- Макросы · ‘213·assert’ ‘215·assert’ ‘222·assert’ ‘223·assert’

### A018 expanded_vocabularies_are_unique_and_indexed · 227 – 252 · ветвления 4 

- Циклы · ‘228’ ‘236’ ‘238’
- Макросы · ‘229·include_str’ ‘230·include_str’ ‘234·assert_eq’ ‘235·assert_eq’ ‘239·assert’ ‘245·assert’
- Вызовы · ‘232·unwrap’ ‘232·compile’ ‘233·unwrap’ ‘233·Corpus::parse’ ‘233·Data::Built’ ‘237·unwrap’ ‘237·word’ ‘238·grams’ ‘242·collect’ ‘242·take’ ‘242·split_whitespace’ ‘243·crate::adaptive::Selector::new’

## crates/vektortype-core/src/learner.rs

- Строка 4 · struct Skill · n, errors, mean, var, last, fixes

- Строка 35 · struct Model · skills, dirty

- Строка 39 · const CONTEXT · см. объявление

### A019 risk · 13 – 15 · ветвления 1 


### A020 confidence · 16 – 18 · ветвления 1 


### A021 retention · 19 – 25 · ветвления 2 

- Вызовы · ‘23·exp’ ‘23·max’

### A022 deficit · 26 – 32 · ветвления 1 

- Вызовы · ‘27·min’ ‘27·risk’ ‘29·sqrt’

### A023 right · 40 – 50 · ветвления 2 

- Вызовы · ‘41·unwrap_or’ ‘41·position’ ‘41·chars’ ‘41·alphabet’ ‘43·code’ ‘43·code’
- Замыкания · ‘43’
- Макросы · ‘46·matches’ ‘48·matches’

### A024 gram · 51 – 60 · ветвления 6 

- Циклы · ‘53’
- Вызовы · ‘53·get’ ‘53·checked_sub’ ‘54·is_whitespace’ ‘54·code’ ‘57·code’ ‘59·Some’

### A025 observe · 62 – 77 · ветвления 4 

- Вызовы · ‘63·or_default’ ‘63·entry’ ‘76·push’

### A026 learn · 78 – 108 · ветвления 8 

- Вызовы · ‘80·code’ ‘84·observe’ ‘86·gram’ ‘87·observe’ ‘90·count’ ‘90·take_while’ ‘90·take’ ‘90·rev’ ‘90·iter’ ‘94·is_whitespace’ ‘96·observe’ ‘97·is_alphabetic’ ‘97·is_alphabetic’ ‘98·observe’ ‘99·right’ ‘99·right’ ‘105·is_uppercase’ ‘106·observe’
- Циклы · ‘85’
- Замыкания · ‘94’

### A027 weakest · 109 – 120 · ветвления 5 

- Вызовы · ‘110·map’ ‘110·max_by’ ‘110·filter’ ‘110·iter’ ‘116·ilog2’ ‘118·then’ ‘118·total_cmp’ ‘118·deficit’ ‘118·deficit’ ‘118·cmp’
- Замыкания · ‘112’ ‘118’ ‘119’

### A028 changes · 121 – 128 · ветвления 1 

- Вызовы · ‘122·sort_unstable’ ‘123·dedup’ ‘124·collect’ ‘124·map’ ‘124·drain’
- Замыкания · ‘126’

### A029 posterior_and_decay · 131 – 141 · ветвления 1 

- Вызовы · ‘132·Model::default’ ‘133·observe’ ‘136·observe’
- Макросы · ‘135·assert’ ‘138·assert’

## crates/vektortype-core/src/lib.rs

- Строка 6 · const RU · см. объявление

- Строка 7 · const EN · см. объявление

- Строка 41 · enum Mode · см. объявление

- Строка 56 · const MODES · см. объявление

### A030 alphabet · 8 – 10 · ветвления 2 


### A031 code · 11 – 20 · ветвления 6 

- Вызовы · ‘17·is_ascii’ ‘17·to_ascii_lowercase’

### A032 decode · 21 – 31 · ветвления 3 

- Вызовы · ‘22·collect’ ‘22·map’ ‘22·filter’ ‘22·into_iter’ ‘22·to_be_bytes’ ‘26·unwrap’ ‘26·char::from_u32’ ‘26·u32::from’
- Замыкания · ‘24’ ‘25’

### A033 grams · 32 – 38 · ветвления 1 

- Вызовы · ‘33·flat_map’ ‘34·map’ ‘34·windows’ ‘36·fold’ ‘36·iter’ ‘36·u32::from’
- Замыкания · ‘33’ ‘36’ ‘36’

## crates/vektortype-core/src/typing.rs

- Строка 3 · struct Key · us, physical, logical, ch, mods, up

- Строка 12 · struct Event · key, at, expected, repeat, overlap, interruption, hold, iki

- Строка 23 · struct Metrics · elapsed, printable, correct, keys, attempts, first, fixes, pos, overlaps, hold, releases, bins, consistency, fatigue

- Строка 80 · struct Rhythm · samples, n, baseline, error

- Строка 122 · struct Progress · target, matched, metrics, rhythm, reserve, seed, last_us

- Строка 147 · struct Session · target, typed, m, events, model, ru, train, held, active, start, carry, expired, last, rhythm, clean

### A034 ratio · 39 – 41 · ветвления 2 


### A035 cpm · 43 – 49 · ветвления 2 


### A036 net · 50 – 52 · ветвления 1 

- Вызовы · ‘51·cpm’

### A037 gross · 53 – 59 · ветвления 2 


### A038 first_pass · 60 – 62 · ветвления 1 

- Вызовы · ‘61·ratio’

### A039 accuracy · 63 – 65 · ветвления 1 

- Вызовы · ‘64·ratio’

### A040 corrections · 66 – 68 · ветвления 1 

- Вызовы · ‘67·ratio’

### A041 kspc · 69 – 71 · ветвления 1 

- Вызовы · ‘70·ratio’

### A042 safe · 72 – 77 · ветвления 4 

- Вызовы · ‘74·first_pass’ ‘75·corrections’

### A043 accept · 87 – 117 · ветвления 6 

- Вызовы · ‘88·ln’ ‘89·min’ ‘92·sort_unstable_by’ ‘95·abs’ ‘97·sort_unstable_by’ ‘98·abs’ ‘98·max’ ‘104·min’ ‘106·s.iter().sum::<f32>’ ‘106·iter’ ‘107·sqrt’ ‘107·s.iter().map(¦x¦ (x - avg).powi(2)).sum::<f32>’ ‘107·map’ ‘107·iter’ ‘107·powi’ ‘109·exp’ ‘112·get_or_insert’ ‘114·clamp’
- Циклы · ‘94’
- Замыкания · ‘107’

### A044 valid · 132 – 145 · ветвления 10 

- Вызовы · ‘133·count’ ‘133·chars’ ‘135·contains’ ‘136·contains’ ‘137·len’ ‘141·count’ ‘141·filter’ ‘141·iter’ ‘142·len’
- Замыкания · ‘141’

### A045 new · 165 – 186 · ветвления 1 

- Вызовы · ‘166·collect’ ‘166·chars’ ‘167·reserve’ ‘168·reserve’ ‘170·Vec::with_capacity’ ‘170·len’ ‘172·Metrics::default’ ‘173·Vec::with_capacity’ ‘183·Rhythm::default’

### A046 checkpoint · 187 – 202 · ветвления 1 

- Вызовы · ‘189·collect’ ‘189·iter’ ‘190·collect’ ‘190·map’ ‘190·zip’ ‘190·iter’ ‘197·clone’ ‘198·String::new’
- Замыкания · ‘194’

### A047 restore · 203 – 213 · ветвления 3 

- Вызовы · ‘204·Self::new’ ‘205·zip’ ‘205·iter’ ‘206·push’
- Циклы · ‘205’

### A048 elapsed_at · 214 – 216 · ветвления 1 

- Вызовы · ‘215·map_or’ ‘215·saturating_sub’
- Замыкания · ‘215’

### A049 blur · 217 – 222 · ветвления 1 

- Вызовы · ‘218·fill’

### A050 complete · 223 – 225 · ветвления 2 

- Вызовы · ‘224·len’

### A051 input · 226 – 330 · ветвления 22 

- Вызовы · ‘227·len’ ‘231·copied’ ‘231·get’ ‘232·Default::default’ ‘234·get_mut’ ‘237·and_then’ ‘238·saturating_sub’ ‘244·push’ ‘248·is_some_and’ ‘248·is_control’ ‘250·is_some’ ‘252·Some’ ‘258·push’ ‘263·push’ ‘267·pop’ ‘271·code’ ‘273·get_mut’ ‘276·push’ ‘278·saturating_sub’ ‘278·get_or_insert’ ‘282·push’ ‘285·is_none’ ‘286·push’ ‘289·saturating_sub’ ‘289·get_or_insert’ ‘290·map_or’ ‘290·replace’ ‘293·saturating_sub’ ‘295·Some’ ‘303·min’ ‘305·accept’ ‘312·observe’ ‘313·u32::from’ ‘313·code’ ‘319·learn’ ‘327·push’ ‘328·push’
- Замыкания · ‘248’ ‘293’

## crates/vektortype-core/tests/practice.rs

### A052 press · 2 – 18 · ветвления 1 

- Вызовы · ‘4·Some’ ‘7·Key::default’ ‘9·input’ ‘10·input’

### A053 corrections · 20 – 34 · ветвления 2 

- Вызовы · ‘21·Session::new’ ‘21·Model::default’ ‘22·enumerate’ ‘22·chars’ ‘23·press’
- Циклы · ‘22’
- Макросы · ‘25·assert_eq’ ‘26·assert_eq’ ‘27·assert_eq’ ‘28·assert_eq’ ‘29·assert_eq’ ‘30·assert_eq’ ‘31·assert_eq’ ‘32·assert’ ‘33·assert_eq’

### A054 repeat_overlap_and_blur · 36 – 52 · ветвления 1 

- Вызовы · ‘37·Session::new’ ‘37·Model::default’ ‘40·Some’ ‘41·Default::default’ ‘43·input’ ‘44·input’ ‘46·input’ ‘47·blur’ ‘48·input’
- Макросы · ‘45·assert’ ‘49·assert_eq’ ‘50·assert’ ‘51·assert_eq’

### A055 indexed_drill · 54 – 67 · ветвления 2 

- Вызовы · ‘55·Corpus::builtin’ ‘56·unwrap’ ‘56·gram’ ‘58·Model::default’ ‘60·observe’ ‘62·Selector::new’ ‘64·to_owned’ ‘64·unwrap’ ‘64·pick’
- Макросы · ‘57·assert’ ‘65·assert’ ‘66·assert_ne’
- Циклы · ‘59’

### A056 long_session · 69 – 82 · ветвления 3 

- Вызовы · ‘70·Session::new’ ‘70·repeat’ ‘70·Model::default’ ‘73·press’ ‘75·clear’ ‘76·changes’
- Циклы · ‘71’
- Макросы · ‘79·assert’ ‘80·assert_eq’ ‘81·assert_eq’

### A057 deterministic_selection · 85 – 98 · ветвления 1 

- Вызовы · ‘86·Model::default’ ‘87·Selector::new’ ‘87·Corpus::builtin’ ‘88·Selector::new’ ‘88·Corpus::builtin’ ‘89·block’
- Макросы · ‘90·assert_eq’ ‘91·assert_eq’

### A058 first_error_survives_retries · 100 – 111 · ветвления 2 

- Вызовы · ‘101·Session::new’ ‘101·Model::default’ ‘103·enumerate’ ‘103·chars’ ‘104·press’
- Макросы · ‘102·assert_eq’ ‘106·assert_eq’ ‘107·assert_eq’ ‘108·assert_eq’ ‘109·assert_eq’ ‘110·assert_eq’
- Циклы · ‘103’

## crates/vektortype-desktop/src/area.rs

- Строка 14 · struct Geometry · width, layout, boxes

- Строка 22 · struct Area · session, cache, font, colors, first, animated, caret, dest, tick

- Строка 35 · const NAME · см. объявление

- Строка 36 · type Type · см. объявление

- Строка 37 · type ParentType · см. объявление

### A059 snapshot · 41 – 145 · ветвления 22 

- Вызовы · ‘42·obj’ ‘43·borrow’ ‘44·as_ref’ ‘45·width’ ‘49·borrow_mut’ ‘50·is_none_or’ ‘50·as_ref’ ‘51·collect’ ‘51·iter’ ‘52·create_pango_layout’ ‘52·Some’ ‘53·set_font_description’ ‘53·Some’ ‘53·pango::FontDescription::from_string’ ‘54·borrow’ ‘56·set_wrap’ ‘57·set_width’ ‘58·set_spacing’ ‘60·collect’ ‘60·map’ ‘60·char_indices’ ‘63·index_to_pos’ ‘64·Rect::new’ ‘64·px’ ‘64·x’ ‘64·px’ ‘64·y’ ‘64·max’ ‘64·px’ ‘64·width’ ‘64·px’ ‘64·height’ ‘67·Some’ ‘73·unwrap’ ‘73·as_ref’ ‘74·is_empty’ ‘77·borrow’ ‘78·min’ ‘78·len’ ‘79·height’ ‘80·pixel_size’ ‘84·clamp’ ‘84·y’ ‘84·height’ ‘86·save’ ‘87·translate’ ‘87·Point::new’ ‘88·append_layout’ ‘94·y’ ‘94·y’ ‘98·x’ ‘98·width’ ‘98·x’ ‘99·y’ ‘99·height’ ‘99·y’ ‘100·push_clip’ ‘100·Rect::new’ ‘100·x’ ‘100·y’ ‘100·height’ ‘101·append_layout’ ‘103·append_color’ ‘105·Rect::new’ ‘105·x’ ‘105·y’ ‘105·height’ ‘108·pop’ ‘112·complete’ ‘113·set’ ‘113·x’ ‘114·get’ ‘114·get’ ‘114·x’ ‘115·set’ ‘115·x’ ‘117·get’ ‘117·x’ ‘117·replace’ ‘118·add_tick_callback’ ‘119·imp’ ‘120·get’ ‘120·get’ ‘121·abs’ ‘122·set’ ‘123·get’ ‘125·get’ ‘127·queue_draw’ ‘128·set’ ‘136·append_color’ ‘138·Rect::new’ ‘138·get’ ‘138·y’ ‘138·height’ ‘141·restore’ ‘142·is_none’ ‘142·get’ ‘143·set’ ‘143·Some’ ‘143·Instant::now’
- Замыкания · ‘50’ ‘59’ ‘62’ ‘118’
- Циклы · ‘90’ ‘94’

### A060 extend · 150 – 160 · ветвления 1 

- Вызовы · ‘151·borrow_mut’ ‘151·imp’ ‘152·unwrap’ ‘152·as_mut’ ‘153·push’ ‘154·extend’ ‘154·chars’ ‘155·replace’ ‘155·imp’ ‘156·update_property’ ‘156·gtk::accessible::Property::Label’ ‘157·s.target.iter().collect::<String>’ ‘157·iter’ ‘159·queue_draw’

### A061 set · 161 – 167 · ветвления 1 

- Вызовы · ‘162·collect’ ‘162·iter’ ‘163·update_property’ ‘163·gtk::accessible::Property::Label’ ‘164·replace’ ‘164·imp’ ‘164·Some’ ‘165·replace’ ‘165·imp’ ‘166·queue_draw’

## crates/vektortype-desktop/src/config.rs

- Строка 6 · struct Config · ru, english, theme, font, good, bad, keyboard, metrics, smooth, full_sync, raw_days, weights, seed, mode, words, seconds, vocabulary, punctuation, remember_free, colors

- Строка 126 · static TEMP · см. объявление

- Строка 127 · struct Sandbox · см. объявление

### A062 default · 29 – 52 · ветвления 1 

- Вызовы · ‘34·into’ ‘35·String::new’ ‘36·String::new’ ‘42·Weights::default’ ‘50·Default::default’

### A063 dir · 54 – 71 · ветвления 5 

- Вызовы · ‘55·get’ ‘56·join’ ‘58·PathBuf::from’ ‘58·expect’ ‘58·env::var_os’ ‘59·join’ ‘59·unwrap_or_else’ ‘59·filter’ ‘59·map’ ‘59·env::var_os’ ‘61·is_absolute’ ‘63·join’
- Макросы · ‘59·format’
- Замыкания · ‘61’ ‘62’

### A064 load · 73 – 90 · ветвления 7 

- Циклы · ‘74’
- Вызовы · ‘75·fs::create_dir_all’ ‘75·dir’ ‘77·join’ ‘77·dir’ ‘78·exists’ ‘79·Self::default’ ‘80·save’ ‘81·Ok’ ‘83·toml::from_str’ ‘83·fs::read_to_string’ ‘84·min’ ‘85·clamp’ ‘86·min’ ‘87·clamp’ ‘88·min’ ‘89·Ok’

### A065 save · 91 – 97 · ветвления 4 

- Вызовы · ‘92·dir’ ‘93·join’ ‘94·fs::write’ ‘94·toml::to_string_pretty’ ‘95·fs::rename’ ‘95·join’ ‘96·Ok’
- Макросы · ‘93·format’

### A066 t · 98 – 100 · ветвления 2 


### A067 timed · 101 – 103 · ветвления 2 


### A068 same_lesson · 104 – 120 · ветвления 1 


### A069 profile · 121 – 123 · ветвления 1 


### A070 drop · 129 – 133 · ветвления 2 

- Вызовы · ‘130·get’ ‘131·fs::remove_dir_all’

### A071 isolate · 135 – 144 · ветвления 2 

- Вызовы · ‘136·join’ ‘136·env::temp_dir’ ‘141·fs::create_dir’ ‘142·expect’ ‘142·set’ ‘143·Ok’
- Макросы · ‘136·format’

## crates/vektortype-desktop/src/lesson.rs

### A072 corpus · 8 – 14 · ветвления 2 

- Вызовы · ‘10·unwrap_or_else’ ‘10·find_map’ ‘10·into_iter’ ‘10·join’ ‘10·dir’ ‘10·into’ ‘12·filter’ ‘12·Corpus::open’ ‘12·join’ ‘12·is_some’ ‘12·word’ ‘13·Corpus::builtin’
- Замыкания · ‘12’ ‘12’ ‘13’

### A073 selector · 15 – 43 · ветвления 5 

- Вызовы · ‘16·Selector::new’ ‘17·corpus’ ‘18·m.skills.values().map(¦s¦ s.n as u64).sum::<u64>’ ‘18·map’ ‘18·values’ ‘24·alphabet’ ‘30·count’ ‘30·take_while’ ‘30·chars’ ‘33·is_some_and’ ‘33·get’ ‘34·code’ ‘35·risk’ ‘35·sqrt’ ‘38·fold’ ‘38·take’ ‘38·chars’ ‘39·unwrap’ ‘39·position’ ‘39·chars’
- Замыкания · ‘18’ ‘32’ ‘35’ ‘38’ ‘39’

### A074 passage · 44 – 147 · ветвления 5 

- Вызовы · ‘138·Err’ ‘138·into’ ‘141·Ok’
- Макросы · ‘141·format’

### A075 punctuate · 148 – 163 · ветвления 5 

- Вызовы · ‘150·join’ ‘150·.collect::<Vec<_>>’ ‘150·map’ ‘150·enumerate’ ‘150·split_whitespace’ ‘156·to_string’
- Замыкания · ‘153’
- Макросы · ‘154·format’ ‘155·format’

### A076 create · 164 – 235 · ветвления 12 

- Вызовы · ‘173·join’ ‘173·free.split_whitespace().collect::<Vec<_>>’ ‘173·split_whitespace’ ‘192·wrapping_add’ ‘193·to_owned’ ‘193·len’ ‘196·db::open’ ‘196·join’ ‘196·dir’ ‘197·passage’ ‘200·db::reserve’ ‘202·profile’ ‘214·timed’ ‘219·count’ ‘219·split_whitespace’ ‘220·block’ ‘220·now’ ‘220·saturating_sub’ ‘221·join’ ‘221·.collect::<Vec<_>>’ ‘221·take’ ‘221·split_whitespace’ ‘226·punctuate’ ‘229·is_empty’ ‘230·Err’ ‘230·into’ ‘232·Session::new’ ‘234·Ok’
- Макросы · ‘221·format’ ‘233·matches’

### A077 unseen_banks · 241 – 251 · ветвления 4 

- Циклы · ‘242’ ‘244’ ‘245’
- Вызовы · ‘243·std::collections::HashSet::new’
- Макросы · ‘246·assert’ ‘249·assert’

### A078 generate_each_mode · 253 – 278 · ветвления 5 

- Вызовы · ‘254·unwrap’ ‘254·crate::config::isolate’ ‘256·enumerate’ ‘256·iter’ ‘260·Default::default’ ‘262·unwrap’ ‘262·std::fs::create_dir_all’ ‘262·dir’ ‘263·Model::default’ ‘264·selector’ ‘265·unwrap’ ‘265·create’
- Циклы · ‘255’ ‘256’
- Макросы · ‘266·assert’ ‘267·assert_eq’ ‘269·assert’

## crates/vektortype-desktop/src/main.rs

- Строка 21 · type Result · см. объявление

- Строка 38 · struct Practice · area, sel, config, worker, started, origin, offset, epoch, saving, clock, reserve, pending, completed_words, free, numbers, hint, keyboard, bar, lit, zen, chrome, count, bench, samples

### A079 now · 22 – 27 · ветвления 1 

- Вызовы · ‘23·as_secs’ ‘23·unwrap_or_default’ ‘23·duration_since’ ‘23·SystemTime::now’

### A080 layout_mismatch · 28 – 30 · ветвления 5 

- Вызовы · ‘29·is_alphabetic’ ‘29·is_ascii’ ‘29·code’

### A081 latin_and_cyrillic · 32 – 37 · ветвления 1 

- Макросы · ‘33·assert’ ‘34·assert’

### A082 toggle_zen · 65 – 71 · ветвления 2 

- Вызовы · ‘66·set’ ‘66·get’ ‘67·filter_map’ ‘67·iter’ ‘67·upgrade’ ‘68·set_visible’ ‘68·get’ ‘70·grab_focus’
- Циклы · ‘67’
- Замыкания · ‘67’

### A083 refresh · 72 – 172 · ветвления 28 

- Вызовы · ‘73·borrow’ ‘73·imp’ ‘74·unwrap’ ‘74·as_ref’ ‘78·complete’ ‘80·parent’ ‘81·set_opacity’ ‘83·set_opacity’ ‘84·set_opacity’ ‘85·copied’ ‘85·get’ ‘86·light’ ‘86·replace’ ‘87·set_fraction’ ‘87·timed’ ‘88·min’ ‘90·len’ ‘92·set_text’ ‘95·into’ ‘95·into’ ‘95·into’ ‘97·timed’ ‘98·saturating_sub’ ‘98·u64::from’ ‘105·safe’ ‘107·into’ ‘119·zip’ ‘119·iter’ ‘120·set_text’ ‘123·t’ ‘128·t’ ‘131·t’ ‘135·safe’ ‘135·t’ ‘139·t’ ‘140·t’ ‘144·t’ ‘149·t’ ‘153·set_text’ ‘163·is_empty’ ‘163·weak’ ‘164·set_text’ ‘170·set_text’
- Макросы · ‘93·format’ ‘109·format’ ‘112·format’ ‘114·format’ ‘116·format’ ‘152·matches’ ‘153·format’ ‘164·format’
- Циклы · ‘119’

### A084 micros · 173 – 175 · ветвления 1 

- Вызовы · ‘174·as_micros’ ‘174·elapsed’

### A085 flush · 176 – 226 · ветвления 18 

- Вызовы · ‘177·borrow_mut’ ‘177·imp’ ‘178·as_mut’ ‘179·borrow’ ‘182·failed’ ‘183·set_text’ ‘186·is_empty’ ‘190·is_empty’ ‘199·Box::new’ ‘199·db::Batch::take’ ‘199·get’ ‘201·Some’ ‘201·checkpoint’ ‘204·borrow’ ‘205·clone’ ‘205·borrow’ ‘206·micros’ ‘209·clear’ ‘212·Some’ ‘212·clone’ ‘212·borrow’ ‘215·is_err’ ‘215·drain’ ‘218·send’ ‘222·extend’ ‘222·map’ ‘222·into_iter’ ‘223·set_text’
- Макросы · ‘191·matches’ ‘216·eprintln’
- Замыкания · ‘222’

### A086 schedule · 227 – 288 · ветвления 16 

- Вызовы · ‘228·replace’ ‘231·Rc::downgrade’ ‘232·glib::idle_add_local_once’ ‘233·upgrade’ ‘234·set’ ‘235·refresh’ ‘236·borrow_mut’ ‘237·borrow’ ‘237·imp’ ‘238·unwrap’ ‘238·as_ref’ ‘248·get’ ‘250·safe’ ‘251·borrow_mut’ ‘252·take’ ‘253·count’ ‘253·split_whitespace’ ‘257·min’ ‘259·pick’ ‘259·now’ ‘261·is_empty’ ‘262·push’ ‘264·push_str’ ‘268·timed’ ‘268·len’ ‘269·drop’ ‘270·drop’ ‘272·take’ ‘273·is_empty’ ‘274·extend’ ‘274·lesson::punctuate’ ‘277·replace’ ‘278·Rc::downgrade’ ‘279·glib::timeout_add_local_once’ ‘279·Duration::from_millis’ ‘280·upgrade’ ‘281·set’ ‘282·flush’
- Замыкания · ‘232’ ‘279’
- Макросы · ‘239·matches’
- Циклы · ‘252’

### A087 next · 289 – 316 · ветвления 3 

- Вызовы · ‘290·flush’ ‘291·unwrap’ ‘291·map’ ‘291·as_mut’ ‘291·borrow_mut’ ‘291·imp’ ‘297·std::mem::take’ ‘301·borrow_mut’ ‘301·lesson::selector’ ‘303·lesson::create’ ‘306·borrow_mut’ ‘307·take’ ‘310·set’ ‘311·set’ ‘312·set’ ‘312·now’ ‘313·refresh’ ‘314·grab_focus’ ‘315·Ok’
- Замыкания · ‘297’

### A088 key · 317 – 410 · ветвления 28 

- Вызовы · ‘318·Instant::now’ ‘320·Some’ ‘322·filter’ ‘322·to_unicode’ ‘322·is_control’ ‘324·borrow_mut’ ‘324·imp’ ‘325·as_mut’ ‘326·is_none’ ‘335·complete’ ‘341·layout_mismatch’ ‘343·set_text’ ‘348·blur’ ‘352·as_micros’ ‘352·duration_since’ ‘354·timed’ ‘355·elapsed_at’ ‘355·u64::from’ ‘360·input’ ‘364·into_glib’ ‘365·bits’ ‘371·complete’ ‘371·is_whitespace’ ‘372·set’ ‘372·get’ ‘374·timed’ ‘374·replace’ ‘375·Rc::downgrade’ ‘376·glib::timeout_add_local’ ‘376·Duration::from_millis’ ‘377·upgrade’ ‘380·borrow_mut’ ‘380·imp’ ‘381·unwrap’ ‘381·as_mut’ ‘382·complete’ ‘383·set’ ‘386·u64::from’ ‘387·min’ ‘387·elapsed_at’ ‘387·micros’ ‘392·drop’ ‘393·refresh’ ‘394·queue_draw’ ‘400·queue_draw’ ‘402·len’ ‘403·schedule’ ‘406·push’ ‘406·borrow_mut’ ‘408·as_secs_f64’ ‘408·elapsed’
- Замыкания · ‘322’ ‘376’
- Макросы · ‘327·matches’

### A089 run · 412 – 837 · ветвления 54 

- Вызовы · ‘419·join’ ‘419·dir’ ‘420·db::open’ ‘421·db::load’ ‘421·profile’ ‘422·lesson::selector’ ‘423·db::resume’ ‘423·profile’ ‘425·now’ ‘427·String::new’ ‘428·to_owned’ ‘429·is_some’ ‘431·Some’ ‘434·std::mem::take’ ‘437·clone’ ‘439·vektortype_core::typing::Session::restore’ ‘447·unwrap_or_default’ ‘447·db::cached’ ‘447·profile’ ‘449·String::new’ ‘451·lesson::create’ ‘453·build’ ‘453·fullscreened’ ‘453·maximized’ ‘453·default_height’ ‘453·default_width’ ‘453·title’ ‘453·gtk::Window::builder’ ‘460·glib::Object::new’ ‘461·set_focusable’ ‘462·gtk::GestureClick::new’ ‘463·downgrade’ ‘464·connect_pressed’ ‘465·upgrade’ ‘466·grab_focus’ ‘469·add_controller’ ‘470·set_vexpand’ ‘471·set_size_request’ ‘472·set_overflow’ ‘473·set’ ‘474·theme’ ‘475·Panel::new’ ‘476·set_child’ ‘476·Some’ ‘477·glib::MainLoop::new’ ‘478·Rc::new’ ‘478·RefCell::new’ ‘480·clone’ ‘481·clone’ ‘482·clone’ ‘483·Rc::new’ ‘484·replace’ ‘484·Some’ ‘484·clone’ ‘485·quit’ ‘488·toolbar::icon’ ‘490·t’ ‘492·toolbar::icon’ ‘494·t’ ‘496·toolbar::icon’ ‘496·t’ ‘497·toolbar::header’ ‘498·unwrap’ ‘498·head.last_child().and_downcast::<gtk::Button>’ ‘498·last_child’ ‘499·append’ ‘500·Panel::new’ ‘501·set_margin_start’ ‘502·set_margin_end’ ‘503·set_margin_top’ ‘504·set_margin_bottom’ ‘505·append’ ‘506·button’ ‘507·toolbar::icon’ ‘509·t’ ‘511·toolbar::deck’ ‘512·append’ ‘513·Panel::new’ ‘514·set_halign’ ‘515·set_margin_top’ ‘516·Panel::new’ ‘517·std::array::from_fn’ ‘518·label’ ‘519·set_width_chars’ ‘520·set_xalign’ ‘521·append’ ‘522·append’ ‘522·label’ ‘526·t’ ‘528·t’ ‘530·t’ ‘536·append’ ‘537·set_visible’ ‘538·append’ ‘539·append’ ‘540·gtk::ProgressBar::new’ ‘541·append’ ‘542·Panel::new’ ‘543·label’ ‘544·set_xalign’ ‘545·set_hexpand’ ‘546·label’ ‘547·append’ ‘548·append’ ‘549·append’ ‘550·Keyboard::new’ ‘551·set_margin_top’ ‘553·append’ ‘556·upcast’ ‘557·upcast’ ‘558·upcast’ ‘559·upcast’ ‘559·clone’ ‘560·upcast’ ‘561·upcast’ ‘561·clone’ ‘563·Rc::new’ ‘565·clone’ ‘566·RefCell::new’ ‘566·Some’ ‘566·db::Worker::continuing’ ‘567·Cell::new’ ‘569·now’ ‘570·Cell::new’ ‘571·Cell::new’ ‘572·Instant::now’ ‘573·RefCell::new’ ‘574·Cell::new’ ‘575·Cell::new’ ‘576·RefCell::new’ ‘583·Cell::new’ ‘584·Cell::new’ ‘585·collect’ ‘585·map’ ‘585·iter’ ‘585·downgrade’ ‘587·RefCell::new’ ‘587·Vec::new’ ‘589·Rc::new’ ‘589·RefCell::new’ ‘589·clone’ ‘590·refresh’ ‘592·set_text’ ‘593·t’ ‘596·clone’ ‘597·connect_clicked’ ‘597·toggle_zen’ ‘600·clone’ ‘601·clone’ ‘602·downgrade’ ‘603·clone’ ‘604·connect_clicked’ ‘605·clone’ ‘606·clone’ ‘606·borrow’ ‘607·palette::editor’ ‘608·unwrap’ ‘608·upgrade’ ‘613·replace’ ‘619·downgrade’ ‘620·clone’ ‘621·clone’ ‘622·clone’ ‘623·downgrade’ ‘624·connect_clicked’ ‘625·clone’ ‘626·clone’ ‘627·settings’ ‘628·unwrap’ ‘628·upgrade’ ‘631·clone’ ‘633·replace’ ‘633·Some’ ‘634·quit’ ‘640·downgrade’ ‘641·clone’ ‘642·connect_clicked’ ‘643·and_then’ ‘643·db::open’ ‘643·db::stats’ ‘643·profile’ ‘645·stats’ ‘646·unwrap’ ‘646·upgrade’ ‘648·unwrap’ ‘648·as_ref’ ‘648·borrow’ ‘648·imp’ ‘651·set_text’ ‘651·to_string’ ‘656·clone’ ‘657·clone’ ‘658·connect_clicked’ ‘659·next’ ‘661·quit’ ‘665·gtk::EventControllerKey::new’ ‘667·clone’ ‘668·downgrade’ ‘669·clone’ ‘670·connect_key_pressed’ ‘672·unwrap’ ‘672·upgrade’ ‘674·emit_clicked’ ‘675·emit_clicked’ ‘676·contains’ ‘677·emit_clicked’ ‘679·toggle_zen’ ‘681·is_fullscreen’ ‘682·unfullscreen’ ‘684·fullscreen’ ‘687·emit_clicked’ ‘689·grab_focus’ ‘691·contains’ ‘691·quit’ ‘693·has_focus’ ‘694·intersects’ ‘702·emit_clicked’ ‘703·key’ ‘709·clone’ ‘710·connect_key_released’ ‘710·key’ ‘712·add_controller’ ‘714·clone’ ‘715·connect_is_active_notify’ ‘716·is_active’ ‘717·blur’ ‘717·unwrap’ ‘717·as_mut’ ‘717·borrow_mut’ ‘717·imp’ ‘722·clone’ ‘723·connect_close_request’ ‘724·quit’ ‘728·elapsed’ ‘729·present’ ‘730·grab_focus’ ‘731·elapsed’ ‘733·clone’ ‘734·clone’ ‘735·glib::timeout_add_local_once’ ‘735·Duration::from_millis’ ‘736·get’ ‘736·imp’ ‘737·quit’ ‘746·lines’ ‘746·unwrap_or_default’ ‘746·std::fs::read_to_string’ ‘750·starts_with’ ‘750·starts_with’ ‘751·split_whitespace’ ‘752·to_lowercase’ ‘752·trim_end_matches’ ‘752·unwrap’ ‘752·next’ ‘753·unwrap’ ‘753·parts.next().unwrap().parse::<f64>’ ‘753·unwrap’ ‘753·next’ ‘758·clone’ ‘758·unwrap’ ‘758·as_ref’ ‘758·borrow’ ‘758·imp’ ‘769·benchmark_key’ ‘770·key’ ‘770·gdk::ModifierType::empty’ ‘771·key’ ‘771·gdk::ModifierType::empty’ ‘777·borrow_mut’ ‘778·sort_unstable_by’ ‘785·quit’ ‘787·is_some’ ‘787·env::var_os’ ‘788·Instant::now’ ‘789·cpu_ticks’ ‘790·glib::timeout_add_local_once’ ‘790·Duration::from_secs’ ‘791·unwrap’ ‘791·env::var("VT_IDLE").unwrap().parse::<f64>’ ‘791·unwrap’ ‘791·env::var’ ‘796·finish’ ‘799·finish’ ‘803·run’ ‘804·is_empty’ ‘804·borrow’ ‘805·Err’ ‘805·into’ ‘807·is_some_and’ ‘807·as_ref’ ‘807·borrow’ ‘808·same_lesson’ ‘810·complete’ ‘810·unwrap’ ‘810·as_ref’ ‘810·borrow’ ‘810·imp’ ‘812·clear’ ‘812·borrow_mut’ ‘814·flush’ ‘818·close’ ‘818·unwrap’ ‘818·take’ ‘819·is_maximized’ ‘820·is_fullscreen’ ‘822·width’ ‘823·height’ ‘825·destroy’ ‘826·gtk::style_context_remove_provider_for_display’ ‘826·unwrap’ ‘826·gdk::Display::default’ ‘828·take’ ‘830·borrow’ ‘831·clone’ ‘833·clone’ ‘834·clone’ ‘836·Ok’
- Макросы · ‘443·matches’ ‘660·eprintln’ ‘740·println’ ‘754·println’ ‘773·assert_eq’ ‘780·println’ ‘792·println’
- Замыкания · ‘464’ ‘483’ ‘517’ ‘585’ ‘597’ ‘604’ ‘612’ ‘624’ ‘632’ ‘642’ ‘643’ ‘658’ ‘670’ ‘710’ ‘715’ ‘723’ ‘735’ ‘757’ ‘790’ ‘807’
- Циклы · ‘618’ ‘746’ ‘767’ ‘779’

### A090 benchmark_key · 838 – 855 · ветвления 4 

- Вызовы · ‘848·to_owned’ ‘849·to_owned’ ‘852·expect’ ‘852·gdk::Key::from_name’
- Макросы · ‘850·format’ ‘853·assert_eq’

### A091 cpu_ticks · 856 – 867 · ветвления 1 

- Вызовы · ‘857·sum’ ‘857·map’ ‘857·take’ ‘857·skip’ ‘857·split_whitespace’ ‘857·unwrap’ ‘857·rsplit_once’ ‘857·unwrap’ ‘857·std::fs::read_to_string’ ‘865·unwrap’ ‘865·v.parse::<u64>’
- Замыкания · ‘865’

### A092 main · 868 – 911 · ветвления 21 

- Вызовы · ‘869·Instant::now’ ‘870·collect’ ‘870·env::args’ ‘871·is_some_and’ ‘871·get’ ‘873·Some’ ‘873·config::isolate’ ‘877·Config::load’ ‘878·get’ ‘881·db::open’ ‘881·join’ ‘881·dir’ ‘882·as_str’ ‘883·db::export’ ‘883·std::io::stdout’ ‘884·db::backup’ ‘886·Path::new’ ‘886·ok_or’ ‘886·get’ ‘888·Err’ ‘888·into’ ‘890·Ok’ ‘892·map_err’ ‘892·gtk::init’ ‘893·String::new’ ‘895·db::open’ ‘895·join’ ‘895·dir’ ‘896·is_none’ ‘896·db::resume’ ‘896·profile’ ‘901·run’ ‘902·clone’ ‘906·save’ ‘910·Ok’
- Замыкания · ‘871’ ‘892’
- Макросы · ‘894·matches’
- Циклы · ‘901’

## crates/vektortype-desktop/src/palette.rs

- Строка 19 · const ROLES · см. объявление

### A093 parse · 173 – 175 · ветвления 1 

- Вызовы · ‘174·filter’ ‘174·ok’ ‘174·RGBA::parse’ ‘174·alpha’
- Замыкания · ‘174’

### A094 hex · 176 – 184 · ветвления 1 

- Замыкания · ‘177’
- Вызовы · ‘177·round’
- Макросы · ‘178·format’

### A095 resolved · 185 – 201 · ветвления 3 

- Вызовы · ‘186·collect’ ‘186·map’ ‘186·iter’ ‘194·unwrap_or_else’ ‘194·or_else’ ‘194·and_then’ ‘194·get’ ‘196·parse’ ‘197·parse’ ‘198·unwrap’ ‘198·parse’
- Замыкания · ‘188’ ‘196’ ‘197’ ‘198’

### A096 apply · 202 – 215 · ветвления 2 

- Вызовы · ‘203·to_owned’ ‘204·zip’ ‘204·iter’ ‘204·resolved’ ‘205·replace’ ‘205·hex’ ‘207·resolved’ ‘208·replace’ ‘208·imp’ ‘211·replace’ ‘211·imp’ ‘211·clone’ ‘212·set’ ‘212·imp’ ‘213·load_from_data’ ‘214·queue_draw’
- Макросы · ‘203·include_str’ ‘205·format’ ‘210·vec’
- Циклы · ‘204’

### A097 theme · 216 – 225 · ветвления 1 

- Вызовы · ‘217·gtk::CssProvider::new’ ‘218·apply’ ‘219·gtk::style_context_add_provider_for_display’ ‘220·unwrap’ ‘220·gdk::Display::default’

### A098 editor · 226 – 368 · ветвления 13 

- Вызовы · ‘233·modal’ ‘233·t’ ‘234·Rc::new’ ‘234·RefCell::new’ ‘234·clone’ ‘235·build’ ‘235·row_spacing’ ‘235·column_spacing’ ‘235·gtk::Grid::builder’ ‘239·button’ ‘239·t’ ‘241·gtk::DropDown::from_strings’ ‘241·t’ ‘241·t’ ‘242·set_selected’ ‘243·Panel::new’ ‘244·set_hexpand’ ‘245·append’ ‘246·append’ ‘247·append’ ‘248·button’ ‘248·t’ ‘249·add_css_class’ ‘250·Vec::new’ ‘251·Rc::new’ ‘251·Cell::new’ ‘252·Rc::new’ ‘252·Cell::new’ ‘253·enumerate’ ‘253·zip’ ‘253·iter’ ‘253·resolved’ ‘254·Panel::new’ ‘255·label’ ‘255·t’ ‘256·set_xalign’ ‘257·set_hexpand’ ‘258·gtk::ColorButton::with_rgba’ ‘259·set_use_alpha’ ‘260·set_title’ ‘260·t’ ‘261·gtk::Entry::new’ ‘262·set_width_chars’ ‘263·set_max_length’ ‘264·set_text’ ‘264·hex’ ‘265·add_css_class’ ‘266·set_tooltip_text’ ‘266·Some’ ‘266·t’ ‘267·downgrade’ ‘268·connect_color_set’ ‘269·upgrade’ ‘270·set_text’ ‘270·hex’ ‘270·rgba’ ‘274·clone’ ‘275·clone’ ‘276·clone’ ‘277·clone’ ‘278·clone’ ‘279·clone’ ‘281·append’ ‘282·append’ ‘283·append’ ‘284·attach’ ‘285·connect_changed’ ‘286·text’ ‘287·filter’ ‘287·parse’ ‘287·len’ ‘287·starts_with’ ‘288·has_css_class’ ‘288·is_none’ ‘289·set’ ‘289·get’ ‘289·is_none’ ‘290·is_none’ ‘291·add_css_class’ ‘293·remove_css_class’ ‘295·set_sensitive’ ‘295·get’ ‘298·set_rgba’ ‘299·get’ ‘300·borrow_mut’ ‘301·insert’ ‘301·into’ ‘301·hex’ ‘302·apply’ ‘306·push’ ‘308·build’ ‘308·max_content_height’ ‘308·propagate_natural_height’ ‘308·min_content_height’ ‘308·hscrollbar_policy’ ‘308·child’ ‘308·gtk::ScrolledWindow::builder’ ‘315·append’ ‘316·Panel::new’ ‘317·set_halign’ ‘318·button’ ‘318·t’ ‘319·append’ ‘320·append’ ‘321·append’ ‘322·clone’ ‘323·clone’ ‘324·clone’ ‘325·Rc::new’ ‘326·borrow_mut’ ‘327·clear’ ‘328·clear’ ‘329·clear’ ‘331·set’ ‘332·zip’ ‘332·iter’ ‘332·resolved’ ‘333·set_text’ ‘333·hex’ ‘335·set’ ‘336·apply’ ‘338·clone’ ‘339·connect_selected_notify’ ‘339·r’ ‘339·selected’ ‘340·connect_clicked’ ‘340·restore’ ‘340·selected’ ‘341·clone’ ‘341·clone’ ‘341·clone’ ‘342·connect_close_request’ ‘343·apply’ ‘346·downgrade’ ‘347·connect_clicked’ ‘348·upgrade’ ‘349·close’ ‘352·downgrade’ ‘353·label’ ‘354·set_wrap’ ‘355·append’ ‘356·connect_clicked’ ‘357·clone’ ‘357·borrow’ ‘358·save’ ‘359·set_text’ ‘359·to_string’ ‘362·save’ ‘363·upgrade’ ‘364·destroy’ ‘367·present’
- Циклы · ‘253’ ‘332’
- Замыкания · ‘268’ ‘285’ ‘287’ ‘325’ ‘339’ ‘340’ ‘342’ ‘347’ ‘356’

### A099 palettes_and_legacy_settings · 371 – 391 · ветвления 3 

- Вызовы · ‘372·unwrap’ ‘372·toml::from_str’ ‘375·resolved’ ‘386·insert’ ‘386·into’ ‘386·into’ ‘387·insert’ ‘387·into’ ‘387·into’ ‘388·unwrap’ ‘388·toml::from_str’ ‘388·unwrap’ ‘388·toml::to_string’
- Циклы · ‘373’ ‘379’
- Макросы · ‘376·assert_eq’ ‘377·assert_eq’ ‘378·assert_eq’ ‘380·assert’ ‘389·assert_eq’ ‘390·assert_eq’

## crates/vektortype-desktop/src/toolbar.rs

- Строка 7 · type Change · см. объявление

### A100 tool · 8 – 16 · ветвления 2 

- Вызовы · ‘9·button’ ‘10·add_css_class’ ‘12·add_css_class’ ‘14·set_valign’

### A101 action · 17 – 25 · ветвления 1 

- Вызовы · ‘18·clone’ ‘19·clone’ ‘20·connect_clicked’ ‘21·clone’ ‘22·update’ ‘23·change’
- Замыкания · ‘20’

### A102 icon · 26 – 50 · ветвления 4 

- Вызовы · ‘27·gtk::Button::from_icon_name’ ‘28·add_css_class’ ‘29·add_css_class’ ‘30·set_tooltip_text’ ‘30·Some’ ‘31·update_property’ ‘31·gtk::accessible::Property::Label’ ‘32·set_valign’ ‘34·gtk::DrawingArea::new’ ‘35·set_size_request’ ‘36·set_draw_func’ ‘37·color’ ‘37·style_context’ ‘38·set_source_rgb’ ‘38·red’ ‘38·green’ ‘38·blue’ ‘40·rectangle’ ‘42·fill’ ‘44·set_child’ ‘44·Some’ ‘46·b.child().and_downcast::<gtk::Image>’ ‘46·child’ ‘47·set_pixel_size’
- Замыкания · ‘36’
- Циклы · ‘39’

### A103 divider · 51 – 58 · ветвления 1 

- Вызовы · ‘52·gtk::Separator::new’ ‘53·set_margin_start’ ‘54·set_margin_end’ ‘55·set_margin_top’ ‘56·set_margin_bottom’ ‘57·append’

### A104 spacer · 59 – 63 · ветвления 1 

- Вызовы · ‘60·Panel::new’ ‘61·set_hexpand’ ‘62·append’

### A105 header · 64 – 111 · ветвления 3 

- Вызовы · ‘71·Panel::new’ ‘72·set_margin_top’ ‘73·set_margin_start’ ‘74·set_margin_end’ ‘75·gtk::Overlay::new’ ‘76·set_size_request’ ‘82·gtk::DrawingArea::new’ ‘83·add_css_class’ ‘84·set_draw_func’ ‘85·color’ ‘85·style_context’ ‘86·set_source_rgb’ ‘86·red’ ‘86·green’ ‘86·blue’ ‘87·set_line_width’ ‘88·set_line_join’ ‘91·line_to’ ‘91·sin’ ‘91·cos’ ‘93·close_path’ ‘94·stroke’ ‘96·add_overlay’ ‘98·append’ ‘99·append’ ‘99·label’ ‘100·spacer’ ‘101·tool’ ‘101·t’ ‘102·action’ ‘103·append’ ‘104·append’ ‘105·append’ ‘106·append’ ‘107·icon’ ‘107·t’ ‘108·set_widget_name’ ‘109·append’
- Циклы · ‘77’ ‘89’
- Замыкания · ‘84’ ‘102’

### A106 deck · 112 – 262 · ветвления 19 

- Вызовы · ‘119·Panel::new’ ‘120·add_css_class’ ‘121·set_margin_start’ ‘122·set_margin_end’ ‘123·Panel::new’ ‘124·Panel::new’ ‘125·Panel::new’ ‘126·add_css_class’ ‘127·t’ ‘127·t’ ‘128·tool’ ‘128·timed’ ‘129·action’ ‘133·append’ ‘135·append’ ‘136·divider’ ‘137·tool’ ‘138·set_tooltip_text’ ‘138·Some’ ‘138·t’ ‘139·action’ ‘145·append’ ‘147·t’ ‘148·t’ ‘149·t’ ‘151·tool’ ‘152·action’ ‘153·append’ ‘155·set_label’ ‘155·contains’ ‘156·t’ ‘158·add_css_class’ ‘159·modes’ ‘161·add_css_class’ ‘162·append’ ‘163·spacer’ ‘164·divider’ ‘165·tool’ ‘166·set_tooltip_text’ ‘166·Some’ ‘166·t’ ‘167·action’ ‘171·append’ ‘172·icon’ ‘172·t’ ‘174·add_css_class’ ‘176·action’ ‘177·append’ ‘178·append’ ‘179·timed’ ‘187·tool’ ‘187·to_string’ ‘188·action’ ‘197·append’ ‘199·tool’ ‘200·t’ ‘201·contains’ ‘203·contains’ ‘204·set_label’ ‘206·clone’ ‘207·clone’ ‘208·downgrade’ ‘209·connect_clicked’ ‘210·modal’ ‘211·unwrap’ ‘211·upgrade’ ‘213·t’ ‘215·t’ ‘218·set_default_width’ ‘219·gtk::SpinButton::with_range’ ‘220·set_value’ ‘221·append’ ‘222·button’ ‘222·t’ ‘223·add_css_class’ ‘224·append’ ‘225·clone’ ‘226·clone’ ‘227·connect_clicked’ ‘228·clone’ ‘230·value_as_int’ ‘237·cb’ ‘239·present’ ‘241·append’ ‘242·divider’ ‘250·tool’ ‘251·set_tooltip_text’ ‘251·Some’ ‘251·t’ ‘252·action’ ‘256·append’ ‘258·append’ ‘259·append’ ‘259·gtk::Separator::new’ ‘260·append’
- Циклы · ‘127’ ‘146’ ‘186’ ‘243’
- Замыкания · ‘129’ ‘139’ ‘152’ ‘167’ ‘176’ ‘188’ ‘209’ ‘227’ ‘252’
- Макросы · ‘204·format’

## crates/vektortype-desktop/src/ui.rs

- Строка 12 · struct Keyboard · view, keys

### A107 label · 4 – 8 · ветвления 1 

- Вызовы · ‘5·gtk::Label::new’ ‘5·Some’ ‘6·add_css_class’

### A108 button · 9 – 11 · ветвления 1 

- Вызовы · ‘10·gtk::Button::with_label’

### A109 new · 17 – 71 · ветвления 8 

- Вызовы · ‘18·Panel::new’ ‘19·set_halign’ ‘20·Vec::new’ ‘27·Panel::new’ ‘28·set_halign’ ‘29·enumerate’ ‘29·chars’ ‘30·label’ ‘30·to_string’ ‘30·to_uppercase’ ‘32·unwrap_or_default’ ‘32·copied’ ‘32·get’ ‘34·code’ ‘37·add_css_class’ ‘39·risk’ ‘44·set_tooltip_text’ ‘44·Some’ ‘52·add_css_class’ ‘55·saturating_sub’ ‘55·usize::from’ ‘55·starts_with’ ‘58·append’ ‘59·push’ ‘61·append’ ‘63·is_none’ ‘64·label’ ‘65·set_size_request’ ‘66·set_halign’ ‘67·append’ ‘68·push’
- Циклы · ‘26’ ‘29’
- Макросы · ‘44·format’

### A110 light · 72 – 81 · ветвления 4 

- Циклы · ‘73’
- Вызовы · ‘74·map’ ‘74·Some’ ‘74·code’ ‘75·remove_css_class’ ‘77·map’ ‘77·Some’ ‘77·code’ ‘78·add_css_class’

### A111 weak · 83 – 88 · ветвления 1 

- Вызовы · ‘84·join’ ‘84·.collect::<Vec<_>>’ ‘84·filter_map’ ‘85·map’ ‘85·weakest’
- Замыкания · ‘85’

### A112 modal · 89 – 120 · ветвления 3 

- Вызовы · ‘90·build’ ‘90·default_width’ ‘90·destroy_with_parent’ ‘90·modal’ ‘90·transient_for’ ‘90·title’ ‘90·gtk::Window::builder’ ‘97·Panel::new’ ‘104·f’ ‘106·gtk::EventControllerKey::new’ ‘107·downgrade’ ‘108·connect_key_pressed’ ‘110·upgrade’ ‘112·close’ ‘117·add_controller’ ‘118·set_child’ ‘118·Some’
- Циклы · ‘98’
- Замыкания · ‘108’

### A113 stats · 121 – 184 · ветвления 3 

- Вызовы · ‘122·modal’ ‘122·t’ ‘123·append’ ‘123·label’ ‘133·Panel::new’ ‘134·set_homogeneous’ ‘135·zip’ ‘135·iter’ ‘136·t’ ‘137·t’ ‘138·t’ ‘140·append’ ‘140·label’ ‘150·append’ ‘152·fold’ ‘152·copied’ ‘152·iter’ ‘153·.collect::<String>’ ‘153·map’ ‘153·iter’ ‘158·first’ ‘159·spark’ ‘159·collect’ ‘159·map’ ‘159·rev’ ‘159·iter’ ‘160·append’ ‘160·label’ ‘171·append’ ‘171·label’ ‘173·append’ ‘173·label’ ‘174·t’ ‘178·append’ ‘178·Keyboard::new’ ‘178·Some’ ‘179·append’ ‘179·label’ ‘183·present’
- Макросы · ‘124·format’ ‘141·format’ ‘161·format’ ‘171·format’ ‘180·format’
- Циклы · ‘135’
- Замыкания · ‘151’ ‘155’ ‘159’ ‘159’

### A114 modes · 185 – 219 · ветвления 2 


### A115 settings · 220 – 309 · ветвления 7 

- Вызовы · ‘227·modal’ ‘227·t’ ‘228·button’ ‘228·t’ ‘229·downgrade’ ‘230·connect_clicked’ ‘231·upgrade’ ‘232·close’ ‘234·upgrade’ ‘235·emit_clicked’ ‘238·append’ ‘239·gtk::DropDown::from_strings’ ‘239·modes’ ‘240·set_selected’ ‘241·gtk::DropDown::from_strings’ ‘242·set_selected’ ‘244·gtk::Entry::new’ ‘245·set_text’ ‘246·set_max_length’ ‘247·set_placeholder_text’ ‘247·Some’ ‘248·t’ ‘250·gtk::Entry::new’ ‘251·set_text’ ‘253·t’ ‘253·mode.upcast_ref::<gtk::Widget>’ ‘254·t’ ‘254·upcast_ref’ ‘255·t’ ‘255·upcast_ref’ ‘256·t’ ‘256·upcast_ref’ ‘258·Panel::new’ ‘259·set_homogeneous’ ‘260·label’ ‘261·set_xalign’ ‘262·append’ ‘263·append’ ‘264·append’ ‘267·gtk::CheckButton::with_label’ ‘268·set_active’ ‘269·append’ ‘272·check’ ‘272·t’ ‘273·check’ ‘273·t’ ‘274·check’ ‘274·t’ ‘275·check’ ‘276·t’ ‘282·check’ ‘283·button’ ‘283·t’ ‘284·add_css_class’ ‘285·append’ ‘286·clone’ ‘287·connect_clicked’ ‘288·clone’ ‘289·selected’ ‘290·selected’ ‘294·set_selected’ ‘296·is_empty’ ‘296·trim’ ‘296·text’ ‘297·grab_focus’ ‘300·is_active’ ‘301·is_active’ ‘302·is_active’ ‘303·is_active’ ‘304·is_active’ ‘305·to_string’ ‘305·text’ ‘306·apply’ ‘306·to_string’ ‘306·text’ ‘308·present’
- Замыкания · ‘230’ ‘266’ ‘287’
- Циклы · ‘252’

## crates/vektortype-storage/examples/measure.rs

### A116 measure · 10 – 24 · ветвления 2 

- Вызовы · ‘11·Vec::with_capacity’ ‘13·Instant::now’ ‘14·f’ ‘15·push’ ‘15·as_secs_f64’ ‘15·elapsed’ ‘17·sort_unstable_by’
- Циклы · ‘12’
- Макросы · ‘18·println’

### A117 main · 25 – 114 · ветвления 11 

- Вызовы · ‘26·join’ ‘26·env::temp_dir’ ‘33·fs::create_dir’ ‘34·join’ ‘35·db::open’ ‘36·Path::new’ ‘37·measure’ ‘38·black_box’ ‘38·unwrap’ ‘38·Corpus::open’ ‘40·Selector::new’ ‘40·unwrap’ ‘40·Corpus::open’ ‘41·Model::default’ ‘42·size’ ‘43·unwrap’ ‘43·word’ ‘44·vektortype_core::grams’ ‘45·observe’ ‘48·measure’ ‘49·black_box’ ‘49·unwrap’ ‘49·pick’ ‘51·measure’ ‘52·black_box’ ‘52·block’ ‘54·collect’ ‘54·chars’ ‘55·measure’ ‘56·learn’ ‘58·Session::new’ ‘58·repeat’ ‘58·Model::default’ ‘60·measure’ ‘62·input’ ‘66·Some’ ‘67·Default::default’ ‘71·input’ ‘76·Default::default’ ‘81·db::Batch::take’ ‘82·truncate’ ‘83·measure’ ‘84·unwrap’ ‘84·db::write’ ‘86·any’ ‘86·env::args’ ‘90·execute’ ‘102·drop’ ‘103·measure’ ‘104·unwrap’ ‘104·db::open’ ‘106·black_box’ ‘106·unwrap’ ‘106·db::cached’ ‘108·db::open’ ‘111·drop’ ‘112·fs::remove_dir_all’ ‘113·Ok’
- Макросы · ‘26·format’ ‘97·assert_eq’ ‘103·format’ ‘105·assert’
- Замыкания · ‘37’ ‘48’ ‘51’ ‘55’ ‘60’ ‘83’ ‘86’ ‘103’
- Циклы · ‘42’ ‘44’ ‘88’

## crates/vektortype-storage/src/lib.rs

- Строка 85 · struct Resume · id, started, state

- Строка 97 · struct Batch · profile, mode, started, m, events, skills, finish, done, next, progress

- Строка 201 · type Job · см. объявление

- Строка 202 · struct Worker · tx, handle

- Строка 231 · struct Stats · periods, practice, transfer, history, bins

### A118 open · 12 – 27 · ветвления 13 

- Вызовы · ‘13·Connection::open’ ‘14·busy_timeout’ ‘14·std::time::Duration::from_secs’ ‘15·execute_batch’ ‘16·pragma_update’ ‘17·pragma_query_value’ ‘17·r.get::<_, i32>’ ‘19·execute_batch’ ‘20·execute_batch’ ‘22·execute_batch’ ‘24·Err’ ‘26·Ok’
- Замыкания · ‘17’
- Макросы · ‘19·include_str’ ‘20·include_str’ ‘22·include_str’

### A119 load · 28 – 50 · ветвления 12 

- Вызовы · ‘29·Model::default’ ‘30·prepare’ ‘33·query_map’ ‘34·Ok’ ‘35·get’ ‘37·get’ ‘38·get’ ‘39·get’ ‘40·get’ ‘41·get’ ‘42·get’ ‘47·insert’ ‘49·Ok’
- Циклы · ‘33’
- Замыкания · ‘33’

### A120 reserve · 51 – 67 · ветвления 5 

- Вызовы · ‘52·transaction’ ‘53·unwrap_or’ ‘53·optional’ ‘53·query_row’ ‘57·r.get::<_, usize>’ ‘61·execute’ ‘65·commit’ ‘66·Ok’
- Макросы · ‘56·params’ ‘63·params’
- Замыкания · ‘57’

### A121 hash · 68 – 71 · ветвления 1 

- Вызовы · ‘69·fold’ ‘69·bytes’ ‘70·wrapping_add’ ‘70·wrapping_mul’
- Замыкания · ‘70’

### A122 cached · 72 – 84 · ветвления 5 

- Вызовы · ‘73·optional’ ‘73·query_row’ ‘77·r.get::<_, String>’ ‘80·Ok’ ‘80·and_then’ ‘81·split_once’ ‘82·then’ ‘82·len’ ‘82·is_empty’ ‘82·ok’ ‘82·parse’ ‘82·Some’ ‘82·hash’ ‘82·to_owned’
- Замыкания · ‘77’ ‘80’ ‘82’

### A123 resume · 90 – 96 · ветвления 6 

- Вызовы · ‘91·optional’ ‘91·query_row’ ‘91·Ok’ ‘91·get’ ‘91·get’ ‘91·r.get::<_,Vec<u8>>’ ‘92·Ok’ ‘92·and_then’ ‘93·ok’ ‘93·serde_json::from_slice’ ‘94·then_some’ ‘94·valid’
- Макросы · ‘91·params’
- Замыкания · ‘91’ ‘92’

### A124 take · 110 – 124 · ветвления 2 

- Вызовы · ‘111·std::mem::replace’ ‘111·Vec::with_capacity’ ‘118·changes’ ‘120·complete’ ‘122·then’ ‘122·checkpoint’
- Замыкания · ‘122’

### A125 write · 126 – 197 · ветвления 25 

- Вызовы · ‘127·transaction’ ‘132·execute’ ‘133·execute’ ‘137·last_insert_rowid’ ‘140·collect’ ‘140·flat_map’ ‘140·iter’ ‘140·to_le_bytes’ ‘141·execute’ ‘145·prepare_cached’ ‘148·execute’ ‘166·prepare_cached’ ‘168·execute’ ‘172·map_err’ ‘172·serde_json::to_vec’ ‘173·rusqlite::Error::ToSqlConversionFailure’ ‘173·Box::new’ ‘174·execute’ ‘179·execute’ ‘184·execute’ ‘189·execute’ ‘194·commit’ ‘195·Some’ ‘196·Ok’
- Макросы · ‘135·params’ ‘142·params’ ‘148·params’ ‘168·params’ ‘176·params’ ‘186·params’ ‘191·params’
- Замыкания · ‘140’ ‘173’
- Циклы · ‘146’ ‘167’

### A126 prune · 198 – 200 · ветвления 1 

- Вызовы · ‘199·execute’

### A127 start · 207 – 209 · ветвления 1 

- Вызовы · ‘208·Self::continuing’

### A128 continuing · 210 – 221 · ветвления 4 

- Вызовы · ‘211·mpsc::sync_channel::<Job>’ ‘212·thread::spawn’ ‘215·write’ ‘217·prune’ ‘218·Ok’
- Замыкания · ‘212’
- Циклы · ‘214’

### A129 send · 222 – 224 · ветвления 1 

- Вызовы · ‘223·try_send’

### A130 close · 225 – 228 · ветвления 1 

- Вызовы · ‘226·drop’ ‘227·expect’ ‘227·join’

### A131 stats · 238 – 261 · ветвления 17 

- Вызовы · ‘239·Stats::default’ ‘240·enumerate’ ‘240·iter’ ‘241·query_row’ ‘241·Ok’ ‘241·get’ ‘241·get’ ‘241·get’ ‘243·query_row’ ‘243·Ok’ ‘243·get’ ‘243·get’ ‘244·prepare’ ‘245·query’ ‘246·next’ ‘248·enumerate’ ‘248·iter_mut’ ‘249·get’ ‘251·push’ ‘252·zip’ ‘252·iter_mut’ ‘255·iter’ ‘255·r.get::<_, Vec<u8>>(10)?.as_chunks::<4>’ ‘255·r.get::<_, Vec<u8>>’ ‘257·u32::from_le_bytes’ ‘260·Ok’
- Циклы · ‘240’ ‘246’ ‘248’ ‘252’
- Макросы · ‘241·params’
- Замыкания · ‘241’ ‘243’

### A132 backup · 262 – 265 · ветвления 2 

- Вызовы · ‘263·execute’ ‘263·as_ref’ ‘263·to_string_lossy’ ‘264·Ok’

### A133 export · 266 – 289 · ветвления 15 

- Вызовы · ‘270·prepare’ ‘271·column_count’ ‘273·query’ ‘274·next’ ‘280·get_ref’ ‘288·Ok’
- Макросы · ‘272·writeln’ ‘278·write’ ‘281·write’ ‘282·write’ ‘286·writeln’
- Циклы · ‘274’ ‘275’

### A134 drain · 291 – 293 · ветвления 1 

- Вызовы · ‘292·map_err’ ‘292·send’
- Замыкания · ‘292’

### A135 failed · 294 – 296 · ветвления 1 

- Вызовы · ‘295·is_finished’

### A136 backpressure · 299 – 333 · ветвления 2 

- Вызовы · ‘300·mpsc::sync_channel’ ‘303·thread::spawn’ ‘304·drop’ ‘304·unwrap’ ‘304·recv’ ‘305·Ok’ ‘308·Session::new’ ‘308·Model::default’ ‘310·Box::new’ ‘310·Batch::take’ ‘311·Session::new’ ‘311·Model::default’ ‘317·mpsc::sync_channel’ ‘320·thread::spawn’ ‘320·Ok’ ‘322·unwrap’ ‘322·send’ ‘322·b’ ‘323·push’ ‘323·Event::default’ ‘324·send’ ‘324·Box::new’ ‘324·Batch::take’ ‘327·unwrap’ ‘327·drain’ ‘331·unwrap’ ‘331·close’ ‘332·unwrap’ ‘332·close’
- Замыкания · ‘303’ ‘309’ ‘320’
- Макросы · ‘326·assert_eq’ ‘329·panic’

## crates/vektortype-storage/tests/storage.rs

### A137 restart_and_prune · 8 – 61 · ветвления 3 

- Вызовы · ‘9·join’ ‘9·std::env::temp_dir’ ‘17·unwrap’ ‘17·open’ ‘18·Worker::start’ ‘20·Session::new’ ‘20·Model::default’ ‘21·enumerate’ ‘21·chars’ ‘22·input’ ‘26·Some’ ‘27·Default::default’ ‘32·Batch::take’ ‘35·as_secs’ ‘35·unwrap’ ‘35·duration_since’ ‘35·std::time::SystemTime::now’ ‘41·Some’ ‘42·unwrap’ ‘42·drain’ ‘42·Box::new’ ‘44·unwrap’ ‘44·close’ ‘45·unwrap’ ‘45·open’ ‘47·unwrap’ ‘47·execute’ ‘52·unwrap’ ‘52·stats’ ‘57·unwrap’ ‘57·execute’ ‘59·drop’ ‘60·unwrap’ ‘60·std::fs::remove_file’
- Макросы · ‘9·format’ ‘41·format’ ‘46·assert_eq’ ‘49·assert’ ‘50·assert_eq’ ‘51·assert’ ‘53·assert_eq’ ‘54·assert_eq’ ‘55·assert_eq’ ‘56·assert_eq’ ‘58·assert_eq’
- Циклы · ‘19’ ‘21’

### A138 migrate_resume_and_finish_once · 64 – 140 · ветвления 4 

- Вызовы · ‘65·join’ ‘65·std::env::temp_dir’ ‘73·unwrap’ ‘73·rusqlite::Connection::open’ ‘74·unwrap’ ‘74·execute_batch’ ‘76·unwrap’ ‘76·execute’ ‘78·drop’ ‘79·unwrap’ ‘79·open’ ‘81·Session::new’ ‘81·Model::default’ ‘86·Some’ ‘87·Default::default’ ‘89·input’ ‘90·input’ ‘99·enumerate’ ‘99·chars’ ‘100·press’ ‘102·Batch::take’ ‘103·unwrap’ ‘103·as_mut’ ‘103·into’ ‘104·Worker::start’ ‘105·unwrap’ ‘105·drain’ ‘105·Box::new’ ‘106·unwrap’ ‘106·close’ ‘107·unwrap’ ‘107·open’ ‘110·unwrap’ ‘110·unwrap’ ‘110·resume’ ‘112·Session::restore’ ‘112·unwrap’ ‘112·load’ ‘117·press’ ‘119·enumerate’ ‘119·chars’ ‘120·press’ ‘125·Batch::take’ ‘126·unwrap’ ‘126·write’ ‘126·Some’ ‘138·drop’ ‘139·unwrap’ ‘139·std::fs::remove_file’
- Макросы · ‘65·format’ ‘74·include_str’ ‘80·assert_eq’ ‘108·assert’ ‘109·assert’ ‘111·assert_eq’ ‘113·assert_eq’ ‘114·assert_eq’ ‘115·assert_ne’ ‘116·assert_eq’ ‘118·assert_eq’ ‘122·assert’ ‘123·assert_eq’ ‘124·assert_eq’ ‘127·assert’ ‘132·assert_eq’ ‘134·assert_eq’
- Замыкания · ‘82’
- Циклы · ‘99’ ‘119’ ‘128’

### A139 corrupt_checkpoint_does_not_replace_skills · 143 – 163 · ветвления 1 

- Вызовы · ‘144·unwrap’ ‘144·open’ ‘144·std::path::Path::new’ ‘145·Session::new’ ‘145·Model::default’ ‘146·input’ ‘148·Some’ ‘149·Default::default’ ‘153·Batch::take’ ‘154·unwrap’ ‘154·write’ ‘155·unwrap’ ‘155·execute’
- Макросы · ‘156·assert’ ‘157·assert_eq’ ‘158·assert’

## tools/corpus-compiler/src/main.rs

### A140 main · 2 – 14 · ветвления 10 

- Вызовы · ‘3·collect’ ‘3·env::args_os’ ‘4·len’ ‘5·Err’ ‘5·into’ ‘7·vektortype_core::corpus::compile’ ‘7·fs::read_to_string’ ‘8·with_extension’ ‘8·PathBuf::from’ ‘9·fs::File::create_new’ ‘10·write_all’ ‘11·sync_all’ ‘12·fs::rename’ ‘13·Ok’
- Макросы · ‘8·format’
