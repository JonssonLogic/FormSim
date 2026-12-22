//! The stress resultants and the internal nodal forces (shell.md, "Through-thickness
//! integration" and "Nodal forces").

use formsim_core::math::Stress2;
use formsim_material::PointState;

use crate::{GaussRule, Geometry, SHEAR_CORRECTION};

/// The forces and moments at the four nodes of an element: [fx, fy, fz, mx, my, mz] per node,
/// in N and N·mm. In the element frame from [`internal_forces`] and [`hourglass_forces`]; in
/// global axes in the slots of [`StepOutputs::forces`].
///
/// [`hourglass_forces`]: crate::hourglass_forces
/// [`StepOutputs::forces`]: crate::StepOutputs::forces
pub type NodalForces = [[f64; 6]; 4];

/// The stress resultants of an element, in the element frame (shell.md, "Through-thickness
/// integration"). The shear components are the tensor ones, like a stress's.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Resultants {
    /// f̂ = ∫ σ dẑ = (t/2) Σk wk σk: (f̂11, f̂22, f̂12) in N/mm.
    pub membrane: Stress2,
    /// m̂ = −∫ ẑ σ dẑ = −(t²/4) Σk wk ζk σk: (m̂11, m̂22, m̂12) in N·mm/mm. The sign makes a
    /// positive curvature κ11 give a negative m̂11.
    pub moment: Stress2,
    /// (f̂23, f̂31) = t (σ23, σ31), in N/mm.
    pub shear: [f64; 2],
}

/// The resultants of the stresses `points` at the integration points of `rule`, the
/// transverse shear stresses `transverse_shear` = (σ23, σ31) and the thickness `thickness`.
/// The mesh pass passes tn+1.
///
/// # Panics
///
/// If `points` and `rule` differ in length.
pub fn resultants(
    points: &[PointState],
    transverse_shear: [f64; 2],
    thickness: f64,
    rule: &GaussRule,
) -> Resultants {
    assert_eq!(
        points.len(),
        rule.len(),
        "resultants: {} points for a rule of {}",
        points.len(),
        rule.len()
    );
    let mut force = [0.0; 3];
    let mut moment = [0.0; 3];
    for ((point, &zeta), &weight) in points.iter().zip(rule.points()).zip(rule.weights()) {
        let s = point.stress;
        let weight_zeta = weight * zeta;
        force[0] += weight * s.s11;
        force[1] += weight * s.s22;
        force[2] += weight * s.s12;
        moment[0] += weight_zeta * s.s11;
        moment[1] += weight_zeta * s.s22;
        moment[2] += weight_zeta * s.s12;
    }
    let half_t = 0.5 * thickness;
    let quarter_t2 = 0.25 * thickness * thickness;
    Resultants {
        membrane: Stress2 {
            s11: half_t * force[0],
            s22: half_t * force[1],
            s12: half_t * force[2],
        },
        moment: Stress2 {
            s11: -quarter_t2 * moment[0],
            s22: -quarter_t2 * moment[1],
            s12: -quarter_t2 * moment[2],
        },
        shear: [
            thickness * transverse_shear[0],
            thickness * transverse_shear[1],
        ],
    }
}

/// The internal nodal forces and moments of the resultants `r`, in the element frame of `g`,
/// with κ = 5/6 (shell.md, "Nodal forces"):
///
/// ```text
/// f̂xI = A ( B1I f̂11 + B2I f̂12 )
/// f̂yI = A ( B2I f̂22 + B1I f̂12 )
/// f̂zI = A κ ( B1I f̂31 + B2I f̂23 )
/// m̂xI = A ( B2I m̂22 + B1I m̂12 − κ f̂23 / 4 )
/// m̂yI = −A ( B1I m̂11 + B2I m̂12 − κ f̂31 / 4 )
/// m̂zI = 0
/// ```
///
/// They are the work conjugates of the velocity strains: ΣI (f̂I · v̂I + m̂I · θ̂I) =
/// A [f̂ · Dᵐ − m̂ · κ̇ + κ (f̂31 γ̇31 + f̂23 γ̇23)]. They are internal forces: the equation of
/// motion is M a = fext − fint. The drilling moment m̂z is 0.
pub fn internal_forces(g: &Geometry, r: &Resultants) -> NodalForces {
    let (b1, b2, area) = (g.b1(), g.b2(), g.area());
    let (f, m) = (r.membrane, r.moment);
    let [f23, f31] = r.shear;
    let kappa = SHEAR_CORRECTION;
    std::array::from_fn(|i| {
        [
            area * (b1[i] * f.s11 + b2[i] * f.s12),
            area * (b2[i] * f.s22 + b1[i] * f.s12),
            area * kappa * (b1[i] * f31 + b2[i] * f23),
            area * (b2[i] * m.s22 + b1[i] * m.s12 - kappa * f23 / 4.0),
            -area * (b1[i] * m.s11 + b2[i] * m.s12 - kappa * f31 / 4.0),
            0.0,
        ]
    })
}
