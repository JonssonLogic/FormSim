//! What the acceptance tests share: shell.md's reference element and constants, materials,
//! rotations, a one-element run of the mesh pass, and assertions.
//!
//! Every value here comes from the task or from `docs/theory/shell.md` and
//! `docs/theory/material.md`, never from the element's own output.

// Each test file uses its own subset of these helpers.
#![allow(dead_code, reason = "each test file uses a subset of the helpers")]

use std::path::Path;

use formsim_core::id::NodeId;
use formsim_core::math::{Mat3, Stress2, Vec3};
use formsim_material::{Elastic, Hardening, HardeningTable, PointState, VonMises};

use formsim_element::{ElementError, ElementStates, Kinematics, ShellParams, StepOutputs, step};

/// E of the course steel and of shell.md's reference values, in MPa.
pub const E: f64 = 207_000.0;
/// ν of the course steel.
pub const NU: f64 = 0.28;
/// G = E / (2(1 + ν)) = 80 859.375 MPa (shell.md, "Reference values").
pub const G: f64 = 80_859.375;
/// The shear correction factor κ = 5/6 (shell.md, "Nodal forces").
pub const KAPPA: f64 = 5.0 / 6.0;
/// Steel's density in t/mm³ (shell.md, "Mass and rotary inertia").
pub const RHO: f64 = 7.85e-9;
/// The hourglass coefficients of shell.md's reference values.
pub const R_HG: f64 = 0.05;
/// h = (1, −1, 1, −1), the hourglass vector (shell.md, "Hourglass control").
pub const H: [f64; 4] = [1.0, -1.0, 1.0, -1.0];

/// The reference element of shell.md, "Reference values": warped, with zw = −0.05.
pub fn reference_nodes() -> [Vec3; 4] {
    [
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(2.0, 0.0, 0.1),
        Vec3::new(2.2, 1.5, 0.0),
        Vec3::new(-0.1, 1.2, 0.1),
    ]
}

/// The skew matrix of `w`: W a = w × a.
pub fn skew(w: Vec3) -> Mat3 {
    Mat3::new(0.0, -w.z, w.y, w.z, 0.0, -w.x, -w.y, w.x, 0.0)
}

/// The rotation by `angle` about the unit vector `axis`: I + sin θ K + (1 − cos θ) K²
/// (shell.md, "Rotated copy").
pub fn rodrigues(axis: Vec3, angle: f64) -> Mat3 {
    let k = skew(axis.normalize());
    Mat3::identity() + k * angle.sin() + k * k * (1.0 - angle.cos())
}

/// The Cayley transform R = (I − W/2)⁻¹ (I + W/2) of the skew matrix of `w` (shell.md,
/// "Which configuration"): x_{n+1} − x_n = W (x_n + x_{n+1})/2.
pub fn cayley(w: Vec3) -> Mat3 {
    let half = skew(w) * 0.5;
    let inverse = (Mat3::identity() - half)
        .try_inverse()
        .expect("I − W/2 is invertible for a skew W");
    inverse * (Mat3::identity() + half)
}

/// The von Mises material with the elastic constants and a flat table at 10⁶ MPa, whose yield
/// stress no point reaches (the task's pitfalls): elastic in practice.
pub fn elastic_material(e: f64, nu: f64) -> VonMises {
    VonMises {
        elastic: Elastic::new(e, nu).expect("valid elastic constants"),
        hardening: Hardening::Table(
            HardeningTable::new(vec![(0.0, 1e6), (1.0, 1e6)]).expect("a valid table"),
        ),
    }
}

/// The von Mises material with E, ν and the hardening table `table` (ε̄p, σy in MPa).
pub fn table_material(table: Vec<(f64, f64)>) -> VonMises {
    VonMises {
        elastic: Elastic::new(E, NU).expect("valid elastic constants"),
        hardening: Hardening::Table(HardeningTable::new(table).expect("a valid table")),
    }
}

/// The course steel with the BH250 curve of formsim-material's test data.
pub fn bh250_material() -> VonMises {
    VonMises {
        elastic: Elastic::new(E, NU).expect("valid elastic constants"),
        hardening: Hardening::Table(HardeningTable::new(bh250()).expect("a valid table")),
    }
}

/// The BH250 hardening curve: 251 points (ε̄p, σy in MPa) from ε̄p = 0 to 0.5, read from
/// `crates/formsim-material/tests/data/bh250.csv`.
pub fn bh250() -> Vec<(f64, f64)> {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../formsim-material/tests/data/bh250.csv");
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
    points
}

/// The nodes 0 to 3 as one element.
pub const ONE_ELEMENT: [[NodeId; 4]; 1] = [[NodeId(0), NodeId(1), NodeId(2), NodeId(3)]];

/// The inputs of one step of one element: x_n, x_{n+1}, v_{n+1/2}, ω_{n+1/2} and Δt.
#[derive(Clone, Copy, Debug)]
pub struct OneStep {
    pub x_n: [Vec3; 4],
    pub x_next: [Vec3; 4],
    pub v: [Vec3; 4],
    pub omega: [Vec3; 4],
    pub dt: f64,
}

impl OneStep {
    /// An element held at `x` (x_n = x_{n+1} = x), so that only the velocities act.
    pub fn held(x: [Vec3; 4], v: [Vec3; 4], omega: [Vec3; 4], dt: f64) -> Self {
        Self {
            x_n: x,
            x_next: x,
            v,
            omega,
            dt,
        }
    }

    /// Runs the mesh pass on the one element.
    pub fn run(
        &self,
        material: &VonMises,
        density: f64,
        params: &ShellParams,
        states: &mut ElementStates,
    ) -> Result<StepOutputs, ElementError> {
        let mut outputs = StepOutputs::new(1);
        let kinematics = Kinematics {
            x_n: &self.x_n,
            x_next: &self.x_next,
            velocity: &self.v,
            angular_velocity: &self.omega,
            dt: self.dt,
        };
        step(
            &ONE_ELEMENT,
            &kinematics,
            material,
            density,
            params,
            states,
            &mut outputs,
        )?;
        Ok(outputs)
    }
}

/// Shell parameters with NIP `nip` and shell.md's hourglass coefficients, 0.05.
pub fn params(nip: usize) -> ShellParams {
    ShellParams::new(nip, R_HG, R_HG, R_HG).expect("valid shell parameters")
}

/// A point state with the stress (σ11, σ22, σ12) and ε̄p = 0.
pub fn stress_state(s11: f64, s22: f64, s12: f64) -> PointState {
    PointState {
        stress: Stress2 { s11, s22, s12 },
        eps_p: 0.0,
    }
}

/// |actual − expected| <= rtol·|expected|; an expected 0 must be met exactly.
pub fn assert_rel(actual: f64, expected: f64, rtol: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= rtol * expected.abs(),
        "{what}: {actual:e}, expected {expected:e} within {rtol:e} relative (error {:e})",
        (actual - expected).abs()
    );
}

/// |actual − expected| <= atol.
pub fn assert_abs(actual: f64, expected: f64, atol: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= atol,
        "{what}: {actual:e}, expected {expected:e} within {atol:e} absolute (error {:e})",
        (actual - expected).abs()
    );
}

/// Each component within rtol relative.
pub fn assert_rel_all(actual: &[f64], expected: &[f64], rtol: f64, what: &str) {
    assert_eq!(actual.len(), expected.len(), "{what}: lengths");
    for (k, (&a, &e)) in actual.iter().zip(expected).enumerate() {
        assert_rel(a, e, rtol, &format!("{what}[{k}]"));
    }
}

/// |a − e| <= rtol·|e| with the Euclidean norm: a vector within rtol relative, normwise.
pub fn assert_vec_rel(actual: &Vec3, expected: &Vec3, rtol: f64, what: &str) {
    let error = (actual - expected).norm();
    assert!(
        error <= rtol * expected.norm(),
        "{what}: {actual:?}, expected {expected:?} within {rtol:e} relative (error {error:e})"
    );
}

/// The stress normwise: |σ − σref| <= rtol·|σref| (material.md, "Reference values").
pub fn assert_stress_rel(actual: &Stress2, expected: &Stress2, rtol: f64, what: &str) {
    let a = [actual.s11, actual.s22, actual.s12];
    let e = [expected.s11, expected.s22, expected.s12];
    let error = a
        .iter()
        .zip(&e)
        .map(|(x, y)| (x - y) * (x - y))
        .sum::<f64>()
        .sqrt();
    let norm = e.iter().map(|y| y * y).sum::<f64>().sqrt();
    assert!(
        error <= rtol * norm,
        "{what}: {actual:?}, expected {expected:?} within {rtol:e} normwise (error {:e})",
        error / norm
    );
}

/// shell.md's Gauss–Legendre table (Abramowitz and Stegun 1964, Table 25.4): for each NIP,
/// the points ±ζk with ζk >= 0 from the centre outward, and their weights.
#[allow(
    clippy::excessive_precision,
    reason = "the table as shell.md prints it, to 22 digits; f64 rounds each value once"
)]
pub const GAUSS_TABLE: [(usize, &[f64], &[f64]); 7] = [
    (
        3,
        &[0.0, 0.7745966692414833770359],
        &[0.8888888888888888888889, 0.5555555555555555555556],
    ),
    (
        4,
        &[0.3399810435848562648027, 0.8611363115940525752239],
        &[0.6521451548625461426269, 0.3478548451374538573731],
    ),
    (
        5,
        &[0.0, 0.5384693101056830910363, 0.9061798459386639927976],
        &[
            0.5688888888888888888889,
            0.4786286704993664680413,
            0.2369268850561890875143,
        ],
    ),
    (
        6,
        &[
            0.2386191860831969086305,
            0.6612093864662645136614,
            0.9324695142031520278123,
        ],
        &[
            0.4679139345726910473899,
            0.3607615730481386075698,
            0.1713244923791703450403,
        ],
    ),
    (
        7,
        &[
            0.0,
            0.4058451513773971669066,
            0.7415311855993944398639,
            0.9491079123427585245262,
        ],
        &[
            0.4179591836734693877551,
            0.3818300505051189449504,
            0.2797053914892766679015,
            0.1294849661688696932706,
        ],
    ),
    (
        8,
        &[
            0.1834346424956498049395,
            0.5255324099163289858177,
            0.7966664774136267395916,
            0.9602898564975362316836,
        ],
        &[
            0.3626837833783619829652,
            0.3137066458778872873380,
            0.2223810344533744705444,
            0.1012285362903762591525,
        ],
    ),
    (
        9,
        &[
            0.0,
            0.3242534234038089290385,
            0.6133714327005903973087,
            0.8360311073266357942994,
            0.9681602395076260898356,
        ],
        &[
            0.3302393550012597631645,
            0.3123470770400028400686,
            0.2606106964029354623187,
            0.1806481606948574040585,
            0.08127438836157441197189,
        ],
    ),
];

/// shell.md's table for `nip`, expanded to all points in ascending order of ζ, with their
/// weights.
pub fn table_rule(nip: usize) -> (Vec<f64>, Vec<f64>) {
    let (_, positive, weights) = GAUSS_TABLE
        .iter()
        .find(|(n, _, _)| *n == nip)
        .expect("NIP 3 to 9");
    let mut points = Vec::new();
    let mut w = Vec::new();
    // From −ζmax in to the centre, then from the centre out to +ζmax; a 0 appears once.
    for (z, wk) in positive.iter().zip(*weights).rev() {
        if *z != 0.0 {
            points.push(-z);
            w.push(*wk);
        }
    }
    for (z, wk) in positive.iter().zip(*weights) {
        points.push(*z);
        w.push(*wk);
    }
    assert_eq!(points.len(), nip, "the table's NIP {nip}");
    (points, w)
}

/// The force (first three components) and the moment (last three) of a slot as vectors.
pub fn force_and_moment(slot: &[f64; 6]) -> (Vec3, Vec3) {
    (
        Vec3::new(slot[0], slot[1], slot[2]),
        Vec3::new(slot[3], slot[4], slot[5]),
    )
}
