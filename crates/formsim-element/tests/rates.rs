//! Acceptance tests of the velocity strains and the hourglass rates under rigid motion
//! (FS-105, criteria 3 and 4; shell.md, "Velocity strains", "Which configuration" and
//! "Hourglass control").

mod common;

use common::{H, assert_abs, assert_rel, cayley, reference_nodes, rodrigues};
use formsim_core::math::Vec3;
use formsim_element::{Geometry, StrainRates, hourglass_rates, strain_rates};

/// Criterion 3 and 4's tolerance for the rates of a rigid motion, absolute.
const ATOL: f64 = 1e-14;

/// Asserts that every strain rate (membrane, curvature, transverse shear) times `dt` is 0
/// within `atol`.
fn assert_rates_zero(r: &StrainRates, dt: f64, atol: f64, what: &str) {
    let values = [
        ("Dᵐ11", r.membrane.e11),
        ("Dᵐ22", r.membrane.e22),
        ("Dᵐ12 (engineering)", r.membrane.g12),
        ("κ̇11", r.curvature.e11),
        ("κ̇22", r.curvature.e22),
        ("κ̇12 (engineering)", r.curvature.g12),
        ("γ̇23", r.transverse_shear[0]),
        ("γ̇31", r.transverse_shear[1]),
    ];
    for (name, value) in values {
        assert_abs(value * dt, 0.0, atol, &format!("{what}: {name}·Δt"));
    }
}

fn local_positions(g: &Geometry) -> [Vec3; 4] {
    std::array::from_fn(|i| Vec3::new(g.x_hat()[i], g.y_hat()[i], g.z_hat()[i]))
}

/// Criterion 3: the rigid motion of the warped reference element with ω̂Δt = (0.003, 0.01,
/// 0.02) and v0Δt = (0.5, −0.2, 0.1). Its frame is the identity, so global and element
/// components agree; Δt = 1.
#[test]
fn rigid_motion_of_the_warped_element_has_no_rates_with_the_warping_terms() {
    let g = Geometry::new(&reference_nodes()).expect("not degenerate");
    let w = Vec3::new(0.003, 0.01, 0.02);
    let v0 = Vec3::new(0.5, -0.2, 0.1);
    let v = local_positions(&g).map(|x| w.cross(&x) + v0);
    let omega = [w; 4];

    // Without the warping terms: τI v̂αI = 4 zw (ω̂y, −ω̂x) = (−0.002, 0.0006).
    let tau = g.tau();
    let raw_x: f64 = (0..4).map(|i| tau[i] * v[i].x).sum();
    let raw_y: f64 = (0..4).map(|i| tau[i] * v[i].y).sum();
    assert_abs(raw_x, -0.002, 1e-15, "τI v̂xI without the warping terms");
    assert_abs(raw_y, 0.0006, 1e-15, "τI v̂yI without the warping terms");

    // With them, every hourglass rate is 0.
    let q = hourglass_rates(&g, &v, &omega);
    for (name, value) in ["q̇ᴹx", "q̇ᴹy", "q̇ᴮx", "q̇ᴮy", "q̇ᵂ"].iter().zip(q) {
        assert_abs(value, 0.0, ATOL, name);
    }
    assert_rates_zero(&strain_rates(&g, &v, &omega), 1.0, ATOL, "rigid motion");
}

/// The warping terms have the sign of BLT's (B.6) and (B.11): a membrane hourglass mode at a
/// fixed rotation, and the bending and w modes alone, give the rates of their definitions.
#[test]
fn hourglass_rates_follow_their_definitions() {
    let g = Geometry::new(&reference_nodes()).expect("not degenerate");
    let zw = g.warping();
    let tau = g.tau();
    let tau_tau: f64 = tau.iter().map(|t| t * t).sum();
    // v̂x = τ (a pure membrane hourglass mode), θ̂ = (0.3, −0.7, 0.1) at every node.
    let theta = Vec3::new(0.3, -0.7, 0.1);
    let v: [Vec3; 4] = std::array::from_fn(|i| Vec3::new(tau[i], 2.0 * tau[i], 0.5 * tau[i]));
    let omega = [theta; 4];
    let q = hourglass_rates(&g, &v, &omega);
    // 1e-14 here and below: a few ulp of rates of order τ·τ ≈ 4 to 2 τ·h = 8.
    assert_abs(q[0], tau_tau - 4.0 * zw * theta.y, 1e-14, "q̇ᴹx");
    assert_abs(q[1], 2.0 * tau_tau + 4.0 * zw * theta.x, 1e-14, "q̇ᴹy");
    assert_abs(q[2], 0.0, 1e-14, "q̇ᴮx of a uniform rotation");
    assert_abs(q[3], 0.0, 1e-14, "q̇ᴮy of a uniform rotation");
    assert_abs(q[4], 0.5 * tau_tau, 1e-14, "q̇ᵂ");

    // θ̂ = (h, −2h, 5h) and v = 0: the bending rates are τ·h and −2 τ·h, the membrane rates
    // vanish (their warping terms because Σ h = 0), and so does the w rate.
    let omega: [Vec3; 4] = std::array::from_fn(|i| Vec3::new(H[i], -2.0 * H[i], 5.0 * H[i]));
    let tau_h: f64 = tau.iter().zip(&H).map(|(t, h)| t * h).sum();
    let q = hourglass_rates(&g, &[Vec3::zeros(); 4], &omega);
    assert_abs(q[0], 0.0, 1e-14, "q̇ᴹx of a bending mode");
    assert_abs(q[1], 0.0, 1e-14, "q̇ᴹy of a bending mode");
    assert_abs(q[2], tau_h, 1e-14, "q̇ᴮx");
    assert_abs(q[3], -2.0 * tau_h, 1e-14, "q̇ᴮy");
    assert_abs(q[4], 0.0, 1e-14, "q̇ᵂ of a bending mode");
}

/// Criterion 4: rigid rotations by the Cayley transform, plus a translation, at the midpoint
/// configuration give strain and hourglass increments of 0. Evaluated at x_{n+1} instead, the
/// large rotation stretches the element (shell.md, "Which configuration").
#[test]
fn cayley_rotations_at_the_midpoint_have_no_strain_increments() {
    let tilt = rodrigues(Vec3::new(1.0, 2.0, 3.0), 0.7);
    let x_n = reference_nodes().map(|x| tilt * x + Vec3::new(10.0, -5.0, 3.0));
    let d = Vec3::new(0.4, -0.7, 0.2);
    let dt = 1e-3;
    for w in [Vec3::new(0.3, -0.2, 0.5), Vec3::new(0.003, 0.01, 0.02)] {
        let r = cayley(w);
        let x_next = x_n.map(|x| r * x + d);
        let x_mid: [Vec3; 4] = std::array::from_fn(|i| (x_n[i] + x_next[i]) * 0.5);
        let v: [Vec3; 4] = std::array::from_fn(|i| (x_next[i] - x_n[i]) / dt);
        let omega = w / dt;

        let g = Geometry::new(&x_mid).expect("not degenerate");
        let v_hat = v.map(|vi| g.to_local(&vi));
        let omega_hat = [g.to_local(&omega); 4];
        let what = format!("w = {w:?}");
        assert_rates_zero(&strain_rates(&g, &v_hat, &omega_hat), dt, ATOL, &what);
        for (k, value) in hourglass_rates(&g, &v_hat, &omega_hat).iter().enumerate() {
            assert_abs(value * dt, 0.0, ATOL, &format!("{what}: q̇[{k}]·Δt"));
        }

        // The same velocities with the geometry of x_{n+1}: about Δθ²/2 of stretch for the
        // large rotation, which is why the rates use the midpoint.
        let end = Geometry::new(&x_next).expect("not degenerate");
        let v_end = v.map(|vi| end.to_local(&vi));
        let omega_end = [end.to_local(&omega); 4];
        let wrong = strain_rates(&end, &v_end, &omega_end);
        if w.norm() > 0.1 {
            let stretch = (wrong.membrane.e11 * dt).abs() + (wrong.membrane.e22 * dt).abs();
            assert!(
                stretch > 1e-3,
                "{what}: x_{{n+1}} gives the stretch {stretch:e}"
            );
        }
    }
}

/// Criterion 4's "about Δθ²/2 = 2e-5 per step" (shell.md, "Which configuration"): one Cayley
/// step of Δθ = 2π/1000 about the normal of the reference element, with the rates taken at
/// x_{n+1}, stretches it by 1 − cos Δθ = 1.97391438629e-5 in both in-plane directions (the
/// verifier's value, tools/refcalc/fs_105_element_v0.py, section 4); at the midpoint the step
/// has no strain.
#[test]
fn rates_at_x_next_stretch_a_rotating_element_by_one_minus_cos() {
    let x_n = reference_nodes();
    let angle = 2.0 * std::f64::consts::PI / 1000.0;
    let w = Vec3::new(0.0, 0.0, 2.0 * (angle / 2.0).tan());
    let r = cayley(w);
    let x_next = x_n.map(|x| r * x);
    // Δt = 1 s, so the rates are the increments.
    let v: [Vec3; 4] = std::array::from_fn(|i| x_next[i] - x_n[i]);

    let end = Geometry::new(&x_next).expect("not degenerate");
    let wrong = strain_rates(&end, &v.map(|a| end.to_local(&a)), &[end.to_local(&w); 4]);
    let stretch = 1.97391438629e-5;
    // 1e-9: above the 12 digits that the verifier prints, and below the 3.3e-6 by which
    // Δθ²/2 differs from 1 − cos Δθ.
    assert_rel(wrong.membrane.e11, stretch, 1e-9, "Dᵐ11 Δt at x_(n+1)");
    assert_rel(wrong.membrane.e22, stretch, 1e-9, "Dᵐ22 Δt at x_(n+1)");
    assert_abs(wrong.membrane.g12, 0.0, ATOL, "Dᵐ12 Δt at x_(n+1)");

    let x_mid: [Vec3; 4] = std::array::from_fn(|i| (x_n[i] + x_next[i]) * 0.5);
    let mid = Geometry::new(&x_mid).expect("not degenerate");
    let right = strain_rates(&mid, &v.map(|a| mid.to_local(&a)), &[mid.to_local(&w); 4]);
    assert_rates_zero(&right, 1.0, ATOL, "the same step at the midpoint");
}

/// The signs of the velocity strains (shell.md, "Velocity strains" and "Pitfalls"): a fibre
/// at height ẑ moves with v̂x = v̂xᵐ + ẑ θ̂y and v̂y = v̂yᵐ − ẑ θ̂x, so θ̂y = x̂ gives κ̇11 = +1,
/// θ̂x = ŷ gives κ̇22 = −1, and the engineering shears carry both gradients.
#[test]
fn velocity_strains_have_shell_md_signs() {
    let a = 2.0;
    let x = [
        Vec3::new(-1.0, -1.0, 0.0),
        Vec3::new(1.0, -1.0, 0.0),
        Vec3::new(1.0, 1.0, 0.0),
        Vec3::new(-1.0, 1.0, 0.0),
    ];
    let g = Geometry::new(&x).expect("not degenerate");
    // 1e-15 throughout: B is exact in binary on this square (±1/4), so only the last rounding
    // of the sums remains.
    assert_abs(g.area(), a * a, 1e-15, "A");

    // Membrane: v = (0.1 x + 0.3 y, 0.2 y + 0.5 x, 0) gives Dᵐ = (0.1, 0.2, 0.3 + 0.5).
    let v = x.map(|p| Vec3::new(0.1 * p.x + 0.3 * p.y, 0.2 * p.y + 0.5 * p.x, 0.0));
    let r = strain_rates(&g, &v, &[Vec3::zeros(); 4]);
    assert_abs(r.membrane.e11, 0.1, 1e-15, "Dᵐ11");
    assert_abs(r.membrane.e22, 0.2, 1e-15, "Dᵐ22");
    assert_abs(r.membrane.g12, 0.8, 1e-15, "Dᵐ12 is the engineering shear");

    // Curvature: θ = (0.7 y + 0.2 x, 0.3 x + 0.4 y, 0).
    let omega = x.map(|p| Vec3::new(0.7 * p.y + 0.2 * p.x, 0.3 * p.x + 0.4 * p.y, 0.0));
    let r = strain_rates(&g, &[Vec3::zeros(); 4], &omega);
    assert_abs(r.curvature.e11, 0.3, 1e-15, "κ̇11 = ∂θ̂y/∂x̂");
    assert_abs(r.curvature.e22, -0.7, 1e-15, "κ̇22 = −∂θ̂x/∂ŷ");
    assert_abs(r.curvature.g12, 0.4 - 0.2, 1e-15, "κ̇12 = ∂θ̂y/∂ŷ − ∂θ̂x/∂x̂");

    // Transverse shear: v̂z = 0.6 x − 0.9 y and a uniform θ = (0.05, −0.02, 0).
    let v = x.map(|p| Vec3::new(0.0, 0.0, 0.6 * p.x - 0.9 * p.y));
    let r = strain_rates(&g, &v, &[Vec3::new(0.05, -0.02, 0.0); 4]);
    assert_abs(
        r.transverse_shear[0],
        -0.9 - 0.05,
        1e-15,
        "γ̇23 = B2 v̂z − mean θ̂x",
    );
    assert_abs(
        r.transverse_shear[1],
        0.6 - 0.02,
        1e-15,
        "γ̇31 = B1 v̂z + mean θ̂y",
    );
}
