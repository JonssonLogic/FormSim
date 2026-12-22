//! Benchmark of one return-mapping update with the BH250 curve: an elastic step and a plastic
//! step. The shell element calls `VonMises::update` once per integration point and time step,
//! so these two numbers are the baseline of the material's cost (FS-104; FS-235 tracks them).

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use formsim_core::math::{Strain2, Stress2};
use formsim_material::{Elastic, Hardening, HardeningTable, PointState, VonMises};

/// The BH250 curve of `tests/data/bh250.csv`: 251 points (ε̄p, σy in MPa).
fn bh250() -> Vec<(f64, f64)> {
    include_str!("../tests/data/bh250.csv")
        .lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("eps_p"))
        .map(|line| {
            let (eps_p, sigma_y) = line.split_once(',').expect("two columns");
            (
                eps_p.parse().expect("ε̄p is a number"),
                sigma_y.parse().expect("σy is a number"),
            )
        })
        .collect()
}

fn return_mapping(c: &mut Criterion) {
    let material = VonMises {
        elastic: Elastic::new(207_000.0, 0.28).expect("valid elastic constants"),
        hardening: Hardening::Table(HardeningTable::new(bh250()).expect("a valid table")),
    };
    // A prestrained point inside the yield surface, and a small increment that stays elastic.
    let inside = PointState {
        stress: Stress2 {
            s11: 100.0,
            s22: 50.0,
            s12: 20.0,
        },
        eps_p: 0.1,
    };
    let elastic = Strain2 {
        e11: 1e-4,
        e22: -5e-5,
        g12: 1e-4,
    };
    // The same kind of point with a large increment, which yields and crosses one table point
    // (at 0.102).
    let plastic = Strain2 {
        e11: 4e-3,
        e22: -1e-3,
        g12: 3e-3,
    };
    // The two steps are what their names say.
    assert_eq!(material.update(&inside, &elastic).expect("ok").d_gamma, 0.0);
    assert!(material.update(&inside, &plastic).expect("ok").d_gamma > 0.0);
    c.bench_function("update_elastic_bh250", |b| {
        b.iter(|| material.update(black_box(&inside), black_box(&elastic)));
    });
    c.bench_function("update_plastic_bh250", |b| {
        b.iter(|| material.update(black_box(&inside), black_box(&plastic)));
    });
}

criterion_group!(benches, return_mapping);
criterion_main!(benches);
