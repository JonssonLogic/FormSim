//! Benchmark of one time step (FS-106): written with the solver.

use criterion::{Criterion, criterion_group, criterion_main};

fn one_step(_c: &mut Criterion) {}

criterion_group!(benches, one_step);
criterion_main!(benches);
