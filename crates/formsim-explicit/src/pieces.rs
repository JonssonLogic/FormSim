//! The pieces of the time loop, as functions over flat arrays (explicit.md, "Central
//! differences" and "Energies"): the central-difference updates of steps 2, 4, 8 and 9, and
//! the energy increments of step 10. The time loop is built from them, and a test can drive
//! them with one degree of freedom (`f64`) or one node (`Vec3`).
//!
//! Each update writes only its own entry of the output, so it runs in parallel over the
//! entries; each sum is an ordered sum (`formsim_core::par::ordered_sum`). Every result is
//! bit-identical for any number of threads (ADR-0005).

use formsim_core::math::Vec3;
use formsim_core::par::ordered_sum;
use rayon::prelude::*;

/// Entries per rayon task in the updates at least: a shorter slice is updated on the calling
/// thread, where waking the pool would cost more than the work.
const MIN_TASK_LEN: usize = 4096;

/// A quantity at a node that the pieces work on: one degree of freedom (`f64`), or a node's
/// three translations or three rotations (`Vec3`). Sealed: implemented for these two only.
pub trait Dof: Copy + Send + Sync + sealed::Sealed {
    /// Zero.
    fn zero() -> Self;
    /// self + other.
    fn plus(self, other: Self) -> Self;
    /// self − other.
    fn minus(self, other: Self) -> Self;
    /// factor·self.
    fn scaled(self, factor: f64) -> Self;
    /// self / divisor.
    fn divided_by(self, divisor: f64) -> Self;
    /// The dot product with `other`.
    fn dot_with(self, other: Self) -> f64;
    /// Whether every component is finite.
    fn all_finite(self) -> bool;
}

mod sealed {
    pub trait Sealed {}
    impl Sealed for f64 {}
    impl Sealed for formsim_core::math::Vec3 {}
}

impl Dof for f64 {
    fn zero() -> Self {
        0.0
    }
    fn plus(self, other: Self) -> Self {
        self + other
    }
    fn minus(self, other: Self) -> Self {
        self - other
    }
    fn scaled(self, factor: f64) -> Self {
        factor * self
    }
    fn divided_by(self, divisor: f64) -> Self {
        self / divisor
    }
    fn dot_with(self, other: Self) -> f64 {
        self * other
    }
    fn all_finite(self) -> bool {
        self.is_finite()
    }
}

impl Dof for Vec3 {
    fn zero() -> Self {
        Vec3::zeros()
    }
    fn plus(self, other: Self) -> Self {
        self + other
    }
    fn minus(self, other: Self) -> Self {
        self - other
    }
    fn scaled(self, factor: f64) -> Self {
        self * factor
    }
    fn divided_by(self, divisor: f64) -> Self {
        self / divisor
    }
    fn dot_with(self, other: Self) -> f64 {
        self.dot(&other)
    }
    fn all_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }
}

/// Panics, naming `who`, if the lengths are not all equal.
fn check_lengths(who: &str, lengths: &[usize]) {
    assert!(
        lengths.windows(2).all(|pair| pair[0] == pair[1]),
        "{who}: the slices differ in length: {lengths:?}"
    );
}

/// Steps 2 and 9 of explicit.md, "Central differences": out = v + (Δt/2)·a, entry by entry.
/// Step 2 gives vn+1/2 from vn and an, step 9 vn+1 from vn+1/2 and an+1, both with the step
/// Δt = Δtn+1/2.
///
/// # Panics
///
/// Before the loop, if the slices differ in length.
pub fn half_step<T: Dof>(velocity: &[T], acceleration: &[T], dt: f64, out: &mut [T]) {
    check_lengths(
        "half_step",
        &[velocity.len(), acceleration.len(), out.len()],
    );
    let half = 0.5 * dt;
    out.par_iter_mut()
        .zip(velocity.par_iter())
        .zip(acceleration.par_iter())
        .with_min_len(MIN_TASK_LEN)
        .for_each(|((out, &v), &a)| *out = v.plus(a.scaled(half)));
}

/// Step 4: out = x + Δt·v, entry by entry: xn+1 from xn and vn+1/2.
///
/// # Panics
///
/// Before the loop, if the slices differ in length.
pub fn advance<T: Dof>(position: &[T], velocity: &[T], dt: f64, out: &mut [T]) {
    check_lengths("advance", &[position.len(), velocity.len(), out.len()]);
    out.par_iter_mut()
        .zip(position.par_iter())
        .zip(velocity.par_iter())
        .with_min_len(MIN_TASK_LEN)
        .for_each(|((out, &x), &v)| *out = x.plus(v.scaled(dt)));
}

/// Step 8: out = (fext − fint)/m, entry by entry, with fext = `external` (in M1 the contact
/// forces) or zero where it is None (the moments, which no external load has in M1), fint =
/// `internal` and m = `mass` (the lumped mass, or the rotary inertia). It does not zero fixed
/// degrees of freedom, and it does not check the result: see [`first_non_finite`].
///
/// # Panics
///
/// Before the loop, if the slices differ in length.
pub fn accelerations<T: Dof>(internal: &[T], external: Option<&[T]>, mass: &[f64], out: &mut [T]) {
    let external_len = external.map_or(internal.len(), <[T]>::len);
    check_lengths(
        "accelerations",
        &[internal.len(), external_len, mass.len(), out.len()],
    );
    out.par_iter_mut()
        .zip(internal.par_iter())
        .zip(mass.par_iter())
        .enumerate()
        .with_min_len(MIN_TASK_LEN)
        .for_each(|(i, ((out, &f_int), &m))| {
            let f_ext = external.map_or(T::zero(), |external| external[i]);
            *out = f_ext.minus(f_int).divided_by(m);
        });
}

/// The first entry with a component that is not finite, for the failure check of step 8:
/// the lowest index, whatever the number of threads.
pub fn first_non_finite<T: Dof>(values: &[T]) -> Option<usize> {
    values
        .par_iter()
        .with_min_len(MIN_TASK_LEN)
        .position_first(|value| !value.all_finite())
}

/// Ekin = ½ Σ m v·v over the entries (explicit.md, "Energies"), with the whole-step
/// velocities: the masses with the velocities, or the rotary inertias with the angular
/// velocities. An ordered sum.
///
/// # Panics
///
/// If the slices differ in length.
pub fn kinetic_energy<T: Dof>(mass: &[f64], velocity: &[T]) -> f64 {
    check_lengths("kinetic_energy", &[mass.len(), velocity.len()]);
    0.5 * ordered_sum(mass.len(), |i| mass[i] * velocity[i].dot_with(velocity[i]))
}

/// The work of nodal forces over one step by the trapezoidal rule (explicit.md, "Energies"):
/// ½ Σ (fn + fn+1)·Δu with the increments Δu = Δt vn+1/2, where `before` holds fn, `after`
/// fn+1 and `velocity` vn+1/2. ΔWint takes the internal forces and moments with the
/// velocities and angular velocities, ΔWc the contact forces. An ordered sum.
///
/// # Panics
///
/// If the slices differ in length.
pub fn work_increment<T: Dof>(before: &[T], after: &[T], velocity: &[T], dt: f64) -> f64 {
    check_lengths(
        "work_increment",
        &[before.len(), after.len(), velocity.len()],
    );
    0.5 * ordered_sum(before.len(), |i| {
        before[i].plus(after[i]).dot_with(velocity[i].scaled(dt))
    })
}

/// The work of one tool over one step (explicit.md, "Energies"):
/// ½ (FTn + FTn+1)·a ΔsT, where `before` and `after` are the total forces the tool exerts on
/// the blank at tn and tn+1, `axis` its axis a and `stroke_increment` ΔsT = sT(tn+1) − sT(tn).
pub fn tool_work_increment(before: Vec3, after: Vec3, axis: Vec3, stroke_increment: f64) -> f64 {
    0.5 * (before + after).dot(&(axis * stroke_increment))
}
