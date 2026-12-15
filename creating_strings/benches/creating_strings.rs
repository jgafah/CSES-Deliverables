use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use creating_strings::*;

fn bench(c: &mut Criterion) {
    let mut group = c.benchmark_group("creating_strings");

    // n is at most 8, so the cases differ in how many letters repeat:
    // 8 different letters -> 40320 answers, all the same -> 1 answer
    let cases = [
        "aabac",    // CSES example, 20 answers
        "abcdefgh", // 40320 answers, no duplicates at all
        "aabbccdd", // 2520 answers
        "aaaabbbb", // 70 answers
        "aaaaaaaa", // 1 answer
    ];

    for s in cases {
        group.bench_with_input(BenchmarkId::new("recursive_set", s), s, |b, s| {
            b.iter(|| recursive_set(black_box(s)))
        });
        group.bench_with_input(BenchmarkId::new("next_permutation", s), s, |b, s| {
            b.iter(|| next_permutation(black_box(s)))
        });
        group.bench_with_input(BenchmarkId::new("count_backtrack", s), s, |b, s| {
            b.iter(|| count_backtrack(black_box(s)))
        });
    }
    group.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
