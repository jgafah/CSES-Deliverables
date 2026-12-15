use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use weird_algorithm::*;

fn bench(c: &mut Criterion) {
    let mut group = c.benchmark_group("weird_algorithm");

    // (name, n): short sequence, a classic one, the longest under 10^6,
    // one that goes above u32::MAX, and the CSES max
    let cases = [
        ("n=3 (8 values)", 3u64),
        ("n=27 (112 values)", 27),
        ("n=159487 (u64 peak)", 159_487),
        ("n=837799 (525 values)", 837_799),
        ("n=1000000 (153 values)", 1_000_000),
    ];

    for (name, n) in cases {
        group.bench_with_input(BenchmarkId::new("collect_join", name), &n, |b, &n| {
            b.iter(|| collect_join(black_box(n)))
        });
        group.bench_with_input(BenchmarkId::new("write_fmt", name), &n, |b, &n| {
            b.iter(|| write_fmt(black_box(n)))
        });
        group.bench_with_input(BenchmarkId::new("manual_digits", name), &n, |b, &n| {
            b.iter(|| manual_digits(black_box(n)))
        });
    }
    group.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
