use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use bit_strings::*;

fn bench(c: &mut Criterion) {
    let mut group = c.benchmark_group("bit_strings");

    // n has to go through black_box: if the compiler can see n, it is allowed
    // to work out the whole answer at compile time and we'd be timing nothing
    for n in [10u64, 1_000, 100_000, 1_000_000] {
        group.bench_with_input(BenchmarkId::new("linear_mod", n), &n, |b, &n| {
            b.iter(|| linear_mod(black_box(n)))
        });
        group.bench_with_input(BenchmarkId::new("linear_sub", n), &n, |b, &n| {
            b.iter(|| linear_sub(black_box(n)))
        });
        group.bench_with_input(BenchmarkId::new("fast_pow", n), &n, |b, &n| {
            b.iter(|| fast_pow(black_box(n)))
        });
    }
    group.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
