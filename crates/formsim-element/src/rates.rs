//! The velocity strains at the centre of the element (shell.md, "Velocity strains").

use formsim_core::math::{Strain2, Vec3};

use crate::Geometry;

/// The velocity strains at the centre, in the element frame (shell.md, "Velocity strains").
///
/// The third components of `membrane` and `curvature` are engineering rates, 2d12 and 2κ̇12,
/// as [`Strain2::g12`] and the material expect (ADR-0005). The in-plane rate at height ẑ is
/// D(ẑ) = Dᵐ + ẑ κ̇.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StrainRates {
    /// Dᵐ = (B1I v̂xI, B2I v̂yI, B2I v̂xI + B1I v̂yI), in 1/s.
    pub membrane: Strain2,
    /// κ̇ = (B1I θ̂yI, −B2I θ̂xI, B2I θ̂yI − B1I θ̂xI), in 1/(mm·s).
    pub curvature: Strain2,
    /// (γ̇23, γ̇31) in 1/s, constant through the thickness:
    /// γ̇23 = B2I v̂zI − (1/4) ΣI θ̂xI and γ̇31 = B1I v̂zI + (1/4) ΣI θ̂yI.
    pub transverse_shear: [f64; 2],
}

/// The velocity strains of the element with the geometry `g` and the nodal velocities `v`
/// (mm/s) and angular velocities `omega` (rad/s), both in the element frame of `g`
/// ([`Geometry::to_local`]).
///
/// A fibre rotates rigidly, so a point at height ẑ moves with v̂x = v̂xᵐ + ẑ θ̂y and
/// v̂y = v̂yᵐ − ẑ θ̂x; the formulas are those of [`StrainRates`]. The warping zw does not enter:
/// BaI hI = 0.
pub fn strain_rates(g: &Geometry, v: &[Vec3; 4], omega: &[Vec3; 4]) -> StrainRates {
    let (b1, b2) = (g.b1(), g.b2());
    let mut membrane = Strain2::default();
    let mut curvature = Strain2::default();
    let (mut gamma23, mut gamma31) = (0.0, 0.0);
    let (mut sum_theta_x, mut sum_theta_y) = (0.0, 0.0);
    for i in 0..4 {
        membrane.e11 += b1[i] * v[i].x;
        membrane.e22 += b2[i] * v[i].y;
        membrane.g12 += b2[i] * v[i].x + b1[i] * v[i].y;
        curvature.e11 += b1[i] * omega[i].y;
        curvature.e22 -= b2[i] * omega[i].x;
        curvature.g12 += b2[i] * omega[i].y - b1[i] * omega[i].x;
        gamma23 += b2[i] * v[i].z;
        gamma31 += b1[i] * v[i].z;
        sum_theta_x += omega[i].x;
        sum_theta_y += omega[i].y;
    }
    StrainRates {
        membrane,
        curvature,
        transverse_shear: [gamma23 - 0.25 * sum_theta_x, gamma31 + 0.25 * sum_theta_y],
    }
}
