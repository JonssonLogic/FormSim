//! The per-element parameters: the through-thickness rule and the hourglass coefficients.

use crate::{ElementError, GaussRule, MAX_NIP};

/// The shear correction factor κ = 5/6 of the transverse shear (shell.md, "Nodal forces"). It
/// enters the nodal forces and the w-mode hourglass constant, never the stored σ23 and σ31
/// and never the material.
pub const SHEAR_CORRECTION: f64 = 5.0 / 6.0;

/// The parameters of the one-point shell: NIP, the number of Gauss–Legendre points through
/// the thickness (3 to 9), and the hourglass coefficients rm, rb and rw of the membrane,
/// bending and w modes (shell.md, "Hourglass control").
///
/// Valid by construction: [`ShellParams::new`] accepts NIP 3 to 9 and coefficients that are
/// finite and not negative. It computes the Gauss–Legendre rule once, so the mesh pass reads
/// it from here.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShellParams {
    /// The through-thickness rule with NIP points.
    rule: GaussRule,
    /// rm, the membrane coefficient.
    rm: f64,
    /// rb, the bending coefficient.
    rb: f64,
    /// rw, the w-mode coefficient.
    rw: f64,
}

/// The smallest NIP of M1 (shell.md, "Through-thickness integration").
const MIN_NIP: usize = 3;

impl ShellParams {
    /// Parameters with `nip` points through the thickness and the hourglass coefficients
    /// `rm`, `rb` and `rw`. Belytschko, Lin and Tsay (1984) give 0.01 to 0.05 for the
    /// coefficients; 0 switches a mode's control off.
    ///
    /// # Errors
    ///
    /// - [`ElementError::InvalidNip`] for a NIP outside 3 to 9, checked first.
    /// - [`ElementError::InvalidHourglassCoefficient`] for the first of rm, rb and rw, in
    ///   that order, that is negative or not finite, with its value as given.
    pub fn new(nip: usize, rm: f64, rb: f64, rw: f64) -> Result<Self, ElementError> {
        if !(MIN_NIP..=MAX_NIP).contains(&nip) {
            return Err(ElementError::InvalidNip { nip });
        }
        for (name, value) in [("rm", rm), ("rb", rb), ("rw", rw)] {
            // NaN fails `>=`, and an infinity fails `is_finite`.
            if !(value.is_finite() && value >= 0.0) {
                return Err(ElementError::InvalidHourglassCoefficient { name, value });
            }
        }
        Ok(Self {
            rule: GaussRule::new(nip),
            rm,
            rb,
            rw,
        })
    }

    /// NIP, the number of integration points through the thickness.
    pub fn nip(&self) -> usize {
        self.rule.len()
    }

    /// The Gauss–Legendre rule through the thickness, with NIP points.
    pub fn rule(&self) -> &GaussRule {
        &self.rule
    }

    /// rm, the membrane hourglass coefficient.
    pub fn rm(&self) -> f64 {
        self.rm
    }

    /// rb, the bending hourglass coefficient.
    pub fn rb(&self) -> f64 {
        self.rb
    }

    /// rw, the w-mode hourglass coefficient.
    pub fn rw(&self) -> f64 {
        self.rw
    }
}
