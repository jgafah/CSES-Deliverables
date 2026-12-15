use counting_numbers::*;
use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};

fn bench(c: &mut Criterion) {
    let mut group = c.benchmark_group("counting_numbers");

    // (name, a, b). Brute force only runs where the range is small enough,
    // the last two ranges have ~10^17 numbers in them.
    let cases = [
        ("example 123..321", 123u64, 321u64),
        ("0..10^4", 0, 10_000),
        ("0..10^6", 0, 1_000_000),
        ("0..10^18", 0, 1_000_000_000_000_000_000),
        ("big random", 123_456_789_012_345_678, 987_654_321_098_765_432),
    ];

    for (name, a, b) in cases {
        if b - a <= 1_000_000 {
            group.bench_with_input(BenchmarkId::new("brute_force", name), &(a, b), |bn, &(a, b)| {
                bn.iter(|| brute_force(black_box(a), black_box(b)))
            });
        }
        group.bench_with_input(BenchmarkId::new("digit_dp", name), &(a, b), |bn, &(a, b)| {
            bn.iter(|| digit_dp(black_box(a), black_box(b)))
        });
        group.bench_with_input(BenchmarkId::new("direct", name), &(a, b), |bn, &(a, b)| {
            bn.iter(|| direct(black_box(a), black_box(b)))
        });
    }
    group.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
