use criterion::{black_box, criterion_group, criterion_main, Criterion};
use ingenious_reel::analysis::dedup;
use std::path::PathBuf;

fn bench_hamming_distance(c: &mut Criterion) {
    let a = [0xDEAD_BEEF_0000_0001u64, 0x1234_5678_9ABC_DEF0, 0, 0];
    let b = [0xDEAD_BEEF_0000_0002u64, 0x1234_5678_9ABC_DEF1, 0, 0];
    c.bench_function("dedup::hamming_distance", |b_fn| {
        b_fn.iter(|| dedup::hamming_distance(black_box(&a), black_box(&b)))
    });
}

fn bench_deduplicate_no_loadable_images(c: &mut Criterion) {
    // Simulates the pure-logic path without I/O.
    let paths: Vec<PathBuf> = (0..50)
        .map(|i| PathBuf::from(format!("/nonexistent/frame_{:04}.jpg", i)))
        .collect();
    let path_refs: Vec<&std::path::Path> = paths.iter().map(|p| p.as_path()).collect();
    c.bench_function("dedup::deduplicate 50 unhashable frames", |b| {
        b.iter(|| dedup::deduplicate(black_box(&path_refs), black_box(10)).unwrap())
    });
}

criterion_group!(
    benches,
    bench_hamming_distance,
    bench_deduplicate_no_loadable_images
);
criterion_main!(benches);
