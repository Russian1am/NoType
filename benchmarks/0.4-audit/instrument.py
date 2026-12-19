"""Instrument a disposable source copy for paced GTK measurements."""

from pathlib import Path

src = Path("crates/octotype-desktop/src")
main = src / "main.rs"
area = src / "area.rs"
s = main.read_text().replace("let c = Config::load()?;", "let mut c = Config::load()?;")
s = s.replace(
    "let mut c = Config::load()?;",
    """let mut c = Config::load()?;
    if bench { c.words = env::var("WORDS").unwrap().parse()?; }""",
)
s += """
thread_local! {
    static KEY_TIME: Cell<Option<Instant>> = const { Cell::new(None) };
    static DRAW: Cell<Option<(f64,f64)>> = const { Cell::new(None) };
}
"""
main.write_text(s)
area.write_text(
    area.read_text()
    .replace(
        "let obj = self.obj();",
        "let draw_start = Instant::now(); let obj = self.obj();",
        1,
    )
    .replace(
        "if self.first.get().is_none() {",
        """
    if let Some(t) = crate::KEY_TIME.get() {
        crate::DRAW.set(Some((draw_start.elapsed().as_secs_f64()*1e6,t.elapsed().as_secs_f64()*1e6)));
    } if self.first.get().is_none() {""",
        1,
    )
)
f = src / "benchmark.rs"
if not f.exists():
    f = main
s = f.read_text()
i = s.index("let finish = move ||")
j = s.index('if env::var_os("OCTOTYPE_IDLE")', i)
s = s[:i] + """let finish = move || {
    let text=p.area.imp().session.borrow().as_ref().unwrap().target.clone();
    let limit=text.len().min(180);
    let clock=p.area.frame_clock().unwrap();
    clock.connect_after_paint(|_| {
        if let Some((cost,snap))=crate::DRAW.take() {
            let frame=crate::KEY_TIME.take().unwrap().elapsed().as_secs_f64()*1e6;
            println!("draw_us {cost}\\nsnapshot_us {snap}\\nframe_us {frame}");
        }
    });
    let mut i=0;
    let active=Instant::now();
    let cpu=cpu_ticks();
    glib::timeout_add_local(Duration::from_millis(25),move ||{
        if crate::KEY_TIME.get().is_some(){ return glib::ControlFlow::Continue; }
        if i==limit {
            let hz=env::var("HZ_TICKS").unwrap().parse::<f64>().unwrap();
            println!("cpu {}",
                 100.*(cpu_ticks()-cpu) as f64/hz/active.elapsed().as_secs_f64());
            for l in std::fs::read_to_string("/proc/self/status").unwrap().lines(){
                if l.starts_with("VmHWM:") {println!("peak_kib {}",l.split_whitespace().nth(1).unwrap());}
            }
            assert_eq!(p.area.imp().session.borrow().as_ref().unwrap().m.pos,limit);
            for (j,v) in p.samples.borrow().iter().enumerate(){
                println!("{} {v}",if j%2==0 {"press_us"} else {"release_us"});
            }
            main.quit();
            return glib::ControlFlow::Break;
        }
        if i%20==10 {
            for l in std::fs::read_to_string("/proc/self/smaps_rollup").unwrap().lines(){
                if l.starts_with("Pss:")||l.starts_with("Rss:"){
                    let mut a=l.split_whitespace();
                    println!("active_{} {}",a.next().unwrap().trim_end_matches(':'),a.next().unwrap());
                }
            }
        }
        let ch=if i%3==1 && text[i]!='я' {'я'} else {text[i]};
        let k=benchmark_key(ch);
        crate::KEY_TIME.set(Some(Instant::now()));
        p.key(k,38,gdk::ModifierType::empty(),false);
        p.key(k,38,gdk::ModifierType::empty(),true);
        i+=1;
        glib::ControlFlow::Continue
    });
};
""" + s[j:]
f.write_text(s)
f.write_text(
    f.read_text().replace(
        "let finish = move || {",
        """if env::var_os("GEOMETRY").is_some() {
    crate::area::probe(&p.area);
    p.samples.borrow_mut().push(0.);
    main.quit();
    return;
}
let finish = move || {""",
    )
)
with area.open("a") as out:
    out.write("""
pub(crate) fn probe(area: &TypingArea) {
    area.settings().set_gtk_enable_animations(false);
    for mode in crate::config::SCROLLS {
        let mut opts=area.imp().options.get();
        opts.scroll=mode;
        area.configure(opts,false);
        for n in [256,1024,4096] {
            let text="ab cde aabb xxx yy. ".repeat(n/20+1);
            let mut s=Session::new(&text[..n],true,Default::default());
            s.m.pos=n-2;
            s.typed=s.target[..s.m.pos].to_vec();
            area.set(s);
            for i in 0..10 {
                let state=area.imp().session.borrow();
                let start=Instant::now();
                let g=Geometry::new(area,state.as_ref().unwrap(),500,"Monospace 24");
                if i>0 {println!("layout_{mode:?}_{n} {}",start.elapsed().as_nanos());}
                std::hint::black_box(g);
            }
            for i in 0..105 {
                let snap=gtk::Snapshot::new();
                let start=Instant::now();
                area.imp().snapshot(&snap);
                if i>=5 {println!("warm_{mode:?}_{n} {}",start.elapsed().as_nanos());}
                assert!(snap.to_node().is_some());
            }
        }
    }
}
""")
