use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use string_reorder::*;

fn bench(c: &mut Criterion) {
    let mut group = c.benchmark_group("string_reorder");

    let n = 1_000_000;
    let mut tight = vec![b'Z'; n / 2];
    tight.extend(generate(n / 2, 25, 2));
    // exactly n/2 A's and n/2 B's, shuffled (random A/B would almost never
    // be possible, and the answer is just ABAB...)
    let mut ab: Vec<u8> = (0..n).map(|i| if i % 2 == 0 { b'A' } else { b'B' }).collect();
    let mut st = 99u64;
    for i in (1..n).rev() {
        st ^= st << 13;
        st ^= st >> 7;
        st ^= st << 17;
        ab.swap(i, (st % (i as u64 + 1)) as usize);
    }
    let cases: Vec<(String, Vec<u8>)> = vec![
        ("example/10".into(), b"HATTIVATTI".to_vec()),
        ("random26/10".into(), generate(10, 26, 1)),
        ("two_letters/10".into(), generate(10, 2, 1)),
        ("random26/1000".into(), generate(1_000, 26, 1)),
        ("random26/1000000".into(), generate(n, 26, 1)),
        // only A and B, half each: the answer has to alternate ABAB...
        ("two_letters/1000000".into(), ab),
        // half the string is Z: Z is forced on every other position
        ("half_z/1000000".into(), tight),
    ];

    for (name, s) in &cases {
        group.bench_with_input(BenchmarkId::new("greedy_check", name), s, |b, s| {
            b.iter(|| greedy_check(black_box(s)))
        });
        group.bench_with_input(BenchmarkId::new("greedy_forced", name), s, |b, s| {
            b.iter(|| greedy_forced(black_box(s)))
        });
        // brute force is n!, only the 10-letter cases are possible
        if s.len() <= 10 {
            group.bench_with_input(BenchmarkId::new("brute_force", name), s, |b, s| {
                b.iter(|| brute_force(black_box(s)))
            });
        }
    }
    group.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
