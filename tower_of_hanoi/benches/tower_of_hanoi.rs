use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use tower_of_hanoi::*;

fn bench(c: &mut Criterion) {
    let mut group = c.benchmark_group("tower_of_hanoi");

    // 16 is the CSES max (65535 moves). 20 is past it (about a million moves,
    // 2 MB of output) to see what happens when the output no longer fits in L2
    for n in [4u32, 10, 16, 20] {
        group.bench_with_input(BenchmarkId::new("recursive", n), &n, |b, &n| {
            b.iter(|| recursive(black_box(n)))
        });
        group.bench_with_input(BenchmarkId::new("bit_trick", n), &n, |b, &n| {
            b.iter(|| bit_trick(black_box(n)))
        });
        group.bench_with_input(BenchmarkId::new("simulate", n), &n, |b, &n| {
            b.iter(|| simulate(black_box(n)))
        });
    }
    group.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
