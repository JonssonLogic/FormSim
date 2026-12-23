//! Acceptance tests of the element geometry (FS-105, criteria 1, 2 and the square of 11):
//! the corotational frame, the local coordinates, A, B, τ, BB, Ls and the hourglass constants
//! of shell.md, "Reference values".

mod common;

use common::{
    E, G, H, KAPPA, R_HG, assert_abs, assert_rel, assert_rel_all, assert_vec_rel, params,
    reference_nodes, rodrigues,
};
use formsim_core::math::Vec3;
use formsim_element::{Geometry, HourglassConstants, characteristic_length};
use formsim_material::Elastic;

/// The reference element's values (shell.md, "Reference values"), printed to 15 digits.
const X_HAT: [f64; 4] = [-1.025, 0.975, 1.175, -1.125];
const Y_HAT: [f64; 4] = [-0.675, -0.675, 0.825, 0.525];
const Z_HAT: [f64; 4] = [-0.05, 0.05, -0.05, 0.05];
const AREA: f64 = 2.895;
const B1: [f64; 4] = [
    -0.207253886010363,
    0.259067357512953,
    0.207253886010363,
    -0.259067357512953,
];
const B2: [f64; 4] = [
    -0.362694300518135,
    -0.379965457685665,
    0.362694300518135,
    0.379965457685665,
];
const TAU: [f64; 4] = [
    1.17098445595855,
    -0.963730569948187,
    0.829015544041451,
    -1.03626943005181,
];
const BB: f64 = 0.771981947315513;
const MAX_EDGE: f64 = 2.32163735324878;
const LS: f64 = 1.24696477507518;

/// The task's tolerance for the reference values, relative.
const RTOL: f64 = 1e-13;
/// The task's tolerance for the identities of B and τ, absolute.
const ATOL: f64 = 1e-14;

fn elastic() -> Elastic {
    Elastic::new(E, common::NU).expect("valid elastic constants")
}

fn reference() -> Geometry {
    Geometry::new(&reference_nodes()).expect("the reference element is not degenerate")
}

fn dot(a: &[f64; 4], b: &[f64; 4]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Criterion 1: frame, local coordinates, A, B, τ, BB, max LI and Ls.
#[test]
fn reference_element_matches_shell_md() {
    let g = reference();
    assert_vec_rel(&g.e1(), &Vec3::x(), RTOL, "ê1");
    assert_vec_rel(&g.e2(), &Vec3::y(), RTOL, "ê2");
    assert_vec_rel(&g.e3(), &Vec3::z(), RTOL, "ê3");
    assert_rel_all(g.x_hat(), &X_HAT, RTOL, "x̂");
    assert_rel_all(g.y_hat(), &Y_HAT, RTOL, "ŷ");
    assert_rel_all(g.z_hat(), &Z_HAT, RTOL, "ẑ");
    assert_rel(g.warping(), -0.05, RTOL, "zw");
    assert_rel(g.area(), AREA, RTOL, "A");
    assert_rel_all(g.b1(), &B1, RTOL, "B1");
    assert_rel_all(g.b2(), &B2, RTOL, "B2");
    assert_rel_all(g.tau(), &TAU, RTOL, "τ");
    assert_rel(g.bb(), BB, RTOL, "BB");

    let x = reference_nodes();
    let max_edge = (0..4)
        .map(|i| (x[(i + 1) % 4] - x[i]).norm())
        .fold(0.0, f64::max);
    assert_rel(max_edge, MAX_EDGE, RTOL, "max LI (the test's own edges)");
    assert_rel(characteristic_length(&x), LS, RTOL, "Ls");
}

/// Criterion 1: the properties of B and τ (shell.md, "Area and B" and "Hourglass control").
#[test]
fn b_and_tau_identities_hold() {
    let g = reference();
    let (b1, b2, tau) = (g.b1(), g.b2(), g.tau());
    let (x, y) = (g.x_hat(), g.y_hat());
    let ones = [1.0; 4];
    assert_abs(dot(b1, &ones), 0.0, ATOL, "Σ B1I");
    assert_abs(dot(b2, &ones), 0.0, ATOL, "Σ B2I");
    assert_abs(dot(b1, x), 1.0, ATOL, "B1I x̂I");
    assert_abs(dot(b1, y), 0.0, ATOL, "B1I ŷI");
    assert_abs(dot(b2, x), 0.0, ATOL, "B2I x̂I");
    assert_abs(dot(b2, y), 1.0, ATOL, "B2I ŷI");
    assert_abs(dot(b1, &H), 0.0, ATOL, "B1I hI");
    assert_abs(dot(b2, &H), 0.0, ATOL, "B2I hI");
    assert_abs(dot(tau, x), 0.0, ATOL, "τI x̂I");
    assert_abs(dot(tau, y), 0.0, ATOL, "τI ŷI");
    assert_abs(dot(tau, &ones), 0.0, ATOL, "Σ τI");
    // ẑI = zw hI, the element's warping.
    for (i, (&z, &h)) in g.z_hat().iter().zip(&H).enumerate() {
        assert_abs(z, g.warping() * h, ATOL, &format!("ẑ{i} = zw h{i}"));
    }
}

/// Criterion 1: CM, CB and CW at t = 1 mm and 0.8 mm.
#[test]
fn hourglass_constants_match_shell_md() {
    let g = reference();
    let p = params(7);
    for (t, cm, cb, cw) in [
        (1.0, 2891.38601036269, 120.474417098446, 216.742978372275),
        (0.8, 2313.10880829016, 61.6829015544042, 110.972404926605),
    ] {
        let c = HourglassConstants::new(&g, t, &elastic(), &p);
        assert_rel(c.membrane, cm, RTOL, &format!("CM at t = {t}"));
        assert_rel(c.bending, cb, RTOL, &format!("CB at t = {t}"));
        assert_rel(c.w, cw, RTOL, &format!("CW at t = {t}"));
    }
}

/// The hourglass constants scale with rm, rb and rw separately: a swap of two coefficients, or
/// t where t³ belongs, fails here (shell.md, "Hourglass control").
#[test]
fn hourglass_constants_follow_their_own_coefficient() {
    let g = reference();
    let base = HourglassConstants::new(&g, 1.0, &elastic(), &params(7));
    let p = formsim_element::ShellParams::new(7, 0.01, 0.02, 0.03).expect("valid parameters");
    let c = HourglassConstants::new(&g, 1.0, &elastic(), &p);
    assert_rel(c.membrane, base.membrane * 0.01 / R_HG, RTOL, "CM ∝ rm");
    assert_rel(c.bending, base.bending * 0.02 / R_HG, RTOL, "CB ∝ rb");
    assert_rel(c.w, base.w * 0.03 / R_HG, RTOL, "CW ∝ rw");
    let thin = HourglassConstants::new(&g, 0.5, &elastic(), &params(7));
    assert_rel(thin.membrane, base.membrane * 0.5, RTOL, "CM ∝ t");
    assert_rel(thin.bending, base.bending * 0.125, RTOL, "CB ∝ t³");
    assert_rel(thin.w, base.w * 0.125, RTOL, "CW ∝ t³");
}

/// Criterion 2: a rotated and translated copy has the frame R E and the same x̂, ŷ, ẑ, A, B, τ
/// and Ls.
#[test]
fn rotated_copy_has_the_rotated_frame_and_the_same_local_values() {
    let u = Vec3::new(1.0, 2.0, 3.0) / 14.0_f64.sqrt();
    let r = rodrigues(u, 0.7);
    let d = Vec3::new(10.0, -5.0, 3.0);
    let x = reference_nodes();
    let xr = x.map(|xi| r * xi + d);
    let g = Geometry::new(&xr).expect("the rotated copy is not degenerate");
    let reference = reference();

    // shell.md, "Rotated copy", printed to 15 digits.
    let e1 = Vec3::new(0.781639173907025, 0.550117230704358, -0.293957878438581);
    let e2 = Vec3::new(-0.482929284214212, 0.832030133774635, 0.272956338888314);
    let e3 = Vec3::new(0.394739798173800, -0.0713924994178758, 0.916015066887317);
    assert_vec_rel(&g.e1(), &e1, RTOL, "ê1′");
    assert_vec_rel(&g.e2(), &e2, RTOL, "ê2′");
    assert_vec_rel(&g.e3(), &e3, RTOL, "ê3′");
    // Each component on its own too: ê3′'s second component is the smallest.
    for (k, (a, b)) in g.e3().iter().zip(e3.iter()).enumerate() {
        assert_rel(*a, *b, RTOL, &format!("ê3′[{k}]"));
    }

    assert_rel_all(g.x_hat(), reference.x_hat(), RTOL, "x̂′");
    assert_rel_all(g.y_hat(), reference.y_hat(), RTOL, "ŷ′");
    assert_rel_all(g.z_hat(), reference.z_hat(), RTOL, "ẑ′");
    assert_rel(g.area(), reference.area(), RTOL, "A′");
    assert_rel_all(g.b1(), reference.b1(), RTOL, "B1′");
    assert_rel_all(g.b2(), reference.b2(), RTOL, "B2′");
    assert_rel_all(g.tau(), reference.tau(), RTOL, "τ′");
    assert_rel(characteristic_length(&xr), LS, RTOL, "Ls′");
    // And against shell.md's table directly.
    assert_rel_all(g.x_hat(), &X_HAT, RTOL, "x̂′ against shell.md");
    assert_rel_all(g.tau(), &TAU, RTOL, "τ′ against shell.md");
}

/// The frame comes from the diagonals (shell.md, "Pitfalls"): on the warped element an edge
/// cross product gives another normal, so ê3 here must be normal to both diagonals.
#[test]
fn normal_is_perpendicular_to_both_diagonals() {
    let u = Vec3::new(1.0, 2.0, 3.0) / 14.0_f64.sqrt();
    let r = rodrigues(u, 0.7);
    let x = reference_nodes().map(|xi| r * xi);
    let g = Geometry::new(&x).expect("not degenerate");
    // 1e-14: the rotated nodes carry a few ulp of rounding, and so do the unit vectors and the
    // diagonals (about 2.7 mm) made from them; the normal of the edges at node 1 would give
    // ê3 · r31 ≈ −0.24.
    assert_abs(g.e3().dot(&(x[2] - x[0])), 0.0, 1e-14, "ê3 · r31");
    assert_abs(g.e3().dot(&(x[3] - x[1])), 0.0, 1e-14, "ê3 · r42");
    // ê1 lies along side 1–2 projected onto the element plane.
    let side = x[1] - x[0];
    let projected = side - side.dot(&g.e3()) * g.e3();
    assert_vec_rel(&g.e1(), &projected.normalize(), 1e-14, "ê1 along side 1–2");
    // The frame is right-handed and orthonormal.
    assert_vec_rel(&g.e1().cross(&g.e2()), &g.e3(), 1e-14, "ê1 × ê2 = ê3");
    assert_vec_rel(&g.to_global(&g.to_local(&side)), &side, 1e-14, "E Eᵀ a = a");
}

/// Criterion 11: a square of side a = 2.5 mm: A·BB = 2, τ = h, Ls = a and the constants
/// CM = rm E t/4, CB = rb E t³/96 and CW = rw κ G t³/(6a²).
#[test]
fn square_element_matches_the_closed_forms() {
    let a = 2.5;
    let t = 1.2;
    let x = [
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(a, 0.0, 0.0),
        Vec3::new(a, a, 0.0),
        Vec3::new(0.0, a, 0.0),
    ];
    let g = Geometry::new(&x).expect("not degenerate");
    assert_rel(g.area() * g.bb(), 2.0, RTOL, "A·BB");
    assert_rel_all(g.tau(), &H, RTOL, "τ = h");
    assert_rel(characteristic_length(&x), a, RTOL, "Ls = a");
    let c = HourglassConstants::new(&g, t, &elastic(), &params(5));
    assert_rel(c.membrane, R_HG * E * t / 4.0, RTOL, "CM = rm E t/4");
    assert_rel(
        c.bending,
        R_HG * E * t * t * t / 96.0,
        RTOL,
        "CB = rb E t³/96",
    );
    assert_rel(
        c.w,
        R_HG * KAPPA * G * t * t * t / (6.0 * a * a),
        RTOL,
        "CW = rw κ G t³/(6a²)",
    );
}

/// Corner Jacobians: positive for every corner of a convex element, and a degenerate element
/// (parallel diagonals) has no geometry (shell.md, "Element validity").
#[test]
fn corner_jacobians_and_degenerate_elements() {
    let g = reference();
    for (i, j) in g.corner_jacobians().iter().enumerate() {
        assert!(*j > 0.0, "corner {i} of the reference element: {j}");
    }
    // The unit square: every corner Jacobian is 1.
    let square = [
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(1.0, 1.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
    ];
    let g = Geometry::new(&square).expect("not degenerate");
    assert_rel_all(&g.corner_jacobians(), &[1.0; 4], RTOL, "unit square J");

    // All four nodes on a line: no area.
    let line = [
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(2.0, 0.0, 0.0),
        Vec3::new(3.0, 0.0, 0.0),
    ];
    assert!(Geometry::new(&line).is_none(), "nodes on a line");
    let mut not_finite = square;
    not_finite[2].x = f64::NAN;
    assert!(Geometry::new(&not_finite).is_none(), "a NaN coordinate");
    not_finite[2].x = f64::INFINITY;
    assert!(
        Geometry::new(&not_finite).is_none(),
        "an infinite coordinate"
    );
}
