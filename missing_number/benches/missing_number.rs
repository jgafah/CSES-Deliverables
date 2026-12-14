use criterion::{black_box, criterion_group, criterion_main, BatchSize, BenchmarkId, Criterion};
use missing_number::*;

fn bench(c: &mut Criterion) {
    let mut group = c.benchmark_group("missing_number");

    // (name, n, input). Sizes go past the CSES limit (2*10^5) on purpose
    // so we can see what happens when the data no longer fits in cache.
    let mut cases = Vec::new();
    for n in [1_000u32, 10_000, 200_000, 2_000_000] {
        cases.push((format!("shuffled/{n}"), n, generate(n, n / 3, 1)));
    }
    // already sorted input: best case for sorting, sequential writes for seen_array
    let n = 200_000u32;
    let mut sorted = generate(n, n / 3, 1);
    sorted.sort_unstable();
    cases.push((format!("sorted/{n}"), n, sorted));

    for (name, n, input) in &cases {
        // sort_scan sorts in place, so every iteration needs a fresh unsorted copy.
        // iter_batched makes the copy outside of the timed part.
        group.bench_with_input(BenchmarkId::new("sort_scan", name), input, |b, input| {
            b.iter_batched(
                || input.clone(),
                |mut v| sort_scan(&mut v, black_box(*n)),
                BatchSize::LargeInput,
            )
        });
        group.bench_with_input(BenchmarkId::new("seen_array", name), input, |b, input| {
            b.iter(|| seen_array(black_box(input), black_box(*n)))
        });
        group.bench_with_input(BenchmarkId::new("sum_formula", name), input, |b, input| {
            b.iter(|| sum_formula(black_box(input), black_box(*n)))
        });
        group.bench_with_input(BenchmarkId::new("xor_trick", name), input, |b, input| {
            b.iter(|| xor_trick(black_box(input), black_box(*n)))
        });
    }
    group.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
