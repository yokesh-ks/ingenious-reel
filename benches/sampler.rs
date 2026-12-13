use criterion::{black_box, criterion_group, criterion_main, Criterion};
use ingenious_reel::analysis::sampler;
use ingenious_reel::skills::DetailLevel;

fn bench_interval_calculation(c: &mut Criterion) {
    c.bench_function("sampler::interval_secs standard 600s", |b| {
        b.iter(|| sampler::interval_secs(black_box(DetailLevel::Standard), black_box(600.0)))
    });
}

fn bench_sample_timestamps(c: &mut Criterion) {
    c.bench_function("sampler::sample_timestamps 600s@5s", |b| {
        b.iter(|| sampler::sample_timestamps(black_box(600.0), black_box(5.0)))
    });
}

criterion_group!(benches, bench_interval_calculation, bench_sample_timestamps);
criterion_main!(benches);
