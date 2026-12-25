//! Tool motion: the stroke with half-cosine ramps, and fixed or prescribed tools (explicit.md,
//! "Tool motion"; ADR-0004).

use std::f64::consts::PI;

use formsim_core::math::Vec3;

use crate::{ExplicitError, StrokeRule};

/// A stroke s(t) of length S at the speed V with half-cosine ramps of the time tr at both
/// ends (explicit.md, "Tool motion"): the velocity ramps up from 0 to V, stays at V, and ramps
/// down to 0, so that the motion ends at T = S/V + tr. Valid by construction:
/// [`Stroke::new`] accepts S > 0, V > 0 and tr >= 0, all finite, with S >= V·tr.
///
/// s(t) is evaluated directly at each time, never integrated from the velocity, which would
/// drift.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    /// S, in mm.
    length: f64,
    /// V, in mm/s.
    speed: f64,
    /// tr, in s.
    ramp: f64,
    /// T = S/V + tr, in s.
    end: f64,
}

impl Stroke {
    /// The stroke of length `length` (S, mm) at the speed `speed` (V, mm/s) with ramps of the
    /// time `ramp` (tr, s); tr = 0 means no ramps.
    ///
    /// # Errors
    ///
    /// [`ExplicitError::InvalidStroke`] with the values as given and the first rule they
    /// break, in the order of [`StrokeRule`]: S and V finite and above 0, tr finite and at
    /// least 0, S >= V·tr evaluated as `length >= speed * ramp` (as the project's validation
    /// evaluates it, ADR-0009), and T = S/V + tr finite and above 0.
    pub fn new(length: f64, speed: f64, ramp: f64) -> Result<Self, ExplicitError> {
        let error = |rule| ExplicitError::InvalidStroke {
            length,
            speed,
            ramp,
            rule,
        };
        // NaN fails every comparison, and an infinity fails `is_finite`.
        if !(length.is_finite() && length > 0.0) {
            return Err(error(StrokeRule::LengthNotPositive));
        }
        if !(speed.is_finite() && speed > 0.0) {
            return Err(error(StrokeRule::SpeedNotPositive));
        }
        if !(ramp.is_finite() && ramp >= 0.0) {
            return Err(error(StrokeRule::RampNegative));
        }
        // V·tr is not NaN here, but it may overflow to infinity, which S never reaches: the
        // stroke is then too short.
        if length < speed * ramp {
            return Err(error(StrokeRule::ShorterThanRamps));
        }
        let end = length / speed + ramp;
        if !(end.is_finite() && end > 0.0) {
            return Err(error(StrokeRule::EndOutOfRange));
        }
        Ok(Self {
            length,
            speed,
            ramp,
            end,
        })
    }

    /// S, in mm.
    pub fn length(&self) -> f64 {
        self.length
    }

    /// V, in mm/s.
    pub fn speed(&self) -> f64 {
        self.speed
    }

    /// tr, in s.
    pub fn ramp(&self) -> f64 {
        self.ramp
    }

    /// T = S/V + tr, the end of the motion, in s.
    pub fn end(&self) -> f64 {
        self.end
    }

    /// s(t) in mm (explicit.md, "Tool motion"), evaluated directly:
    ///
    /// ```text
    /// t <= 0:                0
    /// 0 < t <= tr:           (V/2) (t − (tr/π) sin(π t/tr))
    /// tr < t <= T − tr:      V (t − tr/2)
    /// T − tr < t < T:        S − (V/2) (τ − (tr/π) sin(π τ/tr)),    τ = T − t
    /// t >= T:                S, exactly
    /// ```
    ///
    /// With tr = 0, whose ramp formulas would be 0/0, s(t) = V t for 0 < t < T. Rounding never
    /// takes s outside [0, S]: in f64, V·(S/V) can exceed S, so t >= T gives S itself and the
    /// pieces before it are clamped. A NaN t gives NaN.
    pub fn position(&self, t: f64) -> f64 {
        let Self {
            length,
            speed,
            ramp,
            end,
        } = *self;
        if t.is_nan() {
            return t;
        }
        if t <= 0.0 {
            return 0.0;
        }
        if t >= end {
            return length;
        }
        if ramp == 0.0 {
            return (speed * t).min(length);
        }
        if t <= ramp {
            return (0.5 * speed * (t - ramp / PI * (PI * t / ramp).sin())).max(0.0);
        }
        if t <= end - ramp {
            return speed * (t - 0.5 * ramp);
        }
        let tau = end - t;
        (length - 0.5 * speed * (tau - ramp / PI * (PI * tau / ramp).sin())).min(length)
    }

    /// s′(t) in mm/s (explicit.md, "Tool motion"):
    ///
    /// ```text
    /// t < 0:                 0
    /// 0 <= t <= tr:          V (1 − cos(π t/tr))/2
    /// tr < t <= T − tr:      V
    /// T − tr < t < T:        V (1 − cos(π τ/tr))/2,    τ = T − t
    /// t >= T:                0
    /// ```
    ///
    /// With tr = 0 the velocity jumps: s′ = V for 0 <= t < T. A NaN t gives NaN.
    pub fn velocity(&self, t: f64) -> f64 {
        let Self {
            speed, ramp, end, ..
        } = *self;
        if t.is_nan() {
            return t;
        }
        if t < 0.0 || t >= end {
            return 0.0;
        }
        if ramp == 0.0 {
            return speed;
        }
        if t <= ramp {
            return 0.5 * speed * (1.0 - (PI * t / ramp).cos());
        }
        if t <= end - ramp {
            return speed;
        }
        let tau = end - t;
        0.5 * speed * (1.0 - (PI * tau / ramp).cos())
    }
}

/// How a rigid tool moves (ADR-0004): it stays where it is, or it follows a stroke along an
/// axis, so that its position at the time t is xT(t) = xT,0 + s(t) a.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    /// The tool does not move.
    Fixed,
    /// The tool follows `stroke` along `axis`, starting at t = 0.
    Prescribed {
        /// The direction a of the motion in the global frame, of unit length: whatever builds
        /// the motion normalises it ([`Motion::prescribed`] does), never the time loop. The
        /// setup's check rejects an axis whose length is not 1 within 1e-12
        /// ([`SetupError::ToolAxis`](crate::SetupError::ToolAxis)).
        axis: Vec3,
        /// The stroke s(t).
        stroke: Stroke,
    },
}

impl Motion {
    /// A prescribed motion along the direction of `axis`, normalised, with `stroke`.
    ///
    /// # Errors
    ///
    /// [`ExplicitError::InvalidAxis`] if a component of `axis` is not finite, or all three
    /// are zero.
    pub fn prescribed(axis: Vec3, stroke: Stroke) -> Result<Self, ExplicitError> {
        let invalid = || ExplicitError::InvalidAxis { axis };
        if !axis.iter().all(|c| c.is_finite()) {
            return Err(invalid());
        }
        // Scaled by the largest component first, so that the length neither overflows nor
        // underflows.
        let largest = axis.amax();
        if largest == 0.0 {
            return Err(invalid());
        }
        let scaled = axis / largest;
        Ok(Self::Prescribed {
            axis: scaled / scaled.norm(),
            stroke,
        })
    }

    /// The stroke s(t) in mm: 0 for a fixed tool.
    pub fn stroke_at(&self, t: f64) -> f64 {
        match self {
            Self::Fixed => 0.0,
            Self::Prescribed { stroke, .. } => stroke.position(t),
        }
    }

    /// The translation s(t) a of the tool from its position at t = 0, in mm: zero for a
    /// fixed tool.
    pub fn translation(&self, t: f64) -> Vec3 {
        match self {
            Self::Fixed => Vec3::zeros(),
            Self::Prescribed { axis, stroke } => axis * stroke.position(t),
        }
    }

    /// The axis a: the zero vector for a fixed tool.
    pub fn axis(&self) -> Vec3 {
        match self {
            Self::Fixed => Vec3::zeros(),
            Self::Prescribed { axis, .. } => *axis,
        }
    }

    /// The end T of the motion in s: None for a fixed tool.
    pub fn end(&self) -> Option<f64> {
        match self {
            Self::Fixed => None,
            Self::Prescribed { stroke, .. } => Some(stroke.end()),
        }
    }
}
