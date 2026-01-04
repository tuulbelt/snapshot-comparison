//! Snapshot Comparison Benchmarks
//!
//! Measures performance of core operations using Criterion for statistical rigor.
//!
//! Run: cargo bench
//!
//! See: /docs/BENCHMARKING_STANDARDS.md

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use snapshot_comparison::{compare_snapshots, SnapshotConfig, SnapshotManager};
use std::path::PathBuf;
use tempfile::TempDir;

fn create_temp_dir() -> TempDir {
    tempfile::tempdir().expect("Failed to create temp dir")
}

fn snapshot_creation_benchmarks(c: &mut Criterion) {
    let mut group = c.benchmark_group("Snapshot Creation");

    group.bench_function("create: text snapshot", |b| {
        let temp_dir = create_temp_dir();
        let mut counter = 0u64;
        b.iter(|| {
            counter += 1;
            let config = SnapshotConfig {
                name: format!("bench-{}", counter),
                snapshot_dir: temp_dir.path().to_path_buf(),
                ..Default::default()
            };
            black_box(SnapshotManager::new(config))
        })
    });

    group.bench_function("create: json snapshot", |b| {
        let temp_dir = create_temp_dir();
        let mut counter = 0u64;
        b.iter(|| {
            counter += 1;
            let config = SnapshotConfig {
                name: format!("bench-{}", counter),
                snapshot_dir: temp_dir.path().to_path_buf(),
                format: snapshot_comparison::SnapshotFormat::Json,
                ..Default::default()
            };
            black_box(SnapshotManager::new(config))
        })
    });

    group.finish();
}

fn snapshot_comparison_benchmarks(c: &mut Criterion) {
    let mut group = c.benchmark_group("Snapshot Comparison");

    let small_a = "line 1\nline 2\nline 3";
    let small_b = "line 1\nline 2 modified\nline 3";

    let medium_a: String = (1..=100)
        .map(|i| format!("line {}", i))
        .collect::<Vec<_>>()
        .join("\n");
    let medium_b: String = (1..=100)
        .map(|i| {
            if i % 10 == 0 {
                format!("line {} modified", i)
            } else {
                format!("line {}", i)
            }
        })
        .collect::<Vec<_>>()
        .join("\n");

    group.bench_function("compare: small text (matching)", |b| {
        b.iter(|| black_box(compare_snapshots(small_a, small_a)))
    });

    group.bench_function("compare: small text (different)", |b| {
        b.iter(|| black_box(compare_snapshots(small_a, small_b)))
    });

    group.bench_function("compare: medium text (10% different)", |b| {
        b.iter(|| black_box(compare_snapshots(&medium_a, &medium_b)))
    });

    group.finish();
}

criterion_group!(
    benches,
    snapshot_creation_benchmarks,
    snapshot_comparison_benchmarks
);
criterion_main!(benches);
