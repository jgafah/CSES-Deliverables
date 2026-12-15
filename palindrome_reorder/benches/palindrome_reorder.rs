use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use palindrome_reorder::*;

fn bench(c: &mut Criterion) {
    let mut group = c.benchmark_group("palindrome_reorder");

    let cases = vec![
        ("possible/1000".to_string(), generate(1_000, 26, 1)),
        ("possible/100000".to_string(), generate(100_000, 26, 1)),
        ("possible/1000000".to_string(), generate(1_000_000, 26, 1)),
        // only one letter: sorting is trivial, hashing still hashes every byte
        ("one_letter/1000000".to_string(), vec![b'A'; 1_000_000]),
        // random letters: no palindrome, answer is NO SOLUTION
        ("impossible/1000000".to_string(), generate_random(1_000_000, 1)),
    ];

    for (name, s) in &cases {
        group.bench_with_input(BenchmarkId::new("count_array", name), s, |b, s| {
            b.iter(|| count_array(black_box(s)))
        });
        group.bench_with_input(BenchmarkId::new("hash_map", name), s, |b, s| {
            b.iter(|| hash_map(black_box(s)))
        });
        group.bench_with_input(BenchmarkId::new("sort_pairs", name), s, |b, s| {
            b.iter(|| sort_pairs(black_box(s)))
        });
    }
    group.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
