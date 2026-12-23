//! Acceptance tests of the resultants, the nodal forces and the hourglass forces (FS-105,
//! criteria 5 and 6; shell.md, "Through-thickness integration", "Nodal forces" and "Hourglass
//! control").

mod common;

use common::{KAPPA, assert_abs, assert_rel, params, reference_nodes, rodrigues, stress_state};
use formsim_core::math::{Stress2, Vec3};
use formsim_core::testing::SplitMix64;
use formsim_element::{
    Geometry, NodalForces, Resultants, hourglass_forces, hourglass_rates, internal_forces,
    resultants, strain_rates,
};
use formsim_material::PointState;

/// The reference element and its rotated, translated copy (shell.md, "Reference values").
fn geometries() -> [Geometry; 2] {
    let x = reference_nodes();
    let r = rodrigues(Vec3::new(1.0, 2.0, 3.0), 0.7);
    let d = Vec3::new(10.0, -5.0, 3.0);
    [
        Geometry::new(&x).expect("not degenerate"),
        Geometry::new(&x.map(|xi| r * xi + d)).expect("not degenerate"),
    ]
}

fn random_vectors(rng: &mut SplitMix64) -> [Vec3; 4] {
    std::array::from_fn(|_| {
        Vec3::new(
            rng.uniform(-1.0, 1.0),
            rng.uniform(-1.0, 1.0),
            rng.uniform(-1.0, 1.0),
        )
    })
}

/// Σ_I (f̂I · v̂I + m̂I · θ̂I).
fn power(f: &NodalForces, v: &[Vec3; 4], omega: &[Vec3; 4]) -> f64 {
    (0..4)
        .map(|i| {
            let force = Vec3::new(f[i][0], f[i][1], f[i][2]);
            let moment = Vec3::new(f[i][3], f[i][4], f[i][5]);
            force.dot(&v[i]) + moment.dot(&omega[i])
        })
        .sum()
}

/// Criterion 5: hourglass forces of the warped reference element with random resultants
/// (SplitMix64 seed 1) are self-equilibrated, and their power is Q · q̇ for random velocities.
#[test]
fn hourglass_forces_are_in_equilibrium_and_conjugate_to_the_rates() {
    let mut rng = SplitMix64::new(1);
    for g in geometries() {
        for _ in 0..10 {
            let q: [f64; 5] = std::array::from_fn(|_| rng.uniform(-1.0, 1.0));
            let f = hourglass_forces(&g, &q);
            let largest = f
                .iter()
                .flatten()
                .fold(0.0_f64, |m, value| m.max(value.abs()));
            let mut net_force = Vec3::zeros();
            let mut net_moment = Vec3::zeros();
            for (i, slot) in f.iter().enumerate() {
                let force = Vec3::new(slot[0], slot[1], slot[2]);
                let moment = Vec3::new(slot[3], slot[4], slot[5]);
                let position = Vec3::new(g.x_hat()[i], g.y_hat()[i], g.z_hat()[i]);
                net_force += force;
                net_moment += position.cross(&force) + moment;
            }
            for k in 0..3 {
                assert_abs(net_force[k], 0.0, 1e-12 * largest, "net hourglass force");
                assert_abs(net_moment[k], 0.0, 1e-12 * largest, "net hourglass moment");
            }

            let v = random_vectors(&mut rng);
            let omega = random_vectors(&mut rng);
            let q_dot = hourglass_rates(&g, &v, &omega);
            let expected: f64 = q.iter().zip(&q_dot).map(|(a, b)| a * b).sum();
            assert_rel(
                power(&f, &v, &omega),
                expected,
                1e-12,
                "hourglass power = Q · q̇",
            );
        }
    }
}

/// The hourglass forces have the shape of shell.md's formulas: τI Q on the translations, the
/// conjugate moments zw Qᴹy and −zw Qᴹx on the rotations, and no drilling moment.
#[test]
fn hourglass_forces_follow_their_definitions() {
    let [g, _] = geometries();
    let (tau, zw) = (g.tau(), g.warping());
    let q = [0.3, -0.5, 0.7, 0.11, -0.13];
    let f = hourglass_forces(&g, &q);
    // 1e-15: the expected values are the code's products, but for one addition: a few ulp of
    // values below 1.
    for i in 0..4 {
        assert_abs(f[i][0], tau[i] * q[0], 1e-15, "f̂x = τ Qᴹx");
        assert_abs(f[i][1], tau[i] * q[1], 1e-15, "f̂y = τ Qᴹy");
        assert_abs(f[i][2], tau[i] * q[4], 1e-15, "f̂z = τ Qᵂ");
        assert_abs(
            f[i][3],
            tau[i] * q[2] + zw * q[1],
            1e-15,
            "m̂x = τ Qᴮx + zw Qᴹy",
        );
        assert_abs(
            f[i][4],
            tau[i] * q[3] - zw * q[0],
            1e-15,
            "m̂y = τ Qᴮy − zw Qᴹx",
        );
        assert_eq!(f[i][5], 0.0, "no drilling moment");
    }
}

fn random_points(rng: &mut SplitMix64, nip: usize) -> Vec<PointState> {
    (0..nip)
        .map(|_| {
            stress_state(
                rng.uniform(-400.0, 400.0),
                rng.uniform(-400.0, 400.0),
                rng.uniform(-200.0, 200.0),
            )
        })
        .collect()
}

/// Criterion 6: with random stresses at every integration point and random nodal velocities,
/// Σ (f̂I · v̂I + m̂I · θ̂I) = A [f̂ · Dᵐ − m̂ · κ̇ + κ (f̂31 γ̇31 + f̂23 γ̇23)].
#[test]
fn internal_forces_are_conjugate_to_the_strain_rates() {
    let mut rng = SplitMix64::new(1);
    for g in geometries() {
        for nip in 3..=9 {
            let p = params(nip);
            let points = random_points(&mut rng, nip);
            let shear = [rng.uniform(-50.0, 50.0), rng.uniform(-50.0, 50.0)];
            let t = rng.uniform(0.5, 2.0);
            let r = resultants(&points, shear, t, p.rule());
            let f = internal_forces(&g, &r);
            for slot in &f {
                assert_eq!(slot[5], 0.0, "the drilling moment m̂z is 0");
            }

            let v = random_vectors(&mut rng);
            let omega = random_vectors(&mut rng);
            let rates = strain_rates(&g, &v, &omega);
            let expected = g.area()
                * (r.membrane.work(&rates.membrane) - r.moment.work(&rates.curvature)
                    + KAPPA
                        * (r.shear[1] * rates.transverse_shear[1]
                            + r.shear[0] * rates.transverse_shear[0]));
            assert_rel(
                power(&f, &v, &omega),
                expected,
                1e-12,
                &format!("internal power, NIP {nip}"),
            );
        }
    }
}

/// The resultants of shell.md, "Through-thickness integration": f̂ = (t/2) Σ wk σk,
/// m̂ = −(t²/4) Σ wk ζk σk and (f̂23, f̂31) = t (σ23, σ31), checked with fields that Gauss
/// integrates exactly.
#[test]
fn resultants_integrate_through_the_thickness() {
    let t = 1.6;
    for nip in 3..=9 {
        let p = params(nip);
        let zeta = p.rule().points().to_vec();
        // σ(ζ) = a + b ζ: f̂ = t a and m̂ = −(t²/4)(2/3) b = −t² b/6.
        let (a, b) = (
            Stress2 {
                s11: 120.0,
                s22: -40.0,
                s12: 25.0,
            },
            Stress2 {
                s11: 300.0,
                s22: 90.0,
                s12: -60.0,
            },
        );
        let points: Vec<PointState> = zeta
            .iter()
            .map(|z| stress_state(a.s11 + b.s11 * z, a.s22 + b.s22 * z, a.s12 + b.s12 * z))
            .collect();
        let r: Resultants = resultants(&points, [7.0, -3.0], t, p.rule());
        let what = format!("NIP {nip}");
        // 1e-14: Gauss integrates σ(ζ) = a + b ζ exactly, so only the rounding of the rule and
        // of the NIP-term sums remains, a few ulp; 1e-15 for f̂23 and f̂31, one product each.
        assert_rel(r.membrane.s11, t * a.s11, 1e-14, &format!("{what}: f̂11"));
        assert_rel(r.membrane.s22, t * a.s22, 1e-14, &format!("{what}: f̂22"));
        assert_rel(r.membrane.s12, t * a.s12, 1e-14, &format!("{what}: f̂12"));
        assert_rel(
            r.moment.s11,
            -t * t * b.s11 / 6.0,
            1e-14,
            &format!("{what}: m̂11"),
        );
        assert_rel(
            r.moment.s22,
            -t * t * b.s22 / 6.0,
            1e-14,
            &format!("{what}: m̂22"),
        );
        assert_rel(
            r.moment.s12,
            -t * t * b.s12 / 6.0,
            1e-14,
            &format!("{what}: m̂12"),
        );
        assert_rel(r.shear[0], t * 7.0, 1e-15, &format!("{what}: f̂23 = t σ23"));
        assert_rel(r.shear[1], t * -3.0, 1e-15, &format!("{what}: f̂31 = t σ31"));
    }
}

/// The nodal forces are internal forces, fint in M a = fext − fint (shell.md, "Nodal
/// forces"): in a square in tension fint points outward, +x at the right-hand nodes and −x at
/// the left-hand nodes, each half the edge force, so the element pulls those nodes inward.
#[test]
fn tension_gives_outward_internal_forces() {
    let a = 2.0;
    let x = [
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(a, 0.0, 0.0),
        Vec3::new(a, a, 0.0),
        Vec3::new(0.0, a, 0.0),
    ];
    let g = Geometry::new(&x).expect("not degenerate");
    let n11 = 50.0; // f̂11 in N/mm
    let r = Resultants {
        membrane: Stress2 {
            s11: n11,
            s22: 0.0,
            s12: 0.0,
        },
        moment: Stress2::default(),
        shear: [0.0, 0.0],
    };
    let f = internal_forces(&g, &r);
    let half_edge = n11 * a / 2.0;
    // 1e-15: B is exact in binary on this square, so each force is exact but for one rounding.
    for (i, expected) in [-half_edge, half_edge, half_edge, -half_edge]
        .into_iter()
        .enumerate()
    {
        assert_rel(f[i][0], expected, 1e-15, &format!("f̂x{i}"));
        assert_eq!(f[i][1], 0.0, "f̂y{i}");
        assert_eq!(f[i][2], 0.0, "f̂z{i}");
    }
}
