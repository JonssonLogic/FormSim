//! Acceptance test of the verifier's independent values (FS-105, criterion 13): one full step
//! of a rotated, warped element, from `tools/refcalc/fs_105_element_v0.py`, section 11 (the
//! verifier's pull request #19, 98950db). The script computes the step from shell.md to 50 digits
//! and checks it there by the internal-power identity, virtual power, equilibrium, exact
//! integration through the thickness and objectivity. Every value below is the script's,
//! printed to 17 digits; its f64 run of the same formulas agrees within 5.8e-15 per component,
//! and 1-ulp changes of the nodes move the values by at most 1.7e-14.

#![allow(
    clippy::excessive_precision,
    reason = "the verifier's values as its script prints them, to 17 digits"
)]

mod common;

use common::{E, NU, OneStep, assert_rel, assert_rel_all, elastic_material, stress_state};
use formsim_core::math::Vec3;
use formsim_element::{
    ElementStates, Geometry, HourglassConstants, NodalForces, ShellParams, hourglass_forces,
    hourglass_rates, internal_forces, resultants, strain_rates,
};

/// Criterion 13's tolerance, relative, here for every component.
const RTOL: f64 = 1e-12;

// ---------------------------------------------------------------- the inputs

/// x_n: shell.md's rotated copy of the reference element (0.7 rad about (1, 2, 3)/√14, then
/// (10, −5, 3)), rounded to f64.
const X_N: [[f64; 3]; 4] = [
    [10.0, -5.0, 3.0],
    [11.60275232763143, -3.9069047885330708, 2.5036857498115705],
    [10.995212256274137, -2.5416968917884595, 2.762727175767594],
    [9.381794921369623, -4.063714812482662, 3.448544901198567],
];
/// x_{n+1} = x_n + Δt v in f64, as the script prints it.
const X_NEXT: [[f64; 3]; 4] = [
    [10.0015, -5.0009, 3.0006],
    [11.60195232763143, -3.9056047885330707, 2.5032857498115706],
    [10.996312256274136, -2.5411968917884593, 2.763927175767594],
    [9.381194921369623, -4.064714812482662, 3.447844901198567],
];
/// v_{n+1/2} in mm/s, global.
const V: [[f64; 3]; 4] = [
    [150.0, -90.0, 60.0],
    [-80.0, 130.0, -40.0],
    [110.0, 50.0, 120.0],
    [-60.0, -100.0, -70.0],
];
/// ω_{n+1/2} in rad/s, global.
const OMEGA: [[f64; 3]; 4] = [
    [200.0, -150.0, 120.0],
    [-180.0, 220.0, -90.0],
    [160.0, 90.0, -210.0],
    [-110.0, -170.0, 140.0],
];
/// Δt in s.
const DT: f64 = 1e-5;
/// t_n in mm.
const T_N: f64 = 0.8;
/// NIP.
const NIP: usize = 5;
/// (σ23, σ31) at t_n, in MPa.
const SHEAR_N: [f64; 2] = [-8.0, 15.0];
/// (Qᴹx, Qᴹy, Qᴮx, Qᴮy, Qᵂ) at t_n, in N, N, N·mm, N·mm, N.
const Q_N: [f64; 5] = [40.0, -30.0, 8.0, -5.0, 25.0];
/// ρ in t/mm³.
const DENSITY: f64 = 7.85e-9;

/// σn at height ζ: (120 + 60ζ, −40 + 35ζ, 25 − 30ζ + 20ζ²) MPa, with ε̄p = 0.
fn stress_n(zeta: f64) -> [f64; 3] {
    [
        120.0 + 60.0 * zeta,
        -40.0 + 35.0 * zeta,
        25.0 - 30.0 * zeta + 20.0 * zeta * zeta,
    ]
}

// ---------------------------------------------------------------- the verifier's values

/// The midpoint configuration x_{n+1/2}: frame, local coordinates, warping, A, BB, B1, B2, τ.
const MID_E: [[f64; 3]; 3] = [
    [
        0.78132926644238778,
        0.55067164155620791,
        -0.29374363071629566,
    ],
    [
        -0.48343392244184274,
        0.83165833325674339,
        0.2731960090431592,
    ],
    [
        0.39473563309269988,
        -0.071450401751192552,
        0.91601234710919623,
    ],
];
const MID_X_HAT: [f64; 4] = [
    -1.0252878939425467,
    0.97456917276151864,
    1.1758568383150972,
    -1.1251381171340691,
];
const MID_Y_HAT: [f64; 4] = [
    -0.67491188135189886,
    -0.67491188135189886,
    0.82437583733616927,
    0.52544792536762846,
];
const MID_ZW: f64 = -0.04947041695719625;
const MID_AREA: f64 = 2.8951155089773765;
const MID_BB: f64 = 0.77207163954410044;
const MID_B1: [f64; 4] = [
    -0.20730775732390776,
    0.25893400695740325,
    0.20730775732390776,
    -0.25893400695740325,
];
const MID_B2: [f64; 4] = [
    -0.36262927737851367,
    -0.38014799848782898,
    0.36262927737851367,
    0.38014799848782898,
];
const MID_TAU: [f64; 4] = [
    1.1708282330664232,
    -0.96433799275247495,
    0.82917176693357679,
    -1.035662007247525,
];

/// Dᵐ in 1/s, engineering shear.
const D_M: [f64; 3] = [32.316536266900908, -24.328287431585158, 57.074205789413314];
/// κ̇ in 1/(mm·s), engineering shear.
const KAPPA_DOT: [f64; 3] = [103.17392050935833, 14.789244045497378, -165.53345008186837];
/// (γ̇23, γ̇31) in 1/s.
const GAMMA_DOT: [f64; 2] = [-5.8550059224049625, -6.4082162436374982];
/// (q̇ᴹx, q̇ᴹy, q̇ᴮx, q̇ᴮy, q̇ᵂ) in mm/s and rad/s, with the warping terms.
const Q_DOT: [f64; 5] = [
    184.99799388075854,
    -193.91222085594253,
    462.73474889906142,
    -455.42843580725619,
    423.66900880802621,
];

/// σ_{n+1} at the five points, in ascending order of ζ, in MPa.
const SIGMA: [[f64; 3]; 5] = [
    [35.544968375900642, -141.59605696371083, 163.27509971788111],
    [93.060683360390819, -114.29652782999471, 121.93240827367776],
    [177.28575811321411, -74.319542711681329, 71.149846087533426],
    [261.51083286603741, -34.342557593367951, 31.965251818416708],
    [319.02654785052758, -7.0430284596518301, 11.871068984602571],
];
/// t_{n+1} in mm.
const T_NEXT: f64 = 0.79997514805631006;
/// (σ23, σ31) at t_{n+1}, in MPa.
const SHEAR_NEXT: [f64; 2] = [-12.734321195069638, 9.8183563967462413];
/// f̂ in N/mm, m̂ in N·mm/mm and (f̂23, f̂31) in N/mm, with t_{n+1}.
const F_HAT: [f64; 3] = [141.82420059489363, -59.453787184254531, 62.251276311766959];
const M_HAT: [f64; 3] = [-16.683308850769044, -7.9186440808598189, 8.9103504032109328];
const F_SHEAR: [f64; 2] = [-10.187140483422441, 7.8544411121566934];
/// CM, CB, CW from the midpoint A and BB and t_n.
const CONSTANTS: [f64; 3] = [2313.469857904716, 49.354023635300608, 66.591178910678663];
/// Q_{n+1}.
const Q_NEXT: [f64; 5] = [
    44.27987282615976,
    -34.486100780295853,
    8.2283782173403917,
    -5.2247722578501931,
    25.282126187644452,
];
/// ΔEhg in N·mm.
const HOURGLASS_ENERGY: f64 = 0.3078265776600494;

/// The configuration x_{n+1}: frame, warping, A, B1, B2, τ.
const END_E: [[f64; 3]; 3] = [
    [
        0.78101898980966881,
        0.55122584306112715,
        -0.2935292276728743,
    ],
    [
        -0.48393839177877217,
        0.83128613240937866,
        0.27343554821279653,
    ],
    [
        0.39473151700777589,
        -0.071508293263135481,
        0.91600960337505924,
    ],
];
const END_ZW: f64 = -0.048940827462713553;
const END_AREA: f64 = 2.8952312690291056;
const END_B1: [f64; 4] = [
    -0.20736164905093863,
    0.25880047871596436,
    0.20736164905093863,
    -0.25880047871596436,
];
const END_B2: [f64; 4] = [
    -0.36256429733228536,
    -0.38033051069459152,
    0.36256429733228536,
    0.38033051069459152,
];
const END_TAU: [f64; 4] = [
    1.1706716188992488,
    -0.96494562507609165,
    0.8293283811007512,
    -1.0350543749239084,
];

/// The nodal forces of the stresses in the element frame at x_{n+1}: (f̂x, f̂y, f̂z, m̂x, m̂y)
/// per node, in N and N·mm; m̂z = 0.
const STRESS_FORCES: [[f64; 5]; 4] = [
    [
        -150.49119823644778,
        25.035913846543561,
        4.9816882959023901,
        9.1074525915091423,
        4.0748596543997276,
    ],
    [
        37.719395201795115,
        112.11131474865612,
        14.252290941096038,
        21.540595428893138,
        27.049764545428266,
    ],
    [
        150.49119823644778,
        -25.035913846543561,
        -4.9816882959023901,
        3.181767270822912,
        5.4003168075435237,
    ],
    [
        -37.719395201795115,
        -112.11131474865612,
        -14.252290941096038,
        -9.2513755665610833,
        -17.574588083485015,
    ],
];
/// The hourglass forces in the element frame at x_{n+1}, with Q_{n+1}: as above.
const HOURGLASS_FORCES: [[f64; 5]; 4] = [
    [
        51.837190406053302,
        -40.371899429991593,
        29.597067593304823,
        11.320507156759402,
        -3.9493989814213857,
    ],
    [
        -42.727669562528575,
        33.277212073879674,
        -24.395877057389201,
        -6.2521592541438104,
        7.2087147482874604,
    ],
    [
        36.722555246266219,
        -28.600302130600113,
        20.96718478198408,
        8.5118058942218028,
        -2.1659583021670341,
    ],
    [
        -45.832076089790946,
        35.694989486712032,
        -26.168375317899702,
        -6.8290405642365519,
        7.5750169995248921,
    ],
];
/// The internal nodal forces and moments in global axes, stresses and hourglass together:
/// (fx, fy, fz, mx, my, mz) per node, in N and N·mm.
const GLOBAL_FORCES: [[f64; 6]; 4] = [
    [
        -55.979656568385247,
        -69.60189859681854,
        56.438903567171421,
        15.893909250152653,
        11.364713051867743,
        -5.9618978399468502,
    ],
    [
        -78.27464037107598,
        118.82412643297002,
        31.932844145464441,
        -4.6384343972148386,
        36.90597987381216,
        4.8798832039136955,
    ],
    [
        178.48410000269694,
        57.466920988749613,
        -54.975888293322066,
        7.567672447100783,
        9.1344770990585464,
        -2.5480169088374817,
    ],
    [
        -44.229803063235715,
        -106.6891488249011,
        -33.395859419313796,
        -7.7199340133454969,
        -17.176445710610543,
        1.9858339262959954,
    ],
];
/// Δte at x_{n+1}, in s.
const TIME_STEP: f64 = 2.3297518309475023e-7;

// ---------------------------------------------------------------- helpers

fn vectors(a: &[[f64; 3]; 4]) -> [Vec3; 4] {
    a.map(|p| Vec3::new(p[0], p[1], p[2]))
}

fn components(a: &Vec3) -> [f64; 3] {
    [a.x, a.y, a.z]
}

/// The shell parameters of the scenario: NIP 5 and rm, rb, rw = 0.05, 0.04, 0.03.
fn params() -> ShellParams {
    ShellParams::new(NIP, 0.05, 0.04, 0.03).expect("valid shell parameters")
}

/// The state at t_n: the stress profile at the element's own Gauss points, (σ23, σ31) and
/// Q_n.
fn initial_states(p: &ShellParams) -> ElementStates {
    let mut states = ElementStates::new(1, p, T_N);
    for (point, &zeta) in states.points_mut().iter_mut().zip(p.rule().points()) {
        let [s11, s22, s12] = stress_n(zeta);
        *point = stress_state(s11, s22, s12);
    }
    states.transverse_shear_mut()[0] = SHEAR_N;
    states.hourglass_mut()[0] = Q_N;
    states
}

fn one_step() -> OneStep {
    OneStep {
        x_n: vectors(&X_N),
        x_next: vectors(&X_NEXT),
        v: vectors(&V),
        omega: vectors(&OMEGA),
        dt: DT,
    }
}

fn assert_geometry(
    g: &Geometry,
    frame: &[[f64; 3]; 3],
    zw: f64,
    area: f64,
    b: [&[f64; 4]; 2],
    tau: &[f64; 4],
    what: &str,
) {
    for (k, (actual, expected)) in [g.e1(), g.e2(), g.e3()].iter().zip(frame).enumerate() {
        assert_rel_all(
            &components(actual),
            expected,
            RTOL,
            &format!("{what}: ê{}", k + 1),
        );
    }
    assert_rel(g.warping(), zw, RTOL, &format!("{what}: zw"));
    assert_rel(g.area(), area, RTOL, &format!("{what}: A"));
    assert_rel_all(g.b1(), b[0], RTOL, &format!("{what}: B1"));
    assert_rel_all(g.b2(), b[1], RTOL, &format!("{what}: B2"));
    assert_rel_all(g.tau(), tau, RTOL, &format!("{what}: τ"));
}

/// The five components (f̂x, f̂y, f̂z, m̂x, m̂y) of each node, and m̂z = 0.
fn assert_frame_forces(actual: &NodalForces, expected: &[[f64; 5]; 4], what: &str) {
    for (i, (slot, values)) in actual.iter().zip(expected).enumerate() {
        assert_rel_all(&slot[..5], values, RTOL, &format!("{what}, node {}", i + 1));
        assert_eq!(slot[5], 0.0, "{what}, node {}: m̂z", i + 1);
    }
}

// ---------------------------------------------------------------- the tests

/// The inputs are the verifier's: x_{n+1} = x_n + Δt v gives its x_{n+1} bit for bit.
#[test]
fn inputs_are_the_verifiers() {
    let s = one_step();
    for i in 0..4 {
        let x_next = s.x_n[i] + s.v[i] * DT;
        assert_eq!(
            components(&x_next).map(f64::to_bits),
            X_NEXT[i].map(f64::to_bits),
            "x_(n+1) of node {}",
            i + 1
        );
    }
    // The material is elastic in this step: no point comes near the flat table at 1e6 MPa.
    assert!(SIGMA.iter().flatten().all(|s| s.abs() < 1e3));
}

/// Criterion 13: the geometry of the midpoint configuration and the rates there, and the
/// hourglass constants of the midpoint A and BB with t_n.
#[test]
fn midpoint_rates_match_the_verifier() {
    let s = one_step();
    let x_mid: [Vec3; 4] = std::array::from_fn(|i| (s.x_n[i] + s.x_next[i]) * 0.5);
    let mid = Geometry::new(&x_mid).expect("not degenerate");
    assert_geometry(
        &mid,
        &MID_E,
        MID_ZW,
        MID_AREA,
        [&MID_B1, &MID_B2],
        &MID_TAU,
        "x_(n+1/2)",
    );
    assert_rel_all(mid.x_hat(), &MID_X_HAT, RTOL, "x_(n+1/2): x̂");
    assert_rel_all(mid.y_hat(), &MID_Y_HAT, RTOL, "x_(n+1/2): ŷ");
    assert_rel(mid.bb(), MID_BB, RTOL, "x_(n+1/2): BB");

    let v = s.v.map(|a| mid.to_local(&a));
    let omega = s.omega.map(|a| mid.to_local(&a));
    let rates = strain_rates(&mid, &v, &omega);
    let m = rates.membrane;
    let k = rates.curvature;
    assert_rel_all(&[m.e11, m.e22, m.g12], &D_M, RTOL, "Dᵐ");
    assert_rel_all(&[k.e11, k.e22, k.g12], &KAPPA_DOT, RTOL, "κ̇");
    assert_rel_all(&rates.transverse_shear, &GAMMA_DOT, RTOL, "(γ̇23, γ̇31)");
    assert_rel_all(&hourglass_rates(&mid, &v, &omega), &Q_DOT, RTOL, "q̇");

    let elastic = elastic_material(E, NU).elastic;
    let c = HourglassConstants::new(&mid, T_N, &elastic, &params());
    assert_rel_all(
        &[c.membrane, c.bending, c.w],
        &CONSTANTS,
        RTOL,
        "CM, CB, CW",
    );
}

/// Criterion 13: the step through the mesh pass: the stresses at the points, the thickness,
/// the transverse shear, the resultants, the hourglass resultants and energy, the nodal forces
/// in the element frame and in global axes, and Δte.
#[test]
fn step_matches_the_verifier() {
    let p = params();
    let mut states = initial_states(&p);
    let s = one_step();
    let outputs = s
        .run(&elastic_material(E, NU), DENSITY, &p, &mut states)
        .expect("a valid step");

    for (k, (point, expected)) in states.points().iter().zip(&SIGMA).enumerate() {
        let st = point.stress;
        assert_rel_all(
            &[st.s11, st.s22, st.s12],
            expected,
            RTOL,
            &format!("σ at point {}", k + 1),
        );
        assert_eq!(point.eps_p, 0.0, "elastic: ε̄p at point {}", k + 1);
    }
    assert_rel(states.thickness()[0], T_NEXT, RTOL, "t_(n+1)");
    assert_rel_all(
        &states.transverse_shear()[0],
        &SHEAR_NEXT,
        RTOL,
        "(σ23, σ31)",
    );
    assert_rel_all(&states.hourglass()[0], &Q_NEXT, RTOL, "Q_(n+1)");
    assert_rel(
        outputs.hourglass_energy()[0],
        HOURGLASS_ENERGY,
        RTOL,
        "ΔEhg",
    );

    let r = resultants(
        states.points(),
        states.transverse_shear()[0],
        states.thickness()[0],
        p.rule(),
    );
    let (f, m) = (r.membrane, r.moment);
    assert_rel_all(&[f.s11, f.s22, f.s12], &F_HAT, RTOL, "f̂");
    assert_rel_all(&[m.s11, m.s22, m.s12], &M_HAT, RTOL, "m̂");
    assert_rel_all(&r.shear, &F_SHEAR, RTOL, "(f̂23, f̂31)");

    let end = Geometry::new(&s.x_next).expect("not degenerate");
    assert_geometry(
        &end,
        &END_E,
        END_ZW,
        END_AREA,
        [&END_B1, &END_B2],
        &END_TAU,
        "x_(n+1)",
    );
    assert_frame_forces(&internal_forces(&end, &r), &STRESS_FORCES, "stress forces");
    assert_frame_forces(
        &hourglass_forces(&end, &states.hourglass()[0]),
        &HOURGLASS_FORCES,
        "hourglass forces",
    );
    for (i, (slot, expected)) in outputs.forces().iter().zip(&GLOBAL_FORCES).enumerate() {
        assert_rel_all(
            slot,
            expected,
            RTOL,
            &format!("global force and moment, node {}", i + 1),
        );
    }
    assert_rel(outputs.time_steps()[0], TIME_STEP, RTOL, "Δte");
}
