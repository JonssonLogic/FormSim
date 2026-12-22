//! Test utilities: a seeded random generator, finite-difference checks of gradients and
//! Jacobians, and a check that a result does not depend on the number of threads.
//!
//! Tests across FormSim draw their random inputs from [`SplitMix64`], so that a failure can be
//! reproduced from its seed (ADR-0005), and check tangents and gradients against central
//! differences with [`check_gradient`] and [`check_jacobian`] (ARCHITECTURE.md, "Testing and
//! validation"). Each crate with parallel code compares its results for 1 to 16 threads bit
//! for bit with [`check_thread_counts`] (ADR-0005, "Determinism").

use nalgebra::DMatrix;

/// SplitMix64 (Steele, Lea & Flood 2014): a seeded generator whose stream never changes.
///
/// Each draw adds the paper's GOLDEN_GAMMA, 0x9E3779B97F4A7C15, to a 64-bit state and mixes
/// the result with David Stafford's Mix13 finaliser (shifts 30, 27 and 31), as JDK 8's
/// `SplittableRandom` and Vigna's `splitmix64.c` do. The paper's own `mix64` (its Figure 16)
/// is MurmurHash3's finaliser instead, which gives another stream; the paper uses Mix13 only
/// in `mixGamma`. FormSim's seeded tests rely on the Mix13 stream (FS-005), so do not change
/// the mix to the paper's. [`next_f64`](Self::next_f64) is the paper's `nextDouble`.
///
/// The stream for a seed is fixed: tests may rely on it, and it does not depend on the
/// platform.
#[derive(Clone, Debug)]
pub struct SplitMix64 {
    state: u64,
}

/// 2⁻⁵³: next_f64 scales a 53-bit integer by it.
const TWO_POW_M53: f64 = 1.0 / 9_007_199_254_740_992.0;

impl SplitMix64 {
    /// The increment of the state, the paper's GOLDEN_GAMMA: the odd integer closest to 2⁶⁴/φ.
    const GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;

    /// A generator that starts from `seed`.
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// The next 64 bits of the stream.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(Self::GAMMA);
        // Stafford's Mix13, the paper's `mix64variant13`.
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// (next_u64() >> 11) as f64 · 2⁻⁵³, in [0, 1).
    pub fn next_f64(&mut self) -> f64 {
        // The top 53 bits convert to f64 exactly, and the scaling by a power of 2 is exact.
        (self.next_u64() >> 11) as f64 * TWO_POW_M53
    }

    /// lo + (hi − lo)·next_f64().
    ///
    /// The result is in [lo, hi]: the product stays below hi − lo, but the sum can round up to
    /// hi.
    pub fn uniform(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next_f64()
    }
}

/// How [`check_gradient`] and [`check_jacobian`] scale the allowed error.
///
/// Both compare each analytic entry a with its finite difference d and allow the error
/// atol + rtol·scale. This sets the scale.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FdScale {
    /// One scale for every entry: the largest |a| or |d| of all entries (FS-005's rule).
    ///
    /// Every entry is then checked to rtol of the largest one, so an entry far smaller than
    /// the largest is hardly checked: a coupling term several orders of magnitude below the
    /// diagonal of a tangent can be wrong, even have the wrong sign, and pass. Check such
    /// tangents with [`Entry`](Self::Entry).
    #[default]
    Global,
    /// Each entry against its own size: allowed = atol + rtol·max(|a|, |d|) of the entry.
    ///
    /// A value that is not finite is left out of max(|a|, |d|), which is 0 when neither value
    /// is finite, so the allowed error stays finite.
    ///
    /// `Entry` needs an atol: the default of 0 suits only `Global`. atol has two roles.
    ///
    /// - **It covers the error of the finite differences.** That error is set by the size of
    ///   the value f_i, not by the entry, so a small entry of a large value carries an error far
    ///   above rtol·|entry|. When f is rounded to about an ulp, the error at entry (i, j) is
    ///   bounded by about ε·|f_i|/h_j, with ε = 2.2e-16 and the step h_j. For
    ///   F(x) = (1e3·x0 + 1e-4·x1·x2, 1e3·x1 − 1e-4·x0², 1e3·x2 + 1e-4·sin x0) at
    ///   x = (0.5, −0.3, 1.2) and the default step, the bound is 7e-8 to 3e-7 at the entries of
    ///   about 1e-4, and the errors that occur there are up to 1.2e-8, where rtol 1e-6 alone
    ///   allows 1e-10 (FS-017). When f comes from an iterative solve, such as a return mapping,
    ///   f_i is only as accurate as the solver's tolerance δ_i, and the error of the finite
    ///   difference is up to about δ_i/h_j.
    /// - **It is the floor of the check.** An entry smaller than about atol/2 passes even with
    ///   the wrong sign. In the example, atol 1e-6 covers the errors and still rejects an entry
    ///   of 1.2e-4 with the wrong sign.
    ///
    /// With atol 0, an entry whose derivative is 0 passes only when its finite difference is
    /// exactly 0.
    Entry,
}

/// Options of [`check_gradient`] and [`check_jacobian`].
///
/// Default: rel_step 1e-6, rtol 1e-6, atol 0, scale [`FdScale::Global`].
#[derive(Clone, Copy, Debug)]
pub struct FdOptions {
    /// The relative step: variable j is perturbed by ±rel_step · max(|x_j|, 1).
    pub rel_step: f64,
    /// The relative tolerance, a fraction of the scale: the largest entry of all, or the
    /// entry's own size ([`FdScale`]).
    pub rtol: f64,
    /// The absolute tolerance. Its default of 0 suits [`FdScale::Global`]. [`FdScale::Entry`]
    /// needs an atol above the error of the finite differences, or it fails correct entries
    /// that are small next to the values of f.
    pub atol: f64,
    /// The scale that rtol is a fraction of. With [`FdScale::Entry`], set
    /// [`atol`](Self::atol) as well.
    pub scale: FdScale,
}

impl Default for FdOptions {
    fn default() -> Self {
        Self {
            rel_step: 1e-6,
            rtol: 1e-6,
            atol: 0.0,
            scale: FdScale::Global,
        }
    }
}

/// Calls `visit(j, f(x + h_j·e_j), f(x − h_j·e_j), step)` for every variable j, where
/// h_j = rel_step · max(|x_j|, 1) and `step` is the distance between the two points as stored,
/// (x_j + h_j) − (x_j − h_j). Dividing by it rather than by 2h_j removes the rounding of
/// x_j ± h_j from the result.
fn central_differences<T>(
    f: impl Fn(&[f64]) -> T,
    x: &[f64],
    rel_step: f64,
    mut visit: impl FnMut(usize, T, T, f64),
) {
    let mut point = x.to_vec();
    for (j, &x_j) in x.iter().enumerate() {
        let h = rel_step * x_j.abs().max(1.0);
        let (above, below) = (x_j + h, x_j - h);
        point[j] = above;
        let f_above = f(&point);
        point[j] = below;
        let f_below = f(&point);
        point[j] = x_j;
        visit(j, f_above, f_below, above - below);
    }
}

/// Central differences with the step h_j = rel_step · max(|x_j|, 1).
///
/// Entry j is (f(x + h_j·e_j) − f(x − h_j·e_j)) / ((x_j + h_j) − (x_j − h_j)): the divisor is
/// the distance between the two points as stored, which is 2h_j up to the rounding of
/// x_j ± h_j. The step grows with |x_j|, so that the difference of f stays well above its
/// rounding for large coordinates, and has the floor rel_step for |x_j| < 1, so that it is
/// never 0.
pub fn fd_gradient(f: impl Fn(&[f64]) -> f64, x: &[f64], rel_step: f64) -> Vec<f64> {
    let mut gradient = vec![0.0; x.len()];
    central_differences(f, x, rel_step, |j, above, below, step| {
        gradient[j] = (above - below) / step;
    });
    gradient
}

/// J[(i, j)] = ∂f_i/∂x_j by central differences, with the same step rule.
///
/// The number of rows is the length of f's value. With no variables, f is evaluated once at
/// `x` to find it, and the result has no columns.
///
/// # Panics
///
/// If f returns values of different lengths.
pub fn fd_jacobian(f: impl Fn(&[f64]) -> Vec<f64>, x: &[f64], rel_step: f64) -> DMatrix<f64> {
    if x.is_empty() {
        return DMatrix::zeros(f(x).len(), 0);
    }
    let mut jacobian = DMatrix::zeros(0, x.len());
    central_differences(f, x, rel_step, |j, above, below, step| {
        assert_eq!(
            above.len(),
            below.len(),
            "fd_jacobian: f returned values of different lengths"
        );
        if j == 0 {
            jacobian = DMatrix::zeros(above.len(), x.len());
        }
        assert_eq!(
            above.len(),
            jacobian.nrows(),
            "fd_jacobian: f returned values of different lengths"
        );
        for (i, (a, b)) in above.iter().zip(&below).enumerate() {
            jacobian[(i, j)] = (a - b) / step;
        }
    });
    jacobian
}

/// Passes when |a − d| <= atol + rtol·scale for every entry, where a is the analytic
/// and d the finite-difference value. The scale is the largest |a| or |d| of all entries under
/// [`FdScale::Global`], the default, and max(|a|, |d|) of the entry itself under
/// [`FdScale::Entry`].
///
/// The finite differences are those of [`fd_gradient`] with `options.rel_step`. An entry where
/// a or d is not finite never passes, and the scale leaves out every value that is not finite
/// (the finite value of such an entry still counts).
///
/// # Errors
///
/// [`FdMismatch`] for the worst entry when an entry does not pass; `row` is 0. The worst entry
/// is the one with the largest error under `Global`, and the one with the largest
/// error/allowed under `Entry`. A NaN error, and under `Entry` an allowed error of 0, count as
/// infinite, and of equal ranks the first is reported.
///
/// # Panics
///
/// If `gradient` and `x` differ in length.
pub fn check_gradient(
    f: impl Fn(&[f64]) -> f64,
    gradient: &[f64],
    x: &[f64],
    options: FdOptions,
) -> Result<(), FdMismatch> {
    assert_eq!(
        gradient.len(),
        x.len(),
        "check_gradient: the gradient has {} entries but x has {}",
        gradient.len(),
        x.len()
    );
    let finite_difference = fd_gradient(f, x, options.rel_step);
    compare(
        gradient
            .iter()
            .zip(&finite_difference)
            .enumerate()
            .map(|(col, (&a, &d))| (0, col, a, d)),
        options,
    )
}

/// [`check_gradient`] for a Jacobian: the same test for every entry, with the finite
/// differences of [`fd_jacobian`]. Under [`FdScale::Global`] the scale is taken over the whole
/// matrix.
///
/// # Errors
///
/// [`FdMismatch`] for the worst entry, as for [`check_gradient`]; of equal ranks, the first in
/// row-major order is reported.
///
/// # Panics
///
/// If `jacobian` does not have one column per variable and one row per value of f, or if f
/// returns values of different lengths (as in [`fd_jacobian`]).
pub fn check_jacobian(
    f: impl Fn(&[f64]) -> Vec<f64>,
    jacobian: &DMatrix<f64>,
    x: &[f64],
    options: FdOptions,
) -> Result<(), FdMismatch> {
    let finite_difference = fd_jacobian(f, x, options.rel_step);
    assert_eq!(
        jacobian.shape(),
        finite_difference.shape(),
        "check_jacobian: the Jacobian is {:?} but f and x need {:?}",
        jacobian.shape(),
        finite_difference.shape()
    );
    let (rows, cols) = jacobian.shape();
    compare(
        (0..rows)
            .flat_map(|row| (0..cols).map(move |col| (row, col)))
            .map(|(row, col)| {
                (
                    row,
                    col,
                    jacobian[(row, col)],
                    finite_difference[(row, col)],
                )
            }),
        options,
    )
}

/// Compares (row, col, analytic, finite difference) entries by the rule of [`check_gradient`].
fn compare(
    entries: impl Iterator<Item = (usize, usize, f64, f64)> + Clone,
    options: FdOptions,
) -> Result<(), FdMismatch> {
    // Under Global, one allowed error for every entry.
    let global_allowed = match options.scale {
        FdScale::Global => {
            let scale = largest_finite_magnitude(entries.clone().flat_map(|(_, _, a, d)| [a, d]));
            Some(options.atol + options.rtol * scale)
        }
        FdScale::Entry => None,
    };

    let mut worst: Option<(f64, FdMismatch)> = None;
    for (row, col, analytic, finite_difference) in entries {
        let error = (analytic - finite_difference).abs();
        let allowed = global_allowed.unwrap_or_else(|| {
            options.atol + options.rtol * largest_finite_magnitude([analytic, finite_difference])
        });
        let passes = analytic.is_finite() && finite_difference.is_finite() && error <= allowed;
        if passes {
            continue;
        }
        // Of equal ranks, the first entry is kept.
        let entry_rank = rank(options.scale, error, allowed);
        if worst
            .as_ref()
            .is_some_and(|(worst_rank, _)| entry_rank <= *worst_rank)
        {
            continue;
        }
        let mismatch = FdMismatch {
            row,
            col,
            analytic,
            finite_difference,
            error,
            allowed,
        };
        worst = Some((entry_rank, mismatch));
    }
    worst.map_or(Ok(()), |(_, mismatch)| Err(mismatch))
}

/// The largest |value| of the finite values; 0 when none is finite.
fn largest_finite_magnitude(values: impl IntoIterator<Item = f64>) -> f64 {
    values
        .into_iter()
        .filter(|value| value.is_finite())
        .fold(0.0_f64, |largest, value| largest.max(value.abs()))
}

/// How bad a failing entry is: its error under Global, its error/allowed under Entry. A NaN
/// error, and under Entry an allowed error of 0, rank as infinite: above every finite rank and
/// equal to an infinite one.
fn rank(scale: FdScale, error: f64, allowed: f64) -> f64 {
    let rank = match scale {
        FdScale::Global => error,
        FdScale::Entry if allowed == 0.0 => f64::INFINITY,
        FdScale::Entry => error / allowed,
    };
    if rank.is_nan() { f64::INFINITY } else { rank }
}

/// The worst entry of a failed check: the one with the largest error under
/// [`FdScale::Global`], the one with the largest error/allowed under [`FdScale::Entry`]. `row`
/// is 0 for a gradient.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
#[error(
    "entry ({row}, {col}): analytic {analytic:e}, finite difference {finite_difference:e}, \
     error {error:e}, allowed {allowed:e}"
)]
pub struct FdMismatch {
    /// The row of the entry; 0 for a gradient.
    pub row: usize,
    /// The column of the entry: the variable.
    pub col: usize,
    /// The analytic value.
    pub analytic: f64,
    /// The finite-difference value.
    pub finite_difference: f64,
    /// |analytic − finite_difference|.
    pub error: f64,
    /// The allowed error of this entry, atol + rtol·scale: the same for every entry under
    /// [`FdScale::Global`], and with the entry's own scale, max(|a|, |d|), under
    /// [`FdScale::Entry`].
    pub allowed: f64,
}

/// The thread counts of the determinism tests: ADR-0005's 1 and 16, and 2, 3 and 7.
pub const THREAD_COUNTS: [usize; 5] = [1, 2, 3, 7, 16];

// check_thread_counts takes the first run as the 1-thread reference.
const _: () = assert!(THREAD_COUNTS[0] == 1);

/// Runs `f` once in a new rayon pool of each size in THREAD_COUNTS, in that order, and
/// compares each result with the 1-thread result bit for bit (f64::to_bits). Returns the
/// 1-thread result.
///
/// The helper for the determinism test that ADR-0005 asks of every crate with parallel code.
/// The comparison is of bits, not values: −0.0 differs from +0.0, and a NaN equals a NaN only
/// when their bits are equal. Each pool is built for the call and `f` runs in it through
/// `install`, never in the global pool, so tests that run at the same time in one process
/// cannot change each other's pools. An empty result passes.
///
/// Only the rayon pool that runs `f` changes from one run to the next, so `f` must compute its
/// result afresh in each call and do its parallel work in that pool. The check passes without
/// testing:
///
/// - a result that `f` caches in its first call, in a `OnceLock` for example;
/// - work that `f` divides by `std::thread::available_parallelism` instead of by the pool;
/// - work in a pool that `f` builds itself, or on threads that `f` starts itself.
///
/// ```
/// use formsim_core::par::ordered_sum;
/// use formsim_core::testing::check_thread_counts;
///
/// let values: Vec<f64> = (1..=10_000).map(|i| 1.0 / f64::from(i)).collect();
/// let sum = check_thread_counts(|| vec![ordered_sum(values.len(), |i| values[i])])
///     .expect("ordered_sum gives the same bits for every number of threads");
/// assert_eq!(sum.len(), 1);
/// ```
///
/// # Errors
///
/// The first difference found, as a [`ThreadMismatch`]: in the first pool of THREAD_COUNTS
/// whose result differs, its length if that differs, or else its first value that differs.
/// The pools after it are not run.
///
/// # Panics
///
/// If a pool cannot be built. A panic in `f` propagates.
pub fn check_thread_counts(f: impl Fn() -> Vec<f64> + Sync) -> Result<Vec<f64>, ThreadMismatch> {
    let run = |threads: usize| {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap_or_else(|error| {
                panic!(
                    "check_thread_counts: cannot build a rayon pool of {threads} threads: {error}"
                )
            })
            .install(&f)
    };
    let reference = run(THREAD_COUNTS[0]);
    for threads in THREAD_COUNTS.into_iter().skip(1) {
        if let Some(mismatch) = first_difference(threads, &reference, &run(threads)) {
            return Err(mismatch);
        }
    }
    Ok(reference)
}

/// The first difference of `found`, the result with `threads` threads, from `expected`, the
/// 1-thread result: a length that differs, or else the first value whose bits differ.
fn first_difference(threads: usize, expected: &[f64], found: &[f64]) -> Option<ThreadMismatch> {
    if expected.len() != found.len() {
        return Some(ThreadMismatch::Length {
            threads,
            expected: expected.len(),
            found: found.len(),
        });
    }
    let index = expected
        .iter()
        .zip(found)
        .position(|(e, f)| e.to_bits() != f.to_bits())?;
    Some(ThreadMismatch::Value {
        threads,
        index,
        expected: expected[index],
        found: found[index],
    })
}

/// How a result of [`check_thread_counts`] differs from the 1-thread result.
///
/// The derived `PartialEq` compares `expected` and `found` by value: +0.0 equals −0.0, and a
/// NaN is not equal to itself. A test that checks a `Value` mismatch's bits compares
/// `expected.to_bits()` and `found.to_bits()`.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum ThreadMismatch {
    /// The result with `threads` threads has another length than the 1-thread result.
    #[error(
        "{threads} threads give {found} values where 1 thread gives {expected}: the result \
         depends on the number of threads (ADR-0005)"
    )]
    Length {
        /// The number of threads of the pool.
        threads: usize,
        /// The length of the 1-thread result.
        expected: usize,
        /// The length of the result with `threads` threads.
        found: usize,
    },
    /// The first index whose bits differ from the 1-thread result.
    #[error(
        "{threads} threads give value {index} = {found:e} (bits {found_bits:#018x}) where \
         1 thread gives {expected:e} (bits {expected_bits:#018x}): sum in a fixed order, with \
         formsim_core::par (ADR-0005)",
        found_bits = .found.to_bits(),
        expected_bits = .expected.to_bits()
    )]
    Value {
        /// The number of threads of the pool.
        threads: usize,
        /// The index of the value.
        index: usize,
        /// The value with 1 thread.
        expected: f64,
        /// The value with `threads` threads.
        found: f64,
    },
}
