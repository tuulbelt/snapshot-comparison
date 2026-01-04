//! Snapshot Comparison Benchmarks
//!
//! Measures performance of core operations using Criterion for statistical rigor.
//!
//! Run: cargo bench
//!
//! See: /docs/BENCHMARKING_STANDARDS.md

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use snapshot_comparison::{SnapshotConfig, SnapshotStore};
use tempfile::TempDir;

fn create_temp_dir() -> TempDir {
    tempfile::tempdir().expect("Failed to create temp dir")
}

fn snapshot_store_benchmarks(c: &mut Criterion) {
    let mut group = c.benchmark_group("Snapshot Store");

    group.bench_function("create: store", |b| {
        let temp_dir = create_temp_dir();
        b.iter(|| black_box(SnapshotStore::new(temp_dir.path().to_path_buf())))
    });

    group.bench_function("create: snapshot (small text)", |b| {
        let temp_dir = create_temp_dir();
        let store = SnapshotStore::new(temp_dir.path().to_path_buf());
        let config = SnapshotConfig::default();
        let content = b"line 1\nline 2\nline 3";
        let mut counter = 0u64;
        b.iter(|| {
            counter += 1;
            let name = format!("bench-{}", counter);
            black_box(store.create(&name, content, &config))
        })
    });

    group.bench_function("create: snapshot (medium text)", |b| {
        let temp_dir = create_temp_dir();
        let store = SnapshotStore::new(temp_dir.path().to_path_buf());
        let config = SnapshotConfig::default();
        let content: String = (1..=100).map(|i| format!("line {}\n", i)).collect();
        let content_bytes = content.as_bytes();
        let mut counter = 0u64;
        b.iter(|| {
            counter += 1;
            let name = format!("bench-{}", counter);
            black_box(store.create(&name, content_bytes, &config))
        })
    });

    group.finish();
}

fn snapshot_check_benchmarks(c: &mut Criterion) {
    let mut group = c.benchmark_group("Snapshot Check");

    // Setup: create snapshots to check against
    let temp_dir = create_temp_dir();
    let store = SnapshotStore::new(temp_dir.path().to_path_buf());
    let config = SnapshotConfig::default();

    let small_content = b"line 1\nline 2\nline 3";
    store.create("small-match", small_content, &config).unwrap();

    let medium_content: String = (1..=100).map(|i| format!("line {}\n", i)).collect();
    store
        .create("medium-match", medium_content.as_bytes(), &config)
        .unwrap();

    group.bench_function("check: small text (matching)", |b| {
        b.iter(|| black_box(store.check("small-match", small_content, &config)))
    });

    group.bench_function("check: small text (different)", |b| {
        let different = b"line 1\nline 2 modified\nline 3";
        b.iter(|| black_box(store.check("small-match", different, &config)))
    });

    group.bench_function("check: medium text (matching)", |b| {
        b.iter(|| {
            black_box(store.check("medium-match", medium_content.as_bytes(), &config))
        })
    });

    let medium_different: String = (1..=100)
        .map(|i| {
            if i % 10 == 0 {
                format!("line {} modified\n", i)
            } else {
                format!("line {}\n", i)
            }
        })
        .collect();

    group.bench_function("check: medium text (10% different)", |b| {
        b.iter(|| {
            black_box(store.check("medium-match", medium_different.as_bytes(), &config))
        })
    });

    group.finish();
}

criterion_group!(benches, snapshot_store_benchmarks, snapshot_check_benchmarks);
criterion_main!(benches);
