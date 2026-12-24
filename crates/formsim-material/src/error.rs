//! The errors of `formsim-material`.

use std::fmt;

use formsim_core::math::Strain2;

use crate::PointState;

/// An error of the material: invalid parameters when a material is built, or a failed update.
/// Each message names the cause and the fix.
///
/// The material does not know the element or the integration point: the element adds both
/// when it reports an update's error (material.md, "Pitfalls").
///
/// Not `#[non_exhaustive]` (the owner's decision of 2026-12-23): the facade's match over the
/// variants stays exhaustive, so a new variant cannot reach a user without a message ID
/// (FS-111).
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum MaterialError {
    /// E or ν breaks E > 0 and 0 <= ν < 0.5, both finite.
    #[error(
        "Young's modulus E = {e} MPa and Poisson's ratio ν = {nu} are not valid: E must be \
         positive and ν at least 0 and below 0.5, both finite; correct the elastic constants"
    )]
    InvalidElastic {
        /// Young's modulus as given, in MPa.
        e: f64,
        /// Poisson's ratio as given.
        nu: f64,
    },

    /// Point `index` of a hardening table breaks `rule` (material.md, "Hardening").
    #[error("{}", invalid_table_message(*.index, *.rule))]
    InvalidTable {
        /// The first point, counted from 0, that breaks a rule. For
        /// [`TableRule::TooFewPoints`], the number of points given.
        index: usize,
        /// The rule it breaks.
        rule: TableRule,
    },

    /// K, ε0 or n breaks K > 0, ε0 > 0 and 0 <= n < 1, all finite.
    #[error(
        "Swift hardening with K = {k} MPa, ε0 = {eps0} and n = {n} is not valid: K and ε0 must \
         be positive and n at least 0 and below 1, all finite; correct the parameters"
    )]
    InvalidSwift {
        /// K as given, in MPa.
        k: f64,
        /// ε0 as given.
        eps0: f64,
        /// n as given.
        n: f64,
    },

    /// A component of the state or of the strain increment is NaN or infinite.
    #[error(
        "the material got a value that is not finite (state {state:?}, strain increment \
         {d_eps:?}): the simulation diverged before this step; reduce the time step, and \
         report it as a bug in FormSim if the model is valid"
    )]
    NotFinite {
        /// The state as given to the update.
        state: PointState,
        /// The strain increment as given to the update.
        d_eps: Strain2,
    },

    /// The plastic corrector did not converge in 50 iterations, the doubling that finds its
    /// bracket included ([`VonMises::update`](crate::VonMises::update), step 3).
    #[error(
        "the return mapping did not converge in 50 iterations (state {state:?}, strain \
         increment {d_eps:?}): reduce the time step, and report it as a bug in FormSim if it \
         persists"
    )]
    NotConverged {
        /// The state as given to the update.
        state: PointState,
        /// The strain increment as given to the update.
        d_eps: Strain2,
    },
}

/// The message of [`MaterialError::InvalidTable`]: for too few points, `index` is the number
/// of points, not a point.
fn invalid_table_message(index: usize, rule: TableRule) -> String {
    match rule {
        TableRule::TooFewPoints => {
            format!("the hardening table has {index} point(s) and needs at least two; add points")
        }
        _ => {
            format!("point {index} of the hardening table breaks a rule: {rule}; correct the table")
        }
    }
}

/// A rule of a hardening table (material.md, "Hardening").
///
/// [`HardeningTable::new`](crate::HardeningTable::new) checks the number of points first,
/// then each point in order against the rules in this order: [`NotFinite`](Self::NotFinite),
/// [`FirstStrainNotZero`](Self::FirstStrainNotZero) (point 0 only),
/// [`StrainNotIncreasing`](Self::StrainNotIncreasing) (from point 1),
/// [`StressNotPositive`](Self::StressNotPositive) (every point), and
/// [`StressDecreasing`](Self::StressDecreasing) (from point 1). It reports the first rule
/// that the first such point breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableRule {
    /// A table needs at least two points.
    TooFewPoints,
    /// The first ε̄p must be 0.
    FirstStrainNotZero,
    /// ε̄p must increase strictly from point to point.
    StrainNotIncreasing,
    /// σy must be positive.
    StressNotPositive,
    /// σy must not decrease from point to point; a flat segment is allowed.
    StressDecreasing,
    /// ε̄p and σy must be finite.
    NotFinite,
}

impl fmt::Display for TableRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::TooFewPoints => "a table needs at least two points",
            Self::FirstStrainNotZero => "the first plastic strain must be 0",
            Self::StrainNotIncreasing => "the plastic strain must increase from point to point",
            Self::StressNotPositive => "the yield stress must be positive",
            Self::StressDecreasing => "the yield stress must not decrease from point to point",
            Self::NotFinite => "the plastic strain and the yield stress must be finite",
        })
    }
}
