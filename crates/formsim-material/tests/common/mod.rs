//! What the acceptance tests share: the BH250 curve, and σy of a table computed here, apart
//! from `Hardening::at`.

use std::path::Path;

/// The course steel's elastic constants: E = 207 000 MPa and ν = 0.28.
pub const E: f64 = 207_000.0;
/// See [`E`].
pub const NU: f64 = 0.28;

/// The BH250 hardening curve of `tests/data/bh250.csv`: 251 points (ε̄p, σy in MPa) from
/// ε̄p = 0 to 0.5.
pub fn bh250() -> Vec<(f64, f64)> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/bh250.csv");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let points: Vec<(f64, f64)> = text
        .lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("eps_p"))
        .map(|line| {
            let (eps_p, sigma_y) = line.split_once(',').expect("two columns");
            (
                eps_p.parse().expect("ε̄p is a number"),
                sigma_y.parse().expect("σy is a number"),
            )
        })
        .collect();
    assert_eq!(points.len(), 251, "the BH250 curve has 251 points");
    assert_eq!(
        points[250],
        (0.5, 545.21),
        "the BH250 curve ends at ε̄p = 0.5"
    );
    points
}

/// σy(ε̄p) of a table: linear between points, the last segment continued past the last point
/// (material.md, "Hardening"). A linear scan, so that it shares no code with the material.
pub fn table_sigma_y(points: &[(f64, f64)], eps_p: f64) -> f64 {
    let k = points
        .iter()
        .rposition(|&(x, _)| x <= eps_p)
        .expect("ε̄p >= 0")
        .min(points.len() - 2);
    let ((x0, y0), (x1, y1)) = (points[k], points[k + 1]);
    y0 + (y1 - y0) / (x1 - x0) * (eps_p - x0)
}

/// Asserts |actual − expected| <= rtol·|expected|; an expected 0 must be met exactly.
pub fn assert_rel(actual: f64, expected: f64, rtol: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= rtol * expected.abs(),
        "{what}: {actual:e}, expected {expected:e} within {rtol:e} relative"
    );
}
