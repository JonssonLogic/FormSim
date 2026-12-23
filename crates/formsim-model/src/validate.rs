//! Validation: every rule of ADR-0009 as a [`ProblemKind`], reported in document order.

use std::fmt;

use crate::json::Pointer;
use crate::project::{
    Blank, BlankShape, EndTime, Forming, Hardening, Hourglass, Material, Motion, PrescribedMotion,
    Project, Tool,
};
use crate::read::END_OF_LAST_MOTION;

/// A broken rule: where it is and what it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Problem {
    /// The JSON pointer (RFC 6901) of the field, such as `/tools/1/motion/stroke`, as the
    /// field appears in the file that [`Project::to_json`] writes, which writes every field.
    /// A rule on a whole object or array has the object's or the array's field, such as
    /// `/tools/1/motion` for the end of a motion.
    pub path: String,
    /// The rule broken, with the values involved.
    pub kind: ProblemKind,
}

/// One variant per validation rule, carrying the values involved, so that FS-111 can map
/// each kind to a message ID of its string table.
///
/// Lengths are in mm, times in s, speeds in mm/s, stresses and moduli in MPa and densities in
/// t/mm³ (ADR-0005).
#[derive(Clone, Debug, PartialEq)]
pub enum ProblemKind {
    /// A number of the project is NaN or infinite. JSON cannot hold such numbers, so only a
    /// project built or changed in memory has them. A value computed from finite ones, such
    /// as a motion's end, is never reported as `NotFinite`.
    NotFinite {
        /// The number.
        value: f64,
    },
    /// The blank's thickness t0 is not greater than 0.
    ThicknessNotPositive {
        /// t0.
        thickness: f64,
    },
    /// The element size h is not greater than 0.
    ElementSizeNotPositive {
        /// h.
        size: f64,
    },
    /// The blank's width, height or radius is not greater than 0.
    BlankSizeNotPositive {
        /// The size.
        size: f64,
    },
    /// The density ρ is not greater than 0.
    DensityNotPositive {
        /// ρ.
        density: f64,
    },
    /// Young's modulus E is not greater than 0.
    YoungsModulusNotPositive {
        /// E.
        modulus: f64,
    },
    /// Poisson's ratio ν is outside 0 ≤ ν < 0.5.
    PoissonsRatioOutOfRange {
        /// ν.
        ratio: f64,
    },
    /// The hardening table has fewer than two points.
    TooFewTablePoints {
        /// The number of points.
        count: usize,
    },
    /// The hardening table's first plastic strain ε̄p is not 0.
    FirstPlasticStrainNotZero {
        /// The first ε̄p.
        strain: f64,
    },
    /// A point's plastic strain ε̄p is not greater than the previous point's.
    PlasticStrainNotIncreasing {
        /// The point's ε̄p.
        strain: f64,
        /// The previous point's ε̄p.
        previous: f64,
    },
    /// A point's yield stress σy is not greater than 0.
    YieldStressNotPositive {
        /// The point's σy.
        stress: f64,
    },
    /// A point's yield stress σy is less than the previous point's.
    YieldStressDecreasing {
        /// The point's σy.
        stress: f64,
        /// The previous point's σy.
        previous: f64,
    },
    /// Swift's K is not greater than 0.
    SwiftKNotPositive {
        /// K.
        k: f64,
    },
    /// Swift's ε0 is not greater than 0.
    SwiftEps0NotPositive {
        /// ε0.
        eps0: f64,
    },
    /// Swift's exponent n is outside 0 ≤ n < 1.
    SwiftExponentOutOfRange {
        /// n.
        n: f64,
    },
    /// The project has no tools.
    NoTools,
    /// A tool has the name of an earlier tool.
    DuplicateToolName {
        /// The name.
        name: String,
        /// The index of the first tool with the name.
        first: usize,
    },
    /// A prescribed motion's axis is zero.
    ZeroAxis,
    /// A stroke S is not greater than 0.
    StrokeNotPositive {
        /// S.
        stroke: f64,
    },
    /// A speed V is not greater than 0.
    SpeedNotPositive {
        /// V.
        speed: f64,
    },
    /// A ramp time tr is negative.
    RampTimeNegative {
        /// tr.
        ramp_time: f64,
    },
    /// A stroke is shorter than its two ramps need: S < V·tr (docs/theory/explicit.md#tool-motion).
    StrokeShorterThanRamps {
        /// S.
        stroke: f64,
        /// V.
        speed: f64,
        /// tr.
        ramp_time: f64,
    },
    /// A motion's end T = S/V + tr, evaluated as written, is not a finite number greater than
    /// 0: S/V + tr overflows, or S/V underflows to 0 with tr = 0
    /// (docs/theory/explicit.md#tool-motion).
    MotionEndOutOfRange {
        /// S.
        stroke: f64,
        /// V.
        speed: f64,
        /// tr.
        ramp_time: f64,
        /// T: infinite, or 0.
        end: f64,
    },
    /// The end time is the end of the last motion, but no tool moves.
    EndTimeRequired,
    /// The end time is not greater than 0.
    EndTimeNotPositive {
        /// The end time.
        end_time: f64,
    },
    /// The time-step factor is outside 0 < factor ≤ 1.
    TimeStepFactorOutOfRange {
        /// The factor.
        factor: f64,
    },
    /// The number of integration points through the thickness is outside 3 to 9.
    IntegrationPointsOutOfRange {
        /// NIP.
        count: u32,
    },
    /// An hourglass coefficient is outside 0 < r ≤ 0.1.
    HourglassCoefficientOutOfRange {
        /// The coefficient.
        value: f64,
    },
    /// The number of output states is 0.
    NoOutputStates,
}

impl Project {
    /// Every problem of the project, in document order; empty when the project is valid.
    ///
    /// Each rule of ADR-0009 is checked on its own value, so that one invalid value gives one
    /// problem: a number that is not finite gives [`ProblemKind::NotFinite`] and no other
    /// problem, and a rule that combines values (S ≥ V·tr, a motion's end, the order of a
    /// table's points) is checked only on values that pass their own rules. A motion's end
    /// T = S/V + tr is checked only when S ≥ V·tr holds, and comes after the motion's
    /// fields, from which it is computed.
    pub fn validate(&self) -> Vec<Problem> {
        let mut checks = Checks::default();
        let root = Pointer::root();
        checks.blank(&self.blank, &root.key("blank"));
        checks.material(&self.material, &root.key("material"));
        checks.tools(&self.tools, &root.key("tools"));
        checks.forming(self, &root.key("forming"));
        checks.problems
    }
}

fn positive(x: f64) -> bool {
    x > 0.0
}

/// The problems found so far, in document order.
#[derive(Default)]
struct Checks {
    problems: Vec<Problem>,
}

impl Checks {
    fn report(&mut self, path: &Pointer, kind: ProblemKind) {
        self.problems.push(Problem {
            path: path.as_str().to_owned(),
            kind,
        });
    }

    /// Reports [`ProblemKind::NotFinite`] for a number that is not finite. Returns whether
    /// the number is finite.
    fn finite(&mut self, path: &Pointer, value: f64) -> bool {
        let finite = value.is_finite();
        if !finite {
            self.report(path, ProblemKind::NotFinite { value });
        }
        finite
    }

    /// Checks each number of an array with [`Checks::finite`]. Returns whether all are.
    fn all_finite(&mut self, path: &Pointer, values: &[f64]) -> bool {
        let mut all = true;
        for (i, &value) in values.iter().enumerate() {
            all &= self.finite(&path.index(i), value);
        }
        all
    }

    /// Checks a number's own rule: one problem, [`ProblemKind::NotFinite`] or `kind`, when
    /// the number is not finite or `valid` is false for it. Returns whether it passed.
    fn number(
        &mut self,
        path: &Pointer,
        value: f64,
        valid: impl FnOnce(f64) -> bool,
        kind: impl FnOnce(f64) -> ProblemKind,
    ) -> bool {
        if !self.finite(path, value) {
            return false;
        }
        let passed = valid(value);
        if !passed {
            self.report(path, kind(value));
        }
        passed
    }

    fn blank(&mut self, blank: &Blank, path: &Pointer) {
        let shape = path.key("shape");
        match &blank.shape {
            BlankShape::Rectangle {
                corner,
                width,
                height,
            } => {
                self.all_finite(&shape.key("corner"), corner);
                self.number(&shape.key("width"), *width, positive, |size| {
                    ProblemKind::BlankSizeNotPositive { size }
                });
                self.number(&shape.key("height"), *height, positive, |size| {
                    ProblemKind::BlankSizeNotPositive { size }
                });
            }
            BlankShape::Circle { centre, radius } => {
                self.all_finite(&shape.key("centre"), centre);
                self.number(&shape.key("radius"), *radius, positive, |size| {
                    ProblemKind::BlankSizeNotPositive { size }
                });
            }
        }
        self.finite(&path.key("z"), blank.z);
        self.number(
            &path.key("thickness"),
            blank.thickness,
            positive,
            |thickness| ProblemKind::ThicknessNotPositive { thickness },
        );
        self.number(
            &path.key("element_size"),
            blank.element_size,
            positive,
            |size| ProblemKind::ElementSizeNotPositive { size },
        );
    }

    fn material(&mut self, material: &Material, path: &Pointer) {
        self.number(
            &path.key("density"),
            material.density,
            positive,
            |density| ProblemKind::DensityNotPositive { density },
        );
        self.number(
            &path.key("youngs_modulus"),
            material.youngs_modulus,
            positive,
            |modulus| ProblemKind::YoungsModulusNotPositive { modulus },
        );
        self.number(
            &path.key("poissons_ratio"),
            material.poissons_ratio,
            |ratio| (0.0..0.5).contains(&ratio),
            |ratio| ProblemKind::PoissonsRatioOutOfRange { ratio },
        );
        let hardening = path.key("hardening");
        match &material.hardening {
            Hardening::Table { points } => self.table(points, &hardening.key("points")),
            Hardening::Swift { k, eps0, n } => {
                self.number(&hardening.key("k"), *k, positive, |k| {
                    ProblemKind::SwiftKNotPositive { k }
                });
                self.number(&hardening.key("eps0"), *eps0, positive, |eps0| {
                    ProblemKind::SwiftEps0NotPositive { eps0 }
                });
                self.number(
                    &hardening.key("n"),
                    *n,
                    |n| (0.0..1.0).contains(&n),
                    |n| ProblemKind::SwiftExponentOutOfRange { n },
                );
            }
        }
    }

    /// The table's rules (docs/theory/material.md#hardening). A point's ε̄p and σy are each
    /// compared with the previous point's only when that one passed its own rules: finite,
    /// the first ε̄p 0, and σy > 0.
    fn table(&mut self, points: &[(f64, f64)], path: &Pointer) {
        if points.len() < 2 {
            self.report(
                path,
                ProblemKind::TooFewTablePoints {
                    count: points.len(),
                },
            );
        }
        let mut previous_strain: Option<f64> = None;
        let mut previous_stress: Option<f64> = None;
        for (i, &(strain, stress)) in points.iter().enumerate() {
            let point = path.index(i);

            let strain_path = point.index(0);
            let strain_passed = if i == 0 {
                self.number(
                    &strain_path,
                    strain,
                    |strain| strain == 0.0,
                    |strain| ProblemKind::FirstPlasticStrainNotZero { strain },
                )
            } else {
                self.finite(&strain_path, strain)
            };
            if let (true, Some(previous)) = (strain_passed, previous_strain)
                && strain <= previous
            {
                self.report(
                    &strain_path,
                    ProblemKind::PlasticStrainNotIncreasing { strain, previous },
                );
            }
            previous_strain = strain_passed.then_some(strain);

            let stress_path = point.index(1);
            let stress_passed = self.number(&stress_path, stress, positive, |stress| {
                ProblemKind::YieldStressNotPositive { stress }
            });
            if let (true, Some(previous)) = (stress_passed, previous_stress)
                && stress < previous
            {
                self.report(
                    &stress_path,
                    ProblemKind::YieldStressDecreasing { stress, previous },
                );
            }
            previous_stress = stress_passed.then_some(stress);
        }
    }

    fn tools(&mut self, tools: &[Tool], path: &Pointer) {
        if tools.is_empty() {
            self.report(path, ProblemKind::NoTools);
        }
        for (i, tool) in tools.iter().enumerate() {
            let tool_path = path.index(i);
            // Names are compared exactly: they are free text, never interpreted.
            if let Some(first) = tools[..i].iter().position(|t| t.name == tool.name) {
                self.report(
                    &tool_path.key("name"),
                    ProblemKind::DuplicateToolName {
                        name: tool.name.clone(),
                        first,
                    },
                );
            }
            if let Motion::Prescribed(motion) = &tool.motion {
                self.motion(motion, &tool_path.key("motion"));
            }
        }
    }

    /// The motion's rules (docs/theory/explicit.md#tool-motion): the axis, then S, V and tr,
    /// then S ≥ V·tr, and last the end T = S/V + tr, which is reported at the motion.
    fn motion(&mut self, motion: &PrescribedMotion, path: &Pointer) {
        let axis = path.key("axis");
        if self.all_finite(&axis, &motion.axis) && motion.axis.iter().all(|&c| c == 0.0) {
            self.report(&axis, ProblemKind::ZeroAxis);
        }
        let stroke = self.number(&path.key("stroke"), motion.stroke, positive, |stroke| {
            ProblemKind::StrokeNotPositive { stroke }
        });
        let speed = self.number(&path.key("speed"), motion.speed, positive, |speed| {
            ProblemKind::SpeedNotPositive { speed }
        });
        let ramp_time_path = path.key("ramp_time");
        let ramp_time = self.number(
            &ramp_time_path,
            motion.ramp_time,
            |ramp_time| ramp_time >= 0.0,
            |ramp_time| ProblemKind::RampTimeNegative { ramp_time },
        );
        if !(stroke && speed && ramp_time) {
            return;
        }
        // S ≥ V·tr, evaluated as written; the values are finite here, so `<` is its negation.
        if motion.stroke < motion.speed * motion.ramp_time {
            self.report(
                &ramp_time_path,
                ProblemKind::StrokeShorterThanRamps {
                    stroke: motion.stroke,
                    speed: motion.speed,
                    ramp_time: motion.ramp_time,
                },
            );
        } else if !motion.has_valid_end() {
            self.report(
                path,
                ProblemKind::MotionEndOutOfRange {
                    stroke: motion.stroke,
                    speed: motion.speed,
                    ramp_time: motion.ramp_time,
                    end: motion.end(),
                },
            );
        }
    }

    fn forming(&mut self, project: &Project, path: &Pointer) {
        let forming: &Forming = &project.forming;
        let end_time = path.key("end_time");
        match forming.end_time {
            EndTime::At(time) => {
                self.number(&end_time, time, positive, |end_time| {
                    ProblemKind::EndTimeNotPositive { end_time }
                });
            }
            // Each prescribed motion's timing rules make its end finite and greater than 0,
            // so the largest is too, and a motion that breaks them has its own problem.
            EndTime::EndOfLastMotion => {
                if !project
                    .tools
                    .iter()
                    .any(|tool| matches!(tool.motion, Motion::Prescribed(_)))
                {
                    self.report(&end_time, ProblemKind::EndTimeRequired);
                }
            }
        }
        self.number(
            &path.key("time_step_factor"),
            forming.time_step_factor,
            |factor| factor > 0.0 && factor <= 1.0,
            |factor| ProblemKind::TimeStepFactorOutOfRange { factor },
        );
        let count = forming.thickness_integration_points;
        if !(Forming::MIN_THICKNESS_INTEGRATION_POINTS..=Forming::MAX_THICKNESS_INTEGRATION_POINTS)
            .contains(&count)
        {
            self.report(
                &path.key("thickness_integration_points"),
                ProblemKind::IntegrationPointsOutOfRange { count },
            );
        }
        let hourglass = path.key("hourglass");
        let Hourglass {
            membrane,
            bending,
            transverse,
        } = forming.hourglass;
        for (key, value) in [
            ("membrane", membrane),
            ("bending", bending),
            ("transverse", transverse),
        ] {
            self.number(
                &hourglass.key(key),
                value,
                |value| value > 0.0 && value <= Hourglass::MAX_COEFFICIENT,
                |value| ProblemKind::HourglassCoefficientOutOfRange { value },
            );
        }
        if forming.output_states == 0 {
            self.report(&path.key("output_states"), ProblemKind::NoOutputStates);
        }
    }
}

impl fmt::Display for Problem {
    /// `{path}: {cause}. Fix: {fix}`, in English, with the values involved.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use ProblemKind as K;
        let path = &self.path;
        let (cause, fix) = match &self.kind {
            K::NotFinite { value } => (
                format!("{} is {value:?}, which is not a finite number", label(path)),
                "give a finite number".to_owned(),
            ),
            K::ThicknessNotPositive { thickness } => (
                format!(
                    "the blank's thickness t0 is {thickness:?} mm, but it must be greater than 0"
                ),
                "give the sheet's initial thickness in mm, such as 1.0".to_owned(),
            ),
            K::ElementSizeNotPositive { size } => (
                format!("the element size h is {size:?} mm, but it must be greater than 0"),
                "give the target element size in mm, such as 2.0".to_owned(),
            ),
            K::BlankSizeNotPositive { size } => (
                format!(
                    "{} is {size:?} mm, but it must be greater than 0",
                    label(path)
                ),
                format!("give {} in mm", label(path)),
            ),
            K::DensityNotPositive { density } => (
                format!("the density ρ is {density:?} t/mm³, but it must be greater than 0"),
                "give the density in t/mm³: steel's is 7.85e-9 t/mm³ (7850 kg/m³)".to_owned(),
            ),
            K::YoungsModulusNotPositive { modulus } => (
                format!("Young's modulus E is {modulus:?} MPa, but it must be greater than 0"),
                "give Young's modulus in MPa, such as 207000.0 for steel".to_owned(),
            ),
            K::PoissonsRatioOutOfRange { ratio } => (
                format!(
                    "Poisson's ratio ν is {ratio:?}, but it must be at least 0 and less than 0.5"
                ),
                "give Poisson's ratio, such as 0.3 for steel".to_owned(),
            ),
            K::TooFewTablePoints { count } => (
                format!(
                    "the hardening table has {count} point{}, but it needs at least 2",
                    if *count == 1 { "" } else { "s" }
                ),
                "give at least two points [ε̄p, σy], the first at ε̄p = 0".to_owned(),
            ),
            K::FirstPlasticStrainNotZero { strain } => (
                format!("the table's first plastic strain ε̄p is {strain:?}, but it must be 0"),
                "start the table at ε̄p = 0, with the initial yield stress".to_owned(),
            ),
            K::PlasticStrainNotIncreasing { strain, previous } => (
                format!(
                    "the point's plastic strain ε̄p is {strain:?}, but it must be greater than \
                     the previous point's, {previous:?}"
                ),
                "order the points by increasing plastic strain, each strain once".to_owned(),
            ),
            K::YieldStressNotPositive { stress } => (
                format!(
                    "the point's yield stress σy is {stress:?} MPa, but it must be greater than 0"
                ),
                "give the yield stress in MPa at the point's plastic strain".to_owned(),
            ),
            K::YieldStressDecreasing { stress, previous } => (
                format!(
                    "the point's yield stress σy is {stress:?} MPa, less than the previous \
                     point's {previous:?} MPa, but the hardening may not soften"
                ),
                "give each point a yield stress at least as large as the previous point's"
                    .to_owned(),
            ),
            K::SwiftKNotPositive { k } => (
                format!("Swift's K is {k:?} MPa, but it must be greater than 0"),
                "give K in MPa, the factor of Swift's law σy = K (ε0 + ε̄p)ⁿ".to_owned(),
            ),
            K::SwiftEps0NotPositive { eps0 } => (
                format!("Swift's ε0 is {eps0:?}, but it must be greater than 0"),
                "give ε0 greater than 0, so that the initial yield stress K ε0ⁿ is too".to_owned(),
            ),
            K::SwiftExponentOutOfRange { n } => (
                format!("Swift's exponent n is {n:?}, but it must be at least 0 and less than 1"),
                "give an exponent from 0 up to, but not including, 1".to_owned(),
            ),
            K::NoTools => (
                "the project has no tools".to_owned(),
                "add the tools, each with its STL file, role and motion".to_owned(),
            ),
            K::DuplicateToolName { name, first } => (
                format!(
                    "the tool's name \"{name}\" is also the name of the tool at /tools/{first}"
                ),
                "give each tool a name of its own".to_owned(),
            ),
            K::ZeroAxis => (
                "the tool's axis is (0, 0, 0), which gives no direction".to_owned(),
                "give the direction of the motion, such as [0.0, 0.0, -1.0] for down along Z"
                    .to_owned(),
            ),
            K::StrokeNotPositive { stroke } => (
                format!("the tool's stroke S is {stroke:?} mm, but it must be greater than 0"),
                "give the distance the tool moves along its axis, in mm; to move the other way, \
                 reverse the axis"
                    .to_owned(),
            ),
            K::SpeedNotPositive { speed } => (
                format!("the tool's speed V is {speed:?} mm/s, but it must be greater than 0"),
                "give the speed between the ramps in mm/s, such as 2000.0, the default".to_owned(),
            ),
            K::RampTimeNegative { ramp_time } => (
                format!("the tool's ramp time tr is {ramp_time:?} s, but it must be 0 or more"),
                "give the time of each ramp in s, such as 0.001, or 0 for no ramps".to_owned(),
            ),
            K::StrokeShorterThanRamps {
                stroke,
                speed,
                ramp_time,
            } => (
                format!(
                    "the tool's two ramps need a stroke of at least V·tr = {speed:?} mm/s × \
                     {ramp_time:?} s, but the stroke S is {stroke:?} mm"
                ),
                "shorten the ramp time to at most S/V, lower the speed, or lengthen the stroke"
                    .to_owned(),
            ),
            K::MotionEndOutOfRange {
                stroke,
                speed,
                ramp_time,
                end,
            } => (
                format!(
                    "the tool's motion ends at T = S/V + tr = {stroke:?} mm / {speed:?} mm/s + \
                     {ramp_time:?} s, which is {end:?} s, but T must be finite and greater \
                     than 0"
                ),
                "give the stroke in mm and the speed in mm/s, so that S/V is the time of the \
                 stroke in s, such as 20.0 mm / 2000.0 mm/s = 0.01 s"
                    .to_owned(),
            ),
            K::EndTimeRequired => (
                "the end time is the end of the last motion, but no tool moves".to_owned(),
                "give the end time in s, or a prescribed motion to a tool".to_owned(),
            ),
            K::EndTimeNotPositive { end_time } => (
                format!("the end time is {end_time:?} s, but it must be greater than 0"),
                format!(
                    "give the end time in s, or \"{END_OF_LAST_MOTION}\" to end with the last \
                     motion"
                ),
            ),
            K::TimeStepFactorOutOfRange { factor } => (
                format!(
                    "the time-step factor is {factor:?}, but it must be greater than 0 and at \
                     most 1"
                ),
                format!(
                    "give a factor such as {:?}, the default",
                    Forming::DEFAULT_TIME_STEP_FACTOR
                ),
            ),
            K::IntegrationPointsOutOfRange { count } => (
                format!(
                    "the number of integration points through the thickness is {count}, but it \
                     must be {} to {}",
                    Forming::MIN_THICKNESS_INTEGRATION_POINTS,
                    Forming::MAX_THICKNESS_INTEGRATION_POINTS
                ),
                format!(
                    "give a number of points such as {}, the default",
                    Forming::DEFAULT_THICKNESS_INTEGRATION_POINTS
                ),
            ),
            K::HourglassCoefficientOutOfRange { value } => (
                format!(
                    "{} is {value:?}, but it must be greater than 0 and at most {:?}",
                    label(path),
                    Hourglass::MAX_COEFFICIENT
                ),
                format!(
                    "give a coefficient such as {:?}, the default",
                    Hourglass::DEFAULT_COEFFICIENT
                ),
            ),
            K::NoOutputStates => (
                "the number of output states is 0, so the run would keep only its initial state"
                    .to_owned(),
                format!(
                    "give at least 1, such as {}, the default",
                    Forming::DEFAULT_OUTPUT_STATES
                ),
            ),
        };
        write!(f, "{path}: {cause}. Fix: {fix}")
    }
}

/// The field at `path`, in words, for the rules that several fields share.
fn label(path: &str) -> String {
    let parts: Vec<&str> = path.split('/').skip(1).collect();
    let text = match parts.as_slice() {
        ["blank", "shape", "corner", i] => {
            return format!("the {} coordinate of the blank's corner", coordinate(i));
        }
        ["blank", "shape", "centre", i] => {
            return format!("the {} coordinate of the blank's centre", coordinate(i));
        }
        ["blank", "shape", "width"] => "the blank's width W",
        ["blank", "shape", "height"] => "the blank's height H",
        ["blank", "shape", "radius"] => "the blank's radius R",
        ["blank", "z"] => "the z coordinate z0 of the blank's plane",
        ["blank", "thickness"] => "the blank's thickness t0",
        ["blank", "element_size"] => "the element size h",
        ["material", "density"] => "the density ρ",
        ["material", "youngs_modulus"] => "Young's modulus E",
        ["material", "poissons_ratio"] => "Poisson's ratio ν",
        ["material", "hardening", "points", _, "0"] => "the point's plastic strain ε̄p",
        ["material", "hardening", "points", _, "1"] => "the point's yield stress σy",
        ["material", "hardening", "k"] => "Swift's K",
        ["material", "hardening", "eps0"] => "Swift's ε0",
        ["material", "hardening", "n"] => "Swift's exponent n",
        ["tools", _, "motion", "axis", i] => {
            return format!("the {} component of the tool's axis", coordinate(i));
        }
        ["tools", _, "motion", "stroke"] => "the tool's stroke S",
        ["tools", _, "motion", "speed"] => "the tool's speed V",
        ["tools", _, "motion", "ramp_time"] => "the tool's ramp time tr",
        ["forming", "end_time"] => "the end time",
        ["forming", "time_step_factor"] => "the time-step factor",
        ["forming", "hourglass", "membrane"] => "the membrane hourglass coefficient rm",
        ["forming", "hourglass", "bending"] => "the bending hourglass coefficient rb",
        ["forming", "hourglass", "transverse"] => "the transverse hourglass coefficient rw",
        _ => "the value",
    };
    text.to_owned()
}

/// The coordinate of an array index: x, y or z.
fn coordinate(index: &str) -> &str {
    match index {
        "0" => "x",
        "1" => "y",
        "2" => "z",
        other => other,
    }
}
