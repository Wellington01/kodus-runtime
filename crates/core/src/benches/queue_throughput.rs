use criterion::*;
use kodus_core::queue::*;

fn bench_tx(c: &mut Criterion) {
    let (tx, mut rx) = new_queue(65_536);
    c.bench_function("enqueue 100k events", |b| {
        b.iter(|| {
            for _ in 0..100_000 { tx.blocking_send(Event::new()).unwrap(); }
            while rx.try_recv().is_ok() {}
        })
    });
}

criterion_group!(benches, bench_tx);
criterion_main!(benches);