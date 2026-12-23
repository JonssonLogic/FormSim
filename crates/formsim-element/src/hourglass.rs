//! The hourglass control of Belytschko, Lin and Tsay (1984), with the warping terms of their
//! eq. (B.11) and the conjugate moments (shell.md, "Hourglass control").
//!
//! The five hourglass rates and resultants are ordered (Mx, My, Bx, By, W): the membrane
//! modes along x̂ and ŷ, the bending modes about x̂ and ŷ, and the w mode.

use formsim_core::math::Vec3;
use formsim_material::Elastic;

use crate::{Geometry, NodalForces, SHEAR_CORRECTION, ShellParams};

/// The hourglass rates (q̇ᴹx, q̇ᴹy, q̇ᴮx, q̇ᴮy, q̇ᵂ) of the element with the geometry `g` and the
/// nodal velocities `v` (mm/s) and angular velocities `omega` (rad/s), both in the element
/// frame of `g` (BLT eqs. 4.6 and B.11):
///
/// ```text
/// q̇ᴹx = τI v̂xI − zw ΣI θ̂yI,    q̇ᴹy = τI v̂yI + zw ΣI θ̂xI
/// q̇ᴮα = τI θ̂αI,    q̇ᵂ = τI v̂zI                                  α = x, y
/// ```
///
/// The warping terms remove the membrane rates of a rigid rotation of a warped element, which
/// are τI v̂αI = 4 zw (ω̂y, −ω̂x) without them; on a flat element they vanish. q̇ᴹ and q̇ᵂ are
/// in mm/s, q̇ᴮ in rad/s.
pub fn hourglass_rates(g: &Geometry, v: &[Vec3; 4], omega: &[Vec3; 4]) -> [f64; 5] {
    let (tau, zw) = (g.tau(), g.warping());
    let mut q = [0.0; 5];
    let (mut sum_theta_x, mut sum_theta_y) = (0.0, 0.0);
    for i in 0..4 {
        q[0] += tau[i] * v[i].x;
        q[1] += tau[i] * v[i].y;
        q[2] += tau[i] * omega[i].x;
        q[3] += tau[i] * omega[i].y;
        q[4] += tau[i] * v[i].z;
        sum_theta_x += omega[i].x;
        sum_theta_y += omega[i].y;
    }
    q[0] -= zw * sum_theta_y;
    q[1] += zw * sum_theta_x;
    q
}

/// The nodal forces and moments of the hourglass resultants `q` = (Qᴹx, Qᴹy, Qᴮx, Qᴮy, Qᵂ),
/// in the element frame of `g`:
///
/// ```text
/// f̂xI = τI Qᴹx,    f̂yI = τI Qᴹy,    f̂zI = τI Qᵂ
/// m̂xI = τI Qᴮx + zw Qᴹy,    m̂yI = τI Qᴮy − zw Qᴹx,    m̂zI = 0
/// ```
///
/// The moments zw Qᴹy and −zw Qᴹx are conjugate to the warping terms of the rates: with them
/// the forces are self-equilibrated, and ΣI (f̂I · v̂I + m̂I · θ̂I) = Q · q̇ for any velocities.
/// Like the element's other forces, these are internal forces.
pub fn hourglass_forces(g: &Geometry, q: &[f64; 5]) -> NodalForces {
    let (tau, zw) = (g.tau(), g.warping());
    std::array::from_fn(|i| {
        [
            tau[i] * q[0],
            tau[i] * q[1],
            tau[i] * q[4],
            tau[i] * q[2] + zw * q[1],
            tau[i] * q[3] - zw * q[0],
            0.0,
        ]
    })
}

/// The hourglass constants: the factors of Δt q̇ in the updates of the resultants (BLT eqs.
/// 4.7 and 4.8, shell.md, "Hourglass control"):
///
/// ```text
/// Qᴹα += Δt · rm E t A BB / 8      · q̇ᴹα
/// Qᴮα += Δt · rb E t³ A BB / 192   · q̇ᴮα
/// Qᵂ  += Δt · rw κ G t³ BB / 12    · q̇ᵂ
/// ```
///
/// M1 uses the elastic E and G, also where the material yields (ADR-0006). The w-mode
/// constant has t³ and no A: with t A it would lock in twist.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HourglassConstants {
    /// CM = rm E t A BB / 8, in N/mm.
    pub membrane: f64,
    /// CB = rb E t³ A BB / 192, in N·mm.
    pub bending: f64,
    /// CW = rw κ G t³ BB / 12, in N/mm.
    pub w: f64,
}

impl HourglassConstants {
    /// The constants of the element with the geometry `g` and the thickness `thickness` (mm),
    /// with E and G of `elastic` and the coefficients of `params`. The mesh pass passes the
    /// midpoint geometry and tn.
    pub fn new(g: &Geometry, thickness: f64, elastic: &Elastic, params: &ShellParams) -> Self {
        let t = thickness;
        let t3 = t * t * t;
        let (area, bb) = (g.area(), g.bb());
        let e = elastic.youngs_modulus();
        Self {
            membrane: params.rm() * e * t * area * bb / 8.0,
            bending: params.rb() * e * t3 * area * bb / 192.0,
            w: params.rw() * SHEAR_CORRECTION * elastic.shear_modulus() * t3 * bb / 12.0,
        }
    }

    /// The factor of each of the five modes, in the order (Mx, My, Bx, By, W).
    pub(crate) fn per_mode(&self) -> [f64; 5] {
        [
            self.membrane,
            self.membrane,
            self.bending,
            self.bending,
            self.w,
        ]
    }
}
