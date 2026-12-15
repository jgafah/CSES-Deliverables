use criterion::{criterion_group, criterion_main, Criterion};
use bit_strings::*;

fn bench(c: &mut Criterion) {
    let mut group = c.benchmark_group("bit_strings");

    group.bench_function("linear_mod/10", |b| b.iter(|| linear_mod(10)));
    group.bench_function("linear_sub/10", |b| b.iter(|| linear_sub(10)));
    group.bench_function("fast_pow/10", |b| b.iter(|| fast_pow(10)));

    group.bench_function("linear_mod/1000", |b| b.iter(|| linear_mod(1_000)));
    group.bench_function("linear_sub/1000", |b| b.iter(|| linear_sub(1_000)));
    group.bench_function("fast_pow/1000", |b| b.iter(|| fast_pow(1_000)));

    group.bench_function("linear_mod/100000", |b| b.iter(|| linear_mod(100_000)));
    group.bench_function("linear_sub/100000", |b| b.iter(|| linear_sub(100_000)));
    group.bench_function("fast_pow/100000", |b| b.iter(|| fast_pow(100_000)));

    group.bench_function("linear_mod/1000000", |b| b.iter(|| linear_mod(1_000_000)));
    group.bench_function("linear_sub/1000000", |b| b.iter(|| linear_sub(1_000_000)));
    group.bench_function("fast_pow/1000000", |b| b.iter(|| fast_pow(1_000_000)));

    group.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
