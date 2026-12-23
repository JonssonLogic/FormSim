//! Acceptance tests of one element through the mesh pass (FS-105, criteria 4, 9 and 10, and
//! the task's pitfalls on configurations, thicknesses and κ; shell.md, "Which configuration",
//! "Through-thickness integration", "Hourglass control" and "Pitfalls").

mod common;

use common::{
    E, G, H, KAPPA, NU, OneStep, R_HG, RHO, assert_abs, assert_rel, assert_stress_rel,
    bh250_material, cayley, elastic_material, params, reference_nodes, rodrigues, skew,
    stress_state, table_material, table_rule,
};
use formsim_core::math::{Mat3, Strain2, Vec3};
use formsim_element::{ElementStates, resultants};
use formsim_material::PointState;

/// A flat square of side 2 mm centred at the origin, in the XY plane, numbered
/// counterclockwise from (−1, −1): its frame is the global one, and B is exact in binary.
fn centred_square() -> [Vec3; 4] {
    [
        Vec3::new(-1.0, -1.0, 0.0),
        Vec3::new(1.0, -1.0, 0.0),
        Vec3::new(1.0, 1.0, 0.0),
        Vec3::new(-1.0, 1.0, 0.0),
    ]
}

/// No velocity at any node.
fn zero() -> [Vec3; 4] {
    [Vec3::zeros(); 4]
}

/// Criterion 4, through the mesh pass: one large Cayley rotation with a translation leaves a
/// stress-free element stress-free, because the rates use the midpoint configuration.
#[test]
fn one_rigid_rotation_leaves_a_stress_free_element_stress_free() {
    let material = elastic_material(E, NU);
    let p = params(5);
    let x_n = reference_nodes();
    let dt = 1e-6;
    for w in [Vec3::new(0.3, -0.2, 0.5), Vec3::new(0.003, 0.01, 0.02)] {
        let r = cayley(w);
        let d = Vec3::new(0.5, -0.2, 0.1);
        let x_next = x_n.map(|x| r * x + d);
        let v: [Vec3; 4] = std::array::from_fn(|i| (x_next[i] - x_n[i]) / dt);
        let mut states = ElementStates::new(1, &p, 1.0);
        OneStep {
            x_n,
            x_next,
            v,
            omega: [w / dt; 4],
            dt,
        }
        .run(&material, 7.85e-9, &p, &mut states)
        .expect("a valid step");
        // E·1e-14 ≈ 2.1e-9 MPa: the size of the stress that strain increments at criterion 4's
        // 1e-14 give (an equibiaxial one gives E/(1 − ν)·1e-14 ≈ 2.9e-9 MPa, a transverse
        // shear G·1e-14 ≈ 8e-10 MPa).
        for (k, point) in states.points().iter().enumerate() {
            let s = point.stress;
            for value in [s.s11, s.s22, s.s12] {
                assert_abs(value, 0.0, E * 1e-14, &format!("w = {w:?}: σ at point {k}"));
            }
        }
        for value in states.transverse_shear()[0] {
            assert_abs(value, 0.0, E * 1e-14, "transverse shear");
        }
        for value in states.hourglass()[0] {
            // Qᴹ and Qᵂ are forces (N) and Qᴮ is a moment (N·mm): C Δt q̇, with C at most
            // CM ≈ 2900 N/mm and Δt q̇ at criterion 4's 1e-14, so at most about 3e-11.
            assert_abs(value, 0.0, 1e-10, "hourglass resultant");
        }
        // 1e-14: criterion 4's limit on the strain increments, of which t changes by
        // exp(½ Σ wk Δε33,k).
        assert_rel(states.thickness()[0], 1.0, 1e-14, "thickness");
    }
}

/// Criterion 4: a prestressed element, elastic through the flat table, rotated through 2π in
/// 1000 Cayley steps with a translation, keeps its element-frame stresses, transverse shear,
/// hourglass resultants and thickness within 1e-9 relative, and its forces at x_{n+1} turn
/// with it. Evaluated at x_{n+1}, the rates would stretch it by about Δθ²/2 = 2e-5 per step;
/// evaluated at the midpoint, the forces would lag by half a step's rotation.
///
/// The velocities are those of shell.md's rigid-rotation test ("Which configuration"),
/// vI = W xI,n+1/2/Δt, with the translation's term (I − W/2) d/Δt added for
/// x_{n+1} = R x_n + d. Velocities taken as (x_{n+1} − x_n)/Δt would carry the rounding of
/// the f64 R instead, which departs by a few ulp from the rotation that ω = w/Δt describes.
/// That error repeats in every step, and the element integrates it as strain, most of it as
/// transverse shear: over the 1000 steps σ23 then moves by 9.8e-9 MPa, 2.0e-9 of its 5 MPa,
/// which fails the criterion's 1e-9 (measured; with shell.md's velocities, by 8.9e-12 MPa).
#[test]
fn prestressed_element_rotated_through_two_pi_keeps_its_state() {
    let material = elastic_material(E, NU);
    let p = params(5);
    let mut states = ElementStates::new(1, &p, 1.0);
    let zeta = p.rule().points().to_vec();
    for (point, z) in states.points_mut().iter_mut().zip(&zeta) {
        *point = stress_state(100.0 + 50.0 * z, -40.0 + 20.0 * z, 30.0 - 10.0 * z);
    }
    states.transverse_shear_mut()[0] = [5.0, -3.0];
    states.hourglass_mut()[0] = [1.0, -2.0, 0.5, -0.3, 0.7];
    let initial = states.clone();

    let tilt = rodrigues(Vec3::new(1.0, 2.0, 3.0), 0.7);
    let x0 = reference_nodes().map(|x| tilt * x + Vec3::new(10.0, -5.0, 3.0));
    let dt = 1e-6;
    let density = 7.85e-9;
    // The forces of the prestressed element at x0: a step without motion.
    let f0 = OneStep::held(x0, zero(), zero(), dt)
        .run(&material, density, &p, &mut states)
        .expect("a valid step")
        .forces()
        .to_vec();
    assert_eq!(states, initial, "a step without motion changes nothing");
    let largest = f0
        .iter()
        .flatten()
        .fold(0.0_f64, |m, value| m.max(value.abs()));
    assert!(largest > 1.0, "the prestress gives forces ({largest:e})");

    // Cayley steps of the angle 2π/1000 about an inclined axis: |w| = 2 tan(Δθ/2).
    let steps = 1000;
    let angle = 2.0 * std::f64::consts::PI / steps as f64;
    let w = Vec3::new(0.3, -0.2, 0.5).normalize() * (2.0 * (angle / 2.0).tan());
    let r = cayley(w);
    let d = Vec3::new(0.01, -0.02, 0.005);
    // x_{n+1} − x_n = W x_{n+1/2} + (I − W/2) d for the Cayley R.
    let w_skew = skew(w);
    let translation = d - w_skew * d * 0.5;
    let mut x = x0;
    let mut turned = Mat3::identity();
    for n in 0..steps {
        let x_next = x.map(|xi| r * xi + d);
        let v: [Vec3; 4] = std::array::from_fn(|i| {
            let mid = (x[i] + x_next[i]) * 0.5;
            (w_skew * mid + translation) / dt
        });
        let outputs = OneStep {
            x_n: x,
            x_next,
            v,
            omega: [w / dt; 4],
            dt,
        }
        .run(&material, density, &p, &mut states)
        .expect("a valid step");
        turned = r * turned;
        // The forces at x_{n+1} are the initial ones turned with the element.
        for (i, (slot, slot0)) in outputs.forces().iter().zip(&f0).enumerate() {
            let (f, m) = common::force_and_moment(slot);
            let (f_0, m_0) = common::force_and_moment(slot0);
            assert!(
                (f - turned * f_0).norm() <= 1e-9 * largest
                    && (m - turned * m_0).norm() <= 1e-9 * largest,
                "step {n}, node {i}: force {f:?} against {:?}, moment {m:?} against {:?}",
                turned * f_0,
                turned * m_0
            );
        }
        x = x_next;
    }
    assert!(
        (turned - Mat3::identity()).norm() < 1e-12,
        "the steps turn the element through 2π"
    );

    for (k, (point, start)) in states.points().iter().zip(initial.points()).enumerate() {
        assert_stress_rel(
            &point.stress,
            &start.stress,
            1e-9,
            &format!("σ at point {k}"),
        );
        assert_eq!(point.eps_p, 0.0, "no plastic strain");
    }
    for (a, b) in states.transverse_shear()[0]
        .iter()
        .zip(initial.transverse_shear()[0])
    {
        assert_rel(*a, b, 1e-9, "transverse shear");
    }
    for (a, b) in states.hourglass()[0].iter().zip(initial.hourglass()[0]) {
        assert_rel(*a, b, 1e-9, "hourglass resultant");
    }
    assert_rel(states.thickness()[0], 1.0, 1e-9, "thickness");
}

/// Criterion 9: a uniform curvature increment κ = (κ, 0, 0) on a flat element, elastic, gives
/// m̂11 = −E t³ κ/(12(1 − ν²)) and m̂22 = ν m̂11 for NIP 3 to 9.
#[test]
fn bending_moment_has_shell_md_sign_and_integration() {
    let material = elastic_material(E, NU);
    let x = centred_square();
    let (t, kappa, dt) = (0.8, 0.01, 1e-6);
    for nip in 3..=9 {
        let p = params(nip);
        let mut states = ElementStates::new(1, &p, t);
        // θ̂y = κ x̂/Δt gives Δt κ̇ = (κ, 0, 0).
        let omega = x.map(|xi| Vec3::new(0.0, kappa * xi.x / dt, 0.0));
        OneStep::held(x, zero(), omega, dt)
            .run(&material, 7.85e-9, &p, &mut states)
            .expect("a valid step");
        let r = resultants(
            states.points(),
            states.transverse_shear()[0],
            states.thickness()[0],
            p.rule(),
        );
        let m11 = -E * t * t * t * kappa / (12.0 * (1.0 - NU * NU));
        let what = format!("NIP {nip}");
        assert_rel(r.moment.s11, m11, 1e-12, &format!("{what}: m̂11"));
        assert_rel(
            r.moment.s22,
            NU * m11,
            1e-12,
            &format!("{what}: m̂22 = ν m̂11"),
        );
        assert_abs(
            r.moment.s12,
            0.0,
            1e-12 * m11.abs(),
            &format!("{what}: m̂12"),
        );
        for f in [r.membrane.s11, r.membrane.s22, r.membrane.s12] {
            assert_abs(
                f,
                0.0,
                1e-12 * m11.abs(),
                &format!("{what}: f̂ of pure bending"),
            );
        }
        // The top surface (ζ > 0) is stretched by a positive κ11.
        let top = states.points()[nip - 1].stress.s11;
        assert!(top > 0.0, "{what}: σ11 at the top {top}");
    }
}

/// Criterion 10: a flat square held fixed, driven by v = (ε̇1 x0, ε̇2 y0, 0) and
/// ω = (0, κ̇ x0, 0) for 20 plastic steps (BH250), gives at every integration point the state
/// of FS-104's update applied to Δt (Dᵐ + ζk tn/2 κ̇), and tn+1 = tn exp(½ Σ wk Δε33,k).
/// The forces at the right-hand nodes carry the resultants with tn+1.
#[test]
fn single_element_matches_the_material_point() {
    let material = bh250_material();
    let x0 = centred_square();
    let a = 2.0;
    let (e1, e2, kappa) = (300.0, -100.0, 400.0); // 1/s, 1/s, 1/(mm s)
    let dt = 1e-5;
    let t0 = 1.0;
    let v = x0.map(|x| Vec3::new(e1 * x.x, e2 * x.y, 0.0));
    let omega = x0.map(|x| Vec3::new(0.0, kappa * x.x, 0.0));
    for nip in [3, 5, 7, 9] {
        let p = params(nip);
        let (zeta, w) = table_rule(nip);
        let mut states = ElementStates::new(1, &p, t0);
        let mut reference = vec![PointState::default(); nip];
        let mut t = t0;
        for n in 0..20 {
            let outputs = OneStep::held(x0, v, omega, dt)
                .run(&material, 7.85e-9, &p, &mut states)
                .expect("a valid step");

            // The reference: the material at each point, with the heights from tn.
            let mut d_eps33 = 0.0;
            for k in 0..nip {
                let z = zeta[k] * t / 2.0;
                let d_eps = Strain2 {
                    e11: dt * (e1 + z * kappa),
                    e22: dt * e2,
                    g12: 0.0,
                };
                let update = material
                    .update(&reference[k], &d_eps)
                    .expect("the material converges");
                reference[k] = update.state;
                d_eps33 += w[k] * update.d_eps33;
            }
            t *= (0.5 * d_eps33).exp();

            let what = format!("NIP {nip}, step {n}");
            for (k, (point, expected)) in states.points().iter().zip(&reference).enumerate() {
                assert_stress_rel(
                    &point.stress,
                    &expected.stress,
                    1e-12,
                    &format!("{what}: σ at point {k}"),
                );
                assert_rel(
                    point.eps_p,
                    expected.eps_p,
                    1e-12,
                    &format!("{what}: ε̄p at point {k}"),
                );
            }
            assert_rel(states.thickness()[0], t, 1e-12, &format!("{what}: tn+1"));

            // Node 2 (index 1) at (1, −1): f̂x = (a/2) f̂11 and m̂y = −(a/2) m̂11, with the
            // resultants of tn+1 (shell.md, "Nodal forces").
            let f11: f64 = (0..nip)
                .map(|k| w[k] * reference[k].stress.s11)
                .sum::<f64>()
                * t
                / 2.0;
            let m11: f64 = -(0..nip)
                .map(|k| w[k] * zeta[k] * reference[k].stress.s11)
                .sum::<f64>()
                * t
                * t
                / 4.0;
            let slot = outputs.forces()[1];
            assert_rel(
                slot[0],
                a / 2.0 * f11,
                1e-12,
                &format!("{what}: fx at node 2"),
            );
            assert_rel(
                slot[4],
                -a / 2.0 * m11,
                1e-12,
                &format!("{what}: my at node 2"),
            );
        }
        let outer = &reference[nip - 1];
        assert!(
            outer.eps_p > 0.05,
            "NIP {nip}: the top yields ({})",
            outer.eps_p
        );
        assert!(t < 0.98 * t0, "NIP {nip}: the sheet thins ({t})");
    }
}

/// shell.md, "Hourglass control" and "Pitfalls": the resultants grow by Δt C q̇ with the
/// constants of the midpoint geometry and tn, and the energy is Δt Σ Q̄ q̇. A centred square
/// stretched by 2 % in the step (side 2 mm at x_n, 2.04 mm at
/// x_{n+1}, so 2.02 mm at the midpoint; elastic, so the step also thins it), with hourglass
/// velocities on top: v̂x = c1 h, v̂y = c2 h, θ̂x = c3 h and v̂z = c4 h. On a square τ = h, so
/// q̇ = 4 (c1, c2, c3, 0, c4), and from Q = 0 the step gives Q = Δt C q̇ with the square's
/// constants CM = rm E t/4, CB = rb E t³/96 and CW = rw κ G t³/(6a²) at a = 2.02 mm and t = tn.
/// The side of x_{n+1} would make CW 2 % smaller, t_{n+1} would make CM 1.5 % and CB, CW 4.5 %
/// smaller, and Qn in place of Q̄ would make the energy 0.
#[test]
fn hourglass_resultants_use_the_midpoint_geometry_and_t_n() {
    let material = elastic_material(E, NU);
    let p = params(5);
    let (t_n, dt) = (1.0, 1e-6);
    let x_n = centred_square();
    let x_next = x_n.map(|x| x * 1.02);
    let c = [100.0, -50.0, 30.0, 80.0]; // mm/s, mm/s, rad/s, mm/s
    let v: [Vec3; 4] = std::array::from_fn(|i| {
        (x_next[i] - x_n[i]) / dt + Vec3::new(c[0] * H[i], c[1] * H[i], c[3] * H[i])
    });
    let omega: [Vec3; 4] = std::array::from_fn(|i| Vec3::new(c[2] * H[i], 0.0, 0.0));
    let mut states = ElementStates::new(1, &p, t_n);
    let outputs = OneStep {
        x_n,
        x_next,
        v,
        omega,
        dt,
    }
    .run(&material, 7.85e-9, &p, &mut states)
    .expect("a valid step");
    let t_next = states.thickness()[0];
    assert!(
        t_next < 0.99 * t_n,
        "the stretch thins the element ({t_next})"
    );

    let a = 2.02;
    let cm = R_HG * E * t_n / 4.0;
    let cb = R_HG * E * t_n.powi(3) / 96.0;
    let cw = R_HG * KAPPA * G * t_n.powi(3) / (6.0 * a * a);
    let q_dot = [4.0 * c[0], 4.0 * c[1], 4.0 * c[2], 0.0, 4.0 * c[3]];
    let expected: [f64; 5] = std::array::from_fn(|k| dt * [cm, cm, cb, cb, cw][k] * q_dot[k]);
    // 1e-12 here and below: the stretched nodes are not exact in binary, so the code's A, BB
    // and τ carry a few ulp; the mix-ups this test catches change the values by 1.5 % or more.
    let q = states.hourglass()[0];
    for (k, name) in ["Qᴹx", "Qᴹy", "Qᴮx", "Qᴮy", "Qᵂ"].iter().enumerate() {
        assert_rel(q[k], expected[k], 1e-12, name);
    }
    let energy: f64 = (0..5).map(|k| dt * 0.5 * expected[k] * q_dot[k]).sum();
    assert_rel(
        outputs.hourglass_energy()[0],
        energy,
        1e-12,
        "ΔEhg = Δt Σ Q̄ q̇",
    );
    // The transverse forces are those of the w mode alone, fz = τ Qᵂ with τ = h. A square has
    // τ = h at every size, so this cannot tell which configuration gives τ; the 2π test and
    // the verifier's test do.
    for (i, slot) in outputs.forces().iter().enumerate() {
        assert_rel(
            slot[2],
            H[i] * expected[4],
            1e-12,
            &format!("fz at node {i}"),
        );
    }
}

/// shell.md, "Through-thickness integration", "Nodal forces" and "Pitfalls": the transverse
/// shear is elastic and stored without κ, σ31 += G Δt γ̇31 and σ23 += G Δt γ̇23, while the
/// forces carry κ: f̂zI = A κ (B1I f̂31 + B2I f̂23), m̂xI = −A κ f̂23/4 and m̂yI = A κ f̂31/4, with
/// f̂31 = t σ31 and f̂23 = t σ23. The centred square (A = 4 mm², B1 = (−1, 1, 1, −1)/4 and
/// B2 = (−1, −1, 1, 1)/4 in 1/mm), held fixed, with the uniform angular velocity (ψ, φ, 0):
/// γ̇31 = φ and γ̇23 = −ψ, and no other rate.
#[test]
fn transverse_shear_is_stored_without_kappa() {
    let material = elastic_material(E, NU);
    let p = params(3);
    let (t, dt) = (0.8, 1e-6);
    let (psi, phi) = (-60.0, 100.0); // rad/s
    let mut states = ElementStates::new(1, &p, t);
    let outputs = OneStep::held(centred_square(), zero(), [Vec3::new(psi, phi, 0.0); 4], dt)
        .run(&material, 7.85e-9, &p, &mut states)
        .expect("a valid step");

    let (s23, s31) = (G * dt * -psi, G * dt * phi);
    // 1e-12 here and below: a few roundings of each product and sum; κ in the stored shear
    // would change the values by a sixth.
    let [stored23, stored31] = states.transverse_shear()[0];
    assert_rel(stored23, s23, 1e-12, "σ23 = G Δt γ̇23, without κ");
    assert_rel(stored31, s31, 1e-12, "σ31 = G Δt γ̇31, without κ");
    assert_eq!(
        states.thickness()[0],
        t,
        "no in-plane strain, no change of t"
    );

    let area = 4.0;
    let b1 = [-0.25, 0.25, 0.25, -0.25];
    let b2 = [-0.25, -0.25, 0.25, 0.25];
    let (f23, f31) = (t * s23, t * s31);
    for (i, slot) in outputs.forces().iter().enumerate() {
        let what = format!("node {i}");
        let fz = area * KAPPA * (b1[i] * f31 + b2[i] * f23);
        assert_rel(slot[2], fz, 1e-12, &format!("{what}: fz"));
        assert_rel(
            slot[3],
            -area * KAPPA * f23 / 4.0,
            1e-12,
            &format!("{what}: mx"),
        );
        assert_rel(
            slot[4],
            area * KAPPA * f31 / 4.0,
            1e-12,
            &format!("{what}: my"),
        );
        assert_eq!([slot[0], slot[1], slot[5]], [0.0; 3], "{what}: fx, fy, mz");
    }
}

/// `StepOutputs::beyond_table` flags the element whose integration point lies past the last
/// point of its hardening table (material.md, "Hardening"; FS-106 writes one warning per run).
/// A held square with the short table [(0, 300), (0.01, 320)] MPa, stretched and bent in one
/// step with Δt Dᵐ11 = 0.008 and Δt κ̇11 = −0.02/mm at t = 1 mm and NIP 3: Δε11 is 0.0157 at
/// the bottom point, 0.008 in the middle and 0.0003 at the top, so only the bottom point passes
/// ε̄p = 0.01. At half that motion the element yields but stays inside the table.
#[test]
fn beyond_table_flags_an_element_past_the_end_of_its_table() {
    let material = table_material(vec![(0.0, 300.0), (0.01, 320.0)]);
    let p = params(3);
    let x = centred_square();
    let dt = 1e-6;
    for (scale, past) in [(1.0, true), (0.5, false)] {
        let (membrane, curvature) = (scale * 0.008 / dt, scale * -0.02 / dt);
        let v = x.map(|xi| Vec3::new(membrane * xi.x, 0.0, 0.0));
        let omega = x.map(|xi| Vec3::new(0.0, curvature * xi.x, 0.0));
        let mut states = ElementStates::new(1, &p, 1.0);
        let outputs = OneStep::held(x, v, omega, dt)
            .run(&material, RHO, &p, &mut states)
            .expect("a valid step");
        let eps_p: Vec<f64> = states.points().iter().map(|point| point.eps_p).collect();
        let what = format!("scale {scale}: ε̄p from the bottom {eps_p:?}");
        // The scenario: the bottom point yields, and only at scale 1 past the table's end.
        assert_eq!(eps_p[0] > 0.01, past, "{what}");
        assert!(eps_p[0] > 0.0, "{what}");
        assert!(eps_p[1..].iter().all(|e| *e < 0.01), "{what}");
        assert_eq!(outputs.beyond_table(), [past], "{what}: the flag");
    }
}
