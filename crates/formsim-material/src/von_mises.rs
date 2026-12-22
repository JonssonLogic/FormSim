//! The von Mises yield function and the plane-stress return mapping (material.md, "Von Mises
//! yield function" and "Return mapping").

use std::f64::consts::SQRT_2;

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
    ///    - the bracket [Δγlo, Δγhi] holds the root: it starts with Δγlo = 0. Until an
    ///      iterate has F < 0, which becomes Δγhi, each step is Newton's step to the right, or
    ///      a doubling when Newton's step is not to the right;
    ///    - after each evaluation of F, the bracket shrinks to the side where F changes sign;
    ///    - with a bracket, Newton's step is taken from either side of the root when it lies
    ///      inside the bracket and is at most half the last step, a variant of rtsafe's test,
    ///      which compares it with the step before the last; otherwise it is replaced by
    ///      bisection;
    ///    - converged when |F| <= 10⁻¹² σy²/3, with F finite;
    ///    - every evaluation of F counts toward the 50 iterations, the one at Δγ = 0 and the
    ///      doubling's too, so the iteration always ends, even when F is NaN (for example
    ///      when C Δε overflows).
    ///    - when σ̄(σ*) > σy(ε̄pn) but the roundings of the eigenbasis give F(0) <= 0, the trial
    ///      stress lies on the yield surface to the precision of the arithmetic, and the step
    ///      returns what an elastic step returns (σn+1 = σ*, Δε̄p = Δγ = 0);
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
        let finite = [
            state.stress.s11,
            state.stress.s22,
            state.stress.s12,
            state.eps_p,
            d_eps.e11,
            d_eps.e22,
            d_eps.g12,
        ]
        .iter()
        .all(|x| x.is_finite());
        if !finite {
            return Err(MaterialError::NotFinite {
                state: *state,
                d_eps: *d_eps,
            });
        }

        // Elastic predictor.
        let e = self.elastic.youngs_modulus();
        let nu = self.elastic.poisson_ratio();
        let d_sigma = self.elastic.stress_increment(d_eps);
        let trial = Stress2 {
            s11: state.stress.s11 + d_sigma.s11,
            s22: state.stress.s22 + d_sigma.s22,
            s12: state.stress.s12 + d_sigma.s12,
        };

        // Yield check against the hardening at the start of the step, without tolerance. A NaN
        // (an overflow in C Δε) is not <=, and goes on to the corrector, which cannot converge.
        let start = self.hardening.at(state.eps_p);
        let elastic = Update {
            state: PointState {
                stress: trial,
                eps_p: state.eps_p,
            },
            d_eps_p: 0.0,
            d_eps33: -(nu / e) * (d_sigma.s11 + d_sigma.s22),
            d_gamma: 0.0,
            beyond_table: start.beyond_table,
        };
        if trial.von_mises() <= start.stress {
            return Ok(elastic);
        }

        // Plastic corrector: F(Δγ) = 0 in the eigenbasis of C and P.
        let corrector = Corrector {
            c1: e / (3.0 * (1.0 - nu)),
            c2: 2.0 * self.elastic.shear_modulus(),
            a1: (trial.s11 + trial.s22) / SQRT_2,
            a2: (trial.s22 - trial.s11) / SQRT_2,
            a3: trial.s12,
            eps_p: state.eps_p,
        };
        let not_converged = || MaterialError::NotConverged {
            state: *state,
            d_eps: *d_eps,
        };
        let (d_gamma, at) = match self.solve(&corrector).ok_or_else(not_converged)? {
            Solution::Root(d_gamma, at) => (d_gamma, at),
            // The trial stress lies on the yield surface to the precision of the arithmetic:
            // the result of an elastic step.
            Solution::OnSurface => return Ok(elastic),
        };

        // The new stress, from the scaled components.
        let a1 = corrector.a1 / (1.0 + corrector.c1 * d_gamma);
        let a2 = corrector.a2 / (1.0 + corrector.c2 * d_gamma);
        let stress = Stress2 {
            s11: (a1 - a2) / SQRT_2,
            s22: (a1 + a2) / SQRT_2,
            s12: corrector.a3 / (1.0 + corrector.c2 * d_gamma),
        };
        let d_eps_p = at.d_eps_p;
        let eps_p = state.eps_p + d_eps_p;
        let d_eps33 = -(nu / e)
            * ((stress.s11 - state.stress.s11) + (stress.s22 - state.stress.s22))
            - d_gamma * (stress.s11 + stress.s22) / 3.0;
        Ok(Update {
            state: PointState { stress, eps_p },
            d_eps_p,
            d_eps33,
            d_gamma,
            beyond_table: at.beyond_table,
        })
    }

    /// Solves F(Δγ) = 0 for Δγ > 0 by Newton's method safeguarded by bisection (`rtsafe`,
    /// Press et al. 2007, §9.4). Returns the root with its evaluation, or `None` when F has
    /// not converged after [`MAX_ITERATIONS`] evaluations, the evaluation at Δγ = 0 included.
    fn solve(&self, corrector: &Corrector) -> Option<Solution> {
        // F decreases from F(0) > 0, so the root lies to the right of `lo`, where F > 0, and,
        // once an iterate has F < 0, to the left of `hi`.
        let mut lo = 0.0;
        let mut hi: Option<f64> = None;
        let at_zero = self.evaluate(corrector, 0.0);
        if at_zero.f <= 0.0 {
            // σ̄(σ*) > σy(ε̄pn), but the roundings of the eigenbasis put F(0) at or below 0.
            return Some(Solution::OnSurface);
        }
        let mut x = newton_or_double(0.0, &at_zero);
        // The last step taken, for the test that Newton's method converges fast enough: a
        // variant of rtsafe's test, which compares Newton's step with the step before the last.
        let mut step = x;
        for _ in 1..MAX_ITERATIONS {
            let at = self.evaluate(corrector, x);
            // A non-finite F (σy = ∞, or NaN) never counts as converged.
            if at.f.is_finite() && at.f.abs() <= CONVERGED * at.sigma_y * at.sigma_y / 3.0 {
                return Some(Solution::Root(x, at));
            }
            if at.f > 0.0 {
                lo = x;
            } else {
                hi = Some(x);
            }
            let next = match hi {
                // No upper end yet: Newton's step to the right, or doubling.
                None => newton_or_double(x, &at),
                // With a bracket: Newton's step, from either side of the root, if it lies
                // inside the bracket and converges fast enough; else bisection. A NaN step
                // fails both comparisons.
                Some(hi) => {
                    let newton = x - at.f / at.f_prime;
                    let fast = 2.0 * at.f.abs() <= (step * at.f_prime).abs();
                    if newton > lo && newton < hi && fast {
                        newton
                    } else {
                        0.5 * (lo + hi)
                    }
                }
            };
            step = next - x;
            x = next;
        }
        None
    }

    /// F, F′ and what the new state needs at Δγ = `d_gamma`.
    fn evaluate(&self, c: &Corrector, d_gamma: f64) -> Evaluation {
        let d1 = 1.0 + c.c1 * d_gamma;
        let d2 = 1.0 + c.c2 * d_gamma;
        let (a1, a2, a3) = (c.a1 / d1, c.a2 / d2, c.a3 / d2);
        let xi = a1 * a1 / 3.0 + a2 * a2 + 2.0 * a3 * a3;
        let root = (2.0 * xi / 3.0).sqrt();
        let d_eps_p = d_gamma * root;
        let yield_point = self.hardening.at(c.eps_p + d_eps_p);
        let xi_prime = -(2.0 / 3.0) * a1 * a1 * c.c1 / d1
            - 2.0 * a2 * a2 * c.c2 / d2
            - 4.0 * a3 * a3 * c.c2 / d2;
        let d_eps_p_prime = (2.0 * xi + d_gamma * xi_prime) / (3.0 * root);
        Evaluation {
            f: xi / 2.0 - yield_point.stress * yield_point.stress / 3.0,
            f_prime: xi_prime / 2.0
                - (2.0 / 3.0) * yield_point.stress * yield_point.slope * d_eps_p_prime,
            sigma_y: yield_point.stress,
            d_eps_p,
            beyond_table: yield_point.beyond_table,
        }
    }
}

/// The most evaluations of F that the corrector may use, the one at Δγ = 0 included.
const MAX_ITERATIONS: usize = 50;

/// The corrector has converged when |F| <= CONVERGED · σy²/3 (material.md, "Solving
/// F(Δγ) = 0").
const CONVERGED: f64 = 1e-12;

/// The trial stress in the eigenbasis of C and P, the eigenvalues of CP, and ε̄pn.
struct Corrector {
    /// a1* = (σ11* + σ22*)/√2.
    a1: f64,
    /// a2* = (σ22* − σ11*)/√2.
    a2: f64,
    /// a3* = σ12*.
    a3: f64,
    /// c1 = E/(3(1 − ν)).
    c1: f64,
    /// c2 = 2G.
    c2: f64,
    /// ε̄pn.
    eps_p: f64,
}

/// F and F′ at one Δγ, with σy there, Δε̄p and whether ε̄pn + Δε̄p lies past the table.
struct Evaluation {
    f: f64,
    f_prime: f64,
    sigma_y: f64,
    d_eps_p: f64,
    beyond_table: bool,
}

/// The result of the corrector.
enum Solution {
    /// The root Δγ > 0 and the evaluation there.
    Root(f64, Evaluation),
    /// F(0) is not positive although σ̄(σ*) > σy(ε̄pn): the trial stress lies on the yield
    /// surface to the precision of the arithmetic, and the step is returned as an elastic one.
    OnSurface,
}

/// Newton's step from `x` where F = `at.f`, or twice `x` when that is not a step to the right
/// (F′ not negative, or not finite), so that a bracket is found. At x = 0, where F > 0
/// and F′ < 0 always give a step to the right, a step that is not to the right means a NaN or
/// an infinity, which no iteration resolves: the smallest positive step keeps the loop going
/// to its end.
fn newton_or_double(x: f64, at: &Evaluation) -> f64 {
    let newton = x - at.f / at.f_prime;
    if newton > x && newton.is_finite() {
        newton
    } else if x > 0.0 {
        2.0 * x
    } else {
        f64::MIN_POSITIVE
    }
}
