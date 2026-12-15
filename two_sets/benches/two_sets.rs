use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use two_sets::*;

fn bench(c: &mut Criterion) {
    let mut group = c.benchmark_group("two_sets");

    // n % 4 == 0 and n % 4 == 3 cases, from tiny to the CSES max (10^6),
    // plus one impossible case (should be instant for all of them)
    for n in [7u32, 1_000, 100_000, 999_999, 1_000_000, 999_998] {
        group.bench_with_input(BenchmarkId::new("greedy_mark", n), &n, |b, &n| {
            b.iter(|| greedy_mark(black_box(n)))
        });
        group.bench_with_input(BenchmarkId::new("greedy_direct", n), &n, |b, &n| {
            b.iter(|| greedy_direct(black_box(n)))
        });
        group.bench_with_input(BenchmarkId::new("pattern", n), &n, |b, &n| {
            b.iter(|| pattern(black_box(n)))
        });
    }
    group.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
