//! Isotropic hardening σy(ε̄p): a table or Swift's law (material.md, "Hardening").

use crate::MaterialError;

/// A hardening curve as a table of points (ε̄p, σy), with σy in MPa.
///
/// Valid by construction: [`HardeningTable::new`] accepts only tables that keep the rules of
/// material.md, "Hardening". Between points σy is linear; past the last point the last segment
/// continues ([`Hardening::at`]).
#[derive(Clone, Debug, PartialEq)]
pub struct HardeningTable {
    /// The points (ε̄p, σy), as given.
    points: Vec<(f64, f64)>,
}

impl HardeningTable {
    /// A table of the points (ε̄p, σy) in order.
    ///
    /// # Errors
    ///
    /// [`MaterialError::InvalidTable`], naming the first point that breaks a rule and the rule,
    /// checked in the order [`TableRule`](crate::TableRule) describes:
    ///
    /// - at least two points, or `TooFewPoints` with the number of points as the index;
    /// - each ε̄p and σy finite (`NotFinite`);
    /// - ε̄p₀ = 0 (`FirstStrainNotZero`);
    /// - ε̄p strictly increasing (`StrainNotIncreasing`);
    /// - σy > 0 (`StressNotPositive`);
    /// - σy non-decreasing (`StressDecreasing`); a flat segment is allowed.
    pub fn new(points: Vec<(f64, f64)>) -> Result<Self, MaterialError> {
        todo!("FS-104: validate the {} points", points.len())
    }

    /// The points (ε̄p, σy), as given to [`HardeningTable::new`].
    pub fn points(&self) -> &[(f64, f64)] {
        todo!("FS-104")
    }
}

/// Swift's law σy = K (ε0 + ε̄p)ⁿ, with K in MPa (Swift 1952).
///
/// Valid by construction: [`Swift::new`] accepts only K > 0, ε0 > 0 and 0 <= n < 1, all
/// finite. ε0 > 0 keeps σy(0) positive and the slope at ε̄p = 0 finite.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Swift {
    /// K in MPa.
    k: f64,
    /// ε0.
    eps0: f64,
    /// n.
    n: f64,
}

impl Swift {
    /// Swift's law with K = `k` (MPa), ε0 = `eps0` and n = `n`.
    ///
    /// # Errors
    ///
    /// [`MaterialError::InvalidSwift`] with the values as given, unless K > 0, ε0 > 0 and
    /// 0 <= n < 1, all finite.
    pub fn new(k: f64, eps0: f64, n: f64) -> Result<Self, MaterialError> {
        todo!("FS-104: validate and store K, ε0 and n ({k}, {eps0}, {n})")
    }
}

/// An isotropic hardening law.
#[derive(Clone, Debug, PartialEq)]
pub enum Hardening {
    /// A table of points, linear between them.
    Table(HardeningTable),
    /// Swift's law.
    Swift(Swift),
}

/// The yield stress and its slope at one ε̄p.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct YieldPoint {
    /// σy in MPa.
    pub stress: f64,
    /// H = dσy/dε̄p in MPa.
    pub slope: f64,
    /// ε̄p lies past the last point of a table. Always false for Swift's law, and false at the
    /// last point itself.
    pub beyond_table: bool,
}

impl Hardening {
    /// σy and H at `eps_p` = ε̄p, which the return mapping evaluates in every iteration.
    ///
    /// - **Table:** on segment k, from point k to point k + 1, σy = σyₖ + Hₖ (ε̄p − ε̄pₖ) with
    ///   Hₖ = (σyₖ₊₁ − σyₖ)/(ε̄pₖ₊₁ − ε̄pₖ). At a point, σy is the point's own σy exactly and the
    ///   slope is that of the segment that starts there. Past the last point the last segment
    ///   continues, with `beyond_table` true; at the last point itself, σy is its σy, the slope
    ///   that of the last segment and `beyond_table` false. Find the segment by binary search
    ///   (`partition_point`), not by a linear scan.
    /// - **Swift:** σy = K (ε0 + ε̄p)ⁿ and H = nK (ε0 + ε̄p)ⁿ⁻¹.
    ///
    /// Never panics. A valid state has ε̄p >= 0; below 0, which only a caller's error gives, a
    /// table continues its first segment (so a lookup that subtracts 1 from an index must
    /// saturate at 0), and Swift's law is evaluated as written: when ε0 + ε̄p < 0, σy is NaN
    /// for n > 0 and K for n = 0.
    ///
    /// M1 continues a table's last segment beyond it; FS-204 (M2) defines the general rule.
    /// The caller writes the warning to the log (material.md, "Hardening").
    pub fn at(&self, eps_p: f64) -> YieldPoint {
        todo!("FS-104: σy and H at ε̄p = {eps_p}")
    }
}
