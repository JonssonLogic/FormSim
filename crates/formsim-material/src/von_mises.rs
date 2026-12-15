//! The von Mises yield function and the plane-stress return mapping (material.md, "Von Mises
//! yield function" and "Return mapping").

use formsim_core::math::{Strain2, Stress2};

use crate::{Elastic, Hardening, MaterialError};

/// The state at one integration point: the in-plane stress (MPa, tensor shear) and the
/// equivalent plastic strain ε̄p >= 0, which never decreases.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PointState {
    /// σ = (σ11, σ22, σ12) in MPa.
    pub stress: Stress2,
    /// ε̄p.
    pub eps_p: f64,
}

/// The result of one step of the return mapping.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Update {
    /// The new state. Its `eps_p` is computed as the sum ε̄pn + `d_eps_p`.
    pub state: PointState,
    /// Δε̄p of the step; exactly 0 for an elastic step.
    pub d_eps_p: f64,
    /// Δε33 of the step, the elastic and the plastic part (material.md, "Return mapping",
    /// step 5).
    pub d_eps33: f64,
    /// The plastic multiplier Δγ in 1/MPa; exactly 0 for an elastic step.
    pub d_gamma: f64,
    /// The new ε̄p lies past the last point of a table ([`crate::YieldPoint::beyond_table`] at
    /// the new ε̄p); false for Swift's law.
    pub beyond_table: bool,
}

/// The von Mises material: isotropic elasticity and isotropic hardening.
#[derive(Clone, Debug, PartialEq)]
pub struct VonMises {
    /// The elastic law.
    pub elastic: Elastic,
    /// The hardening law.
    pub hardening: Hardening,
}

impl VonMises {
    /// One step of the plane-stress return mapping of Simo and Taylor (1986) from `state`
    /// (σn, ε̄pn) with the strain increment `d_eps` (Δε11, Δε22, Δγ12), as material.md,
    /// "Return mapping", specifies it:
    ///
    /// 1. Elastic predictor σ* = σn + C Δε ([`Elastic::stress_increment`]).
    /// 2. If σ̄(σ*) <= σy(ε̄pn), with no tolerance and the hardening at the start of the step,
    ///    the step is elastic: σn+1 = σ*, Δε̄p = Δγ = 0 and Δε33 = −(ν/E)(Δσ11 + Δσ22).
    /// 3. Otherwise solve F(Δγ) = 0 for Δγ > 0 in the eigenbasis of C and P, with σy and H at
    ///    ε̄pn + Δε̄p, by Newton's method safeguarded by bisection (`rtsafe`, material.md,
    ///    "Solving F(Δγ) = 0"):
    ///    - the bracket [Δγlo, Δγhi] holds the root: it starts with Δγlo = 0, and Δγhi, with
    ///      F(Δγhi) < 0, is found by doubling from the first Newton step;
    ///    - after each evaluation of F, the bracket shrinks to the side where F changes sign;
    ///    - a Newton step that leaves the bracket is replaced by bisection;
    ///    - converged when |F| <= 10⁻¹² σy²/3;
    ///    - every evaluation of F counts toward the 50 iterations, the doubling's too, so the
    ///      iteration always ends, even when F is NaN (for example when C Δε overflows).
    /// 4. σn+1 from the scaled components, ε̄pn+1 = ε̄pn + Δε̄p.
    /// 5. Δε33 = −(ν/E)(Δσ11 + Δσ22) − Δγ (σ11 + σ22)n+1 / 3, with Δσ = σn+1 − σn.
    ///
    /// Hot code, called once per integration point and time step: it allocates nothing and
    /// never panics, for any input. A valid state has ε̄pn >= 0, which every state that
    /// `update` returns keeps; for a negative ε̄pn, which only a caller's error gives, the
    /// hardening is evaluated as [`Hardening::at`] says.
    ///
    /// # Errors
    ///
    /// - [`MaterialError::NotFinite`] with the input, when a component of `state` or `d_eps`
    ///   is NaN or infinite.
    /// - [`MaterialError::NotConverged`] with the input, when the corrector has not converged
    ///   after 50 iterations. An unconverged result is never returned.
    pub fn update(&self, state: &PointState, d_eps: &Strain2) -> Result<Update, MaterialError> {
        todo!("FS-104: return mapping from {state:?} with {d_eps:?}")
    }
}
