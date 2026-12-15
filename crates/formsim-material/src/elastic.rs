//! Isotropic plane-stress elasticity (material.md, "Elasticity").

use formsim_core::math::{Strain2, Stress2};

use crate::MaterialError;

/// Isotropic elasticity in plane stress: Young's modulus E (MPa) and Poisson's ratio ν.
///
/// Valid by construction: [`Elastic::new`] accepts only E > 0 and 0 <= ν < 0.5, both finite.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Elastic {
    /// E in MPa.
    e: f64,
    /// ν.
    nu: f64,
}

impl Elastic {
    /// Elasticity with Young's modulus `e` (MPa) and Poisson's ratio `nu`.
    ///
    /// # Errors
    ///
    /// [`MaterialError::InvalidElastic`] with the values as given, unless E > 0 and
    /// 0 <= ν < 0.5, both finite.
    pub fn new(e: f64, nu: f64) -> Result<Self, MaterialError> {
        // Comparisons with NaN are false, so NaN fails here; an infinite E passes `e > 0.0`
        // and is caught by `is_finite`.
        if e.is_finite() && e > 0.0 && nu.is_finite() && (0.0..0.5).contains(&nu) {
            Ok(Self { e, nu })
        } else {
            Err(MaterialError::InvalidElastic { e, nu })
        }
    }

    /// E in MPa, as given to [`Elastic::new`].
    pub fn youngs_modulus(&self) -> f64 {
        self.e
    }

    /// ν, as given to [`Elastic::new`].
    pub fn poisson_ratio(&self) -> f64 {
        self.nu
    }

    /// The shear modulus G = E / (2(1 + ν)), in MPa.
    pub fn shear_modulus(&self) -> f64 {
        self.e / (2.0 * (1.0 + self.nu))
    }

    /// The stress increment C Δε of the strain increment `d_eps` (material.md, "Elasticity"):
    ///
    /// ```text
    /// Δσ11 = E/(1 − ν²) · (Δε11 + ν Δε22)
    /// Δσ22 = E/(1 − ν²) · (ν Δε11 + Δε22)
    /// Δσ12 = G Δγ12
    /// ```
    ///
    /// `d_eps.g12` is the engineering shear Δγ12, so the shear entry is G, not 2G.
    pub fn stress_increment(&self, d_eps: &Strain2) -> Stress2 {
        let c = self.e / (1.0 - self.nu * self.nu);
        Stress2 {
            s11: c * (d_eps.e11 + self.nu * d_eps.e22),
            s22: c * (self.nu * d_eps.e11 + d_eps.e22),
            s12: self.shear_modulus() * d_eps.g12,
        }
    }
}
