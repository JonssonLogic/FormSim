//! Isotropic hardening σy(ε̄p): a table or Swift's law (material.md, "Hardening").

use crate::{MaterialError, TableRule};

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
        if points.len() < 2 {
            return Err(table_error(points.len(), TableRule::TooFewPoints));
        }
        for (index, &(eps_p, sigma_y)) in points.iter().enumerate() {
            let rule = if !eps_p.is_finite() || !sigma_y.is_finite() {
                Some(TableRule::NotFinite)
            } else if index == 0 && eps_p != 0.0 {
                Some(TableRule::FirstStrainNotZero)
            } else if index > 0 && eps_p <= points[index - 1].0 {
                Some(TableRule::StrainNotIncreasing)
            } else if sigma_y <= 0.0 {
                Some(TableRule::StressNotPositive)
            } else if index > 0 && sigma_y < points[index - 1].1 {
                Some(TableRule::StressDecreasing)
            } else {
                None
            };
            if let Some(rule) = rule {
                return Err(table_error(index, rule));
            }
        }
        Ok(Self { points })
    }

    /// The points (ε̄p, σy), as given to [`HardeningTable::new`].
    pub fn points(&self) -> &[(f64, f64)] {
        &self.points
    }

    /// σy and H at `eps_p`, by binary search for the segment.
    fn at(&self, eps_p: f64) -> YieldPoint {
        let points = &self.points;
        let last = points.len() - 1;
        // The number of points at or before ε̄p; NaN is before none, so it uses segment 0.
        let started = points.partition_point(|&(x, _)| x <= eps_p);
        let beyond_table = eps_p > points[last].0;
        if started > last && !beyond_table {
            // Exactly the last point: its own σy, the slope of the last segment.
            let ((x0, y0), (_, y1)) = (points[last - 1], points[last]);
            let slope = (y1 - y0) / (points[last].0 - x0);
            return YieldPoint {
                stress: y1,
                slope,
                beyond_table,
            };
        }
        // Segment k runs from point k to point k + 1; below 0 the first continues, past the
        // last point the last.
        let k = started.saturating_sub(1).min(last - 1);
        let ((x0, y0), (x1, y1)) = (points[k], points[k + 1]);
        let slope = (y1 - y0) / (x1 - x0);
        YieldPoint {
            stress: y0 + slope * (eps_p - x0),
            slope,
            beyond_table,
        }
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
        // Comparisons with NaN are false, so NaN fails here.
        if k.is_finite() && k > 0.0 && eps0.is_finite() && eps0 > 0.0 && (0.0..1.0).contains(&n) {
            Ok(Self { k, eps0, n })
        } else {
            Err(MaterialError::InvalidSwift { k, eps0, n })
        }
    }

    /// σy and H at `eps_p`, evaluated as written.
    fn at(&self, eps_p: f64) -> YieldPoint {
        let base = self.eps0 + eps_p;
        YieldPoint {
            stress: self.k * base.powf(self.n),
            slope: self.n * self.k * base.powf(self.n - 1.0),
            beyond_table: false,
        }
    }
}

/// The error for point `index` of a table that breaks `rule`.
fn table_error(index: usize, rule: TableRule) -> MaterialError {
    MaterialError::InvalidTable { index, rule }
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
        match self {
            Self::Table(table) => table.at(eps_p),
            Self::Swift(swift) => swift.at(eps_p),
        }
    }
}
