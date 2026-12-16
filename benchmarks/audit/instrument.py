"""Instrument a disposable source copy for paced GTK measurements."""
from pathlib import Path
src=Path('crates/vektortype-desktop/src')
main=src/'main.rs'
area=src/'area.rs'
s=main.read_text()
s=s.replace('let mut c = Config::load()?;', '''let mut c = Config::load()?;
    if bench { c.words = env::var("WORDS").unwrap().parse()?; }''')
s+='''
thread_local! {
    static KEY_TIME: Cell<Option<Instant>> = const { Cell::new(None) };
    static DRAW: Cell<Option<(f64,f64)>> = const { Cell::new(None) };
}
'''
main.write_text(s)
area.write_text(area.read_text().replace('let obj = self.obj();','let draw_start = Instant::now(); let obj = self.obj();',1).replace('snap.restore();','''snap.restore();
    if let Some(t) = crate::KEY_TIME.get() {
        crate::DRAW.set(Some((draw_start.elapsed().as_secs_f64()*1e6,t.elapsed().as_secs_f64()*1e6)));
    }''',1))
f=src/'benchmark.rs'
if not f.exists(): f=main
s=f.read_text()
i=s.index('let finish = move ||')
j=s.index('if env::var_os("VT_IDLE")',i)
s=s[:i]+'''let finish = move || {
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
''' + s[j:]
f.write_text(s)
