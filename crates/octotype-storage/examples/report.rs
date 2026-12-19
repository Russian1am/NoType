//! F3 report on a synthetic, in-memory database with long transition history.
use octotype_storage as db;
use std::{hint::black_box, path::Path, time::Instant};
fn main() -> rusqlite::Result<()> {
    let cx = db::open(Path::new(":memory:"), false)?;
    cx.execute_batch(
        "INSERT INTO profiles VALUES(0);
        INSERT INTO transitions VALUES(0,97,100,1,16000000);
        WITH RECURSIVE seq(i) AS (VALUES(0) UNION ALL SELECT i+1 FROM seq WHERE i<8191)
        INSERT INTO transitions SELECT 0,65536+i,50,i%40,5000000+(i*139999)%15000000 FROM seq;",
    )?;
    let mut samples = Vec::new();
    for _ in 0..200 {
        let start = Instant::now();
        let data = black_box(db::report(&cx, 0)?);
        samples.push(start.elapsed().as_nanos());
        assert_eq!(data.worst[1].len(), 6);
    }
    samples.sort_unstable();
    println!(
        "workload_ns,p50,p95,p99\nreport_8192,{},{},{}",
        samples[100], samples[190], samples[198]
    );
    Ok(())
}
