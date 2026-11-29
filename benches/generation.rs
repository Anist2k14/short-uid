use criterion::{Criterion, criterion_group, criterion_main};

use short_uid::ShortUID;
use uuid::Uuid;

fn benchmark_generation(c: &mut Criterion) {
    c.bench_function("UUID v4", |b| {
        b.iter(|| {
            std::hint::black_box(Uuid::new_v4());
        });
    });

    c.bench_function("ShortUID", |b| {
        b.iter(|| {
            std::hint::black_box(ShortUID::new());
        });
    });
    c.bench_function("SUID v2", |b| {
        b.iter(|| {
            std::hint::black_box(ShortUID::new_v2());
        });
    });
}

criterion_group!(benches, benchmark_generation);
criterion_main!(benches);
