//! Gauss–Legendre points and weights through the thickness (shell.md, "Through-thickness
//! integration").

use std::f64::consts::PI;

/// The most integration points through the thickness: NIP is 3 to 9 in M1.
pub const MAX_NIP: usize = 9;

/// A Gauss–Legendre rule on (−1, 1): n points ζk in ascending order and their weights wk,
/// with Σ wk = 2. It integrates polynomials up to degree 2n − 1 exactly.
///
/// The points are the roots of the Legendre polynomial Pn, found by Newton's method, not
/// taken from a table (shell.md, "Through-thickness integration"). The rule is symmetric
/// exactly: ζk = −ζn−1−k and wk = wn−1−k, and the middle point of an odd rule is +0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GaussRule {
    /// The number of points, 1 to [`MAX_NIP`].
    n: usize,
    /// ζk in ascending order; the entries from n on are 0.
    points: [f64; MAX_NIP],
    /// wk; the entries from n on are 0.
    weights: [f64; MAX_NIP],
}

/// Newton steps per root at most; from the starting values below, 3 to 5 are enough for
/// NIP 3 to 9.
const MAX_NEWTON_STEPS: usize = 100;

/// A Newton step this small has reached the root to the precision of f64: quadratic
/// convergence puts the next iterate within about 10⁻³⁰ of it, so only the rounding of Pn
/// remains, about 10⁻¹⁷.
const NEWTON_STEP_TOLERANCE: f64 = 1e-15;

impl GaussRule {
    /// The n-point rule, 1 <= n <= [`MAX_NIP`]; [`ShellParams::new`](crate::ShellParams::new)
    /// checks n.
    ///
    /// The positive roots come from Newton's method on Pn, started at
    /// cos(π(i + 3/4)/(n + 1/2)) for the i-th largest (Press et al. 2007, §4.6.1); the negative
    /// roots are their mirror images, and an odd rule has the root 0. The weights are
    /// wk = 2 / ((1 − ζk²) Pn′(ζk)²).
    pub(crate) fn new(n: usize) -> Self {
        debug_assert!((1..=MAX_NIP).contains(&n), "a rule of 1 to 9 points");
        let mut points = [0.0; MAX_NIP];
        let mut weights = [0.0; MAX_NIP];
        for i in 0..n / 2 {
            let mut x = (PI * (i as f64 + 0.75) / (n as f64 + 0.5)).cos();
            for _ in 0..MAX_NEWTON_STEPS {
                let (p, dp) = legendre(n, x);
                let dx = p / dp;
                x -= dx;
                if dx.abs() <= NEWTON_STEP_TOLERANCE {
                    break;
                }
            }
            let (_, dp) = legendre(n, x);
            let weight = 2.0 / ((1.0 - x * x) * dp * dp);
            points[n - 1 - i] = x;
            points[i] = -x;
            weights[n - 1 - i] = weight;
            weights[i] = weight;
        }
        if n % 2 == 1 {
            // Pn is odd for odd n, so 0 is a root; Pn′(0) = n Pn−1(0).
            let (_, dp) = legendre(n, 0.0);
            points[n / 2] = 0.0;
            weights[n / 2] = 2.0 / (dp * dp);
        }
        Self { n, points, weights }
    }

    /// The number of points.
    pub fn len(&self) -> usize {
        self.n
    }

    /// Always false: a rule has at least one point.
    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    /// The points ζk in (−1, 1), in ascending order.
    pub fn points(&self) -> &[f64] {
        &self.points[..self.n]
    }

    /// The weights wk, in the order of the points.
    pub fn weights(&self) -> &[f64] {
        &self.weights[..self.n]
    }
}

/// Pn(x) and Pn′(x) for n >= 1, from the three-term recurrence
/// k Pk = (2k − 1) x Pk−1 − (k − 1) Pk−2 and Pn′ = n (x Pn − Pn−1)/(x² − 1), for |x| < 1.
fn legendre(n: usize, x: f64) -> (f64, f64) {
    let (mut previous, mut p) = (1.0, x);
    for k in 2..=n {
        let k = k as f64;
        let next = ((2.0 * k - 1.0) * x * p - (k - 1.0) * previous) / k;
        previous = p;
        p = next;
    }
    let dp = n as f64 * (x * p - previous) / (x * x - 1.0);
    (p, dp)
}
