use criterion::{Criterion, criterion_group, criterion_main};
use vektortype_core::{adaptive::Selector, corpus::Corpus, learner::Model};
fn bench(c: &mut Criterion) {
    let mut sel = Selector::new(Corpus::builtin(true), 123);
    let m = Model::default();
    c.bench_function("adaptive_14", |b| b.iter(|| sel.block(&m, 1, 14)));
}
criterion_group!(benches, bench);
criterion_main!(benches);
