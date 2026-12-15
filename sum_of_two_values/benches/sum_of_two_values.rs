use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use std::time::Duration;
use sum_of_two_values::*;

fn bench(c: &mut Criterion) {
    let mut group = c.benchmark_group("sum_of_two_values");

    // all cases have NO answer, so every algorithm has to do its full work
    // (best case would be the answer at positions 1 and 2, which says nothing)
    for n in [100usize, 1_000, 10_000, 200_000] {
        let (a, x) = generate_impossible(n, 1);
        if n == 200_000 {
            // brute force needs ~2*10^10 additions here, a single run takes
            // seconds, so take fewer samples for this size
            group.sample_size(10).measurement_time(Duration::from_secs(60));
        }
        group.bench_with_input(BenchmarkId::new("brute_force", n), &a, |b, a| {
            b.iter(|| brute_force(black_box(a), black_box(x)))
        });
        group.bench_with_input(BenchmarkId::new("two_pointers", n), &a, |b, a| {
            b.iter(|| two_pointers(black_box(a), black_box(x)))
        });
        group.bench_with_input(BenchmarkId::new("hash_map", n), &a, |b, a| {
            b.iter(|| hash_map(black_box(a), black_box(x)))
        });
    }
    group.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
