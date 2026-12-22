//! The types of `formsim-project.json`, version 0 (ADR-0009, `docs/formats/project.md`).
//!
//! Every field is public: a project is plain data, which [`Project::from_json`] reads,
//! [`Project::to_json`] writes and [`Project::validate`] checks. Units are FormSim's own
//! (ADR-0005): mm, tonne, s, N and MPa.

use formsim_core::math::Vec3;

/// `formsim-project.json`, version 0: what the M1 dome-stretch test needs.
///
/// The file's `format` and `version` are not fields: they are [`Project::FORMAT`] and
/// [`Project::VERSION`], which [`Project::to_json`] writes first and
/// [`Project::from_json`] checks before anything else.
#[derive(Clone, Debug, PartialEq)]
pub struct Project {
    /// The blank: its shape, plane, thickness and element size.
    pub blank: Blank,
    /// The blank's material.
    pub material: Material,
    /// The rigid tools, in the order the user gave them.
    pub tools: Vec<Tool>,
    /// What holds the blank's boundary nodes.
    pub boundary: Boundary,
    /// The settings of the forming run.
    pub forming: Forming,
}

/// A blank generated in the plane z = [`Blank::z`], with the normal +Z (docs/theory/mesh.md).
#[derive(Clone, Debug, PartialEq)]
pub struct Blank {
    /// The outline in the plane.
    pub shape: BlankShape,
    /// The plane's z coordinate z0, in mm.
    pub z: f64,
    /// The initial thickness t0, in mm.
    pub thickness: f64,
    /// The target element size h, in mm.
    pub element_size: f64,
}

/// The outline of a generated blank, in the plane z = z0.
#[derive(Clone, Debug, PartialEq)]
pub enum BlankShape {
    /// The rectangle [x0, x0 + width] × [y0, y0 + height].
    Rectangle {
        /// The corner (x0, y0) with the smallest x and y, in mm.
        corner: [f64; 2],
        /// The width W along x, in mm.
        width: f64,
        /// The height H along y, in mm.
        height: f64,
    },
    /// A circle.
    Circle {
        /// The centre (x, y), in mm.
        centre: [f64; 2],
        /// The radius R, in mm.
        radius: f64,
    },
}

/// The blank's material, given inline (the material library comes with FS-206).
#[derive(Clone, Debug, PartialEq)]
pub struct Material {
    /// The density ρ, in t/mm³: steel is 7.85e-9, not 7850 (that is kg/m³; ADR-0005).
    pub density: f64,
    /// Young's modulus E, in MPa.
    pub youngs_modulus: f64,
    /// Poisson's ratio ν.
    pub poissons_ratio: f64,
    /// The yield function.
    pub yield_function: YieldFunction,
    /// The isotropic hardening σy(ε̄p) (docs/theory/material.md#hardening).
    pub hardening: Hardening,
}

/// The yield function. Version 0 has von Mises only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum YieldFunction {
    /// Von Mises (docs/theory/material.md#von-mises-yield-function).
    VonMises,
}

/// Isotropic hardening σy(ε̄p), in one of the two forms of docs/theory/material.md#hardening.
#[derive(Clone, Debug, PartialEq)]
pub enum Hardening {
    /// A table of points (ε̄p, σy), with σy in MPa, linear between the points.
    Table {
        /// The points (ε̄p, σy) in order.
        points: Vec<(f64, f64)>,
    },
    /// Swift's law σy = K (ε0 + ε̄p)ⁿ.
    Swift {
        /// K, in MPa.
        k: f64,
        /// ε0.
        eps0: f64,
        /// The exponent n.
        n: f64,
    },
}

/// A rigid tool.
#[derive(Clone, Debug, PartialEq)]
pub struct Tool {
    /// A name for the user: free text, unique among the tools, never interpreted.
    pub name: String,
    /// The tool's role. Only this field gives a tool its role (R-GEO-05).
    pub role: Role,
    /// Where the tool's surface comes from.
    pub geometry: ToolGeometry,
    /// Whether to flip the surface's normals: the user's explicit choice of the contact side
    /// (docs/theory/geometry.md#normals).
    pub flip_normals: bool,
    /// How the tool moves.
    pub motion: Motion,
}

/// The role of a tool, chosen explicitly by the user (R-GEO-05).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// The die.
    Die,
    /// A punch.
    Punch,
    /// A blankholder.
    Blankholder,
}

/// Where a tool's surface comes from.
#[derive(Clone, Debug, PartialEq)]
pub enum ToolGeometry {
    /// An STL file (docs/theory/geometry.md#stl-import).
    Stl {
        /// The file's path relative to the project folder, with `/` between folders.
        file: String,
        /// The unit of the file's coordinates, which STL does not record. It has no default:
        /// the user states it (R-GEO-03).
        unit: LengthUnit,
    },
}

/// The unit of the coordinates in a geometry file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LengthUnit {
    /// Millimetres.
    Mm,
    /// Metres.
    M,
    /// Inches.
    Inch,
}

/// How a tool moves (ADR-0004). Version 0 has fixed and prescribed motions, both of which
/// start at t = 0.
#[derive(Clone, Debug, PartialEq)]
pub enum Motion {
    /// The tool does not move.
    Fixed,
    /// The tool follows a stroke with smooth ramps along an axis.
    Prescribed(PrescribedMotion),
}

/// A stroke with half-cosine ramps along an axis (docs/theory/explicit.md#tool-motion).
#[derive(Clone, Debug, PartialEq)]
pub struct PrescribedMotion {
    /// The direction of the motion, in the global frame. Its length does not matter:
    /// [`PrescribedMotion::unit_axis`] normalises it.
    pub axis: [f64; 3],
    /// The stroke S, the distance travelled along the axis, in mm.
    pub stroke: f64,
    /// The speed V between the ramps, in mm/s.
    pub speed: f64,
    /// The ramp time tr of each of the two ramps, in s.
    pub ramp_time: f64,
}

impl PrescribedMotion {
    /// The default speed V: 2000 mm/s (SPEC.md, Defaults).
    pub const DEFAULT_SPEED: f64 = 2000.0;
    /// The default ramp time tr: 1 ms (SPEC.md, Defaults).
    pub const DEFAULT_RAMP_TIME: f64 = 1.0e-3;

    /// The axis with unit length, or `None` when a component is not finite or all three are
    /// zero.
    ///
    /// The axis is first divided by its largest component's magnitude, so that a tiny or a
    /// huge axis normalises without underflow or overflow, and an axis along X, Y or Z gives
    /// that unit vector exactly.
    pub fn unit_axis(&self) -> Option<Vec3> {
        if !self.axis.iter().all(|c| c.is_finite()) {
            return None;
        }
        let largest = self.axis.iter().fold(0.0_f64, |m, c| m.max(c.abs()));
        if largest == 0.0 {
            return None;
        }
        let [x, y, z] = self.axis.map(|c| c / largest);
        let scaled = Vec3::new(x, y, z);
        Some(scaled / scaled.norm())
    }

    /// The time T = S/V + tr at which the motion ends (docs/theory/explicit.md#tool-motion),
    /// in s, evaluated as written.
    ///
    /// Meant for a motion that passes its timing rules ([`Project::validate`]): for one that
    /// breaks them, T may be infinite, NaN, 0 or negative.
    pub fn end(&self) -> f64 {
        self.stroke / self.speed + self.ramp_time
    }

    /// Whether T = [`PrescribedMotion::end`] is finite and greater than 0: the last of the
    /// timing rules, which S/V + tr breaks when it overflows, or when S/V underflows to 0
    /// with tr = 0.
    pub(crate) fn has_valid_end(&self) -> bool {
        let end = self.end();
        end.is_finite() && end > 0.0
    }

    /// Whether the stroke, the speed and the ramp time pass their rules (ADR-0009): finite,
    /// S > 0, V > 0, tr ≥ 0, S ≥ V·tr, and an end T = S/V + tr that is finite and greater
    /// than 0. The axis is not part of it: it does not change when the motion ends.
    pub(crate) fn has_valid_timing(&self) -> bool {
        let Self {
            stroke,
            speed,
            ramp_time,
            ..
        } = *self;
        stroke.is_finite()
            && speed.is_finite()
            && ramp_time.is_finite()
            && stroke > 0.0
            && speed > 0.0
            && ramp_time >= 0.0
            && stroke >= speed * ramp_time
            && self.has_valid_end()
    }
}

/// What holds the blank's boundary nodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Boundary {
    /// The degrees of freedom of the boundary nodes that are held fixed.
    pub clamp: Clamp,
}

/// The degrees of freedom of the blank's boundary nodes that are held fixed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clamp {
    /// None: the boundary is free.
    None,
    /// The three translations; the rotations stay free.
    Translations,
    /// All six degrees of freedom: the three translations and the three rotations.
    All,
}

/// The settings of the forming run. Every field has a default (SPEC.md, Defaults), which
/// [`Forming::default`] gives.
#[derive(Clone, Debug, PartialEq)]
pub struct Forming {
    /// When the run ends: by default at the end of the last motion, or at a given time.
    /// [`Project::end_time`] gives the time in s.
    pub end_time: EndTime,
    /// The factor on the smallest element time step (docs/theory/explicit.md).
    pub time_step_factor: f64,
    /// The number of Gauss points through the thickness, NIP
    /// (docs/theory/shell.md#through-thickness-integration).
    pub thickness_integration_points: u32,
    /// The hourglass coefficients (docs/theory/shell.md#hourglass-control).
    pub hourglass: Hourglass,
    /// The number of states written after the initial state, at equal intervals of time.
    pub output_states: u32,
}

impl Forming {
    /// The default time-step factor: 0.9 (SPEC.md, Defaults).
    pub const DEFAULT_TIME_STEP_FACTOR: f64 = 0.9;
    /// The default NIP: 7 (SPEC.md, Defaults).
    pub const DEFAULT_THICKNESS_INTEGRATION_POINTS: u32 = 7;
    /// The default number of output states: 20 (SPEC.md, Defaults).
    pub const DEFAULT_OUTPUT_STATES: u32 = 20;
    /// The smallest valid NIP: 3.
    pub const MIN_THICKNESS_INTEGRATION_POINTS: u32 = 3;
    /// The largest valid NIP: 9.
    pub const MAX_THICKNESS_INTEGRATION_POINTS: u32 = 9;
}

/// When the forming run ends.
///
/// The file keeps the rule as well as a time: `"end_time": "end_of_last_motion"`, or a number
/// of seconds. So the end of the last motion follows later changes to the motions, also after
/// the project is saved and opened again (ADR-0009).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum EndTime {
    /// At the end of the last motion, the largest T = S/V + tr over the prescribed motions
    /// (docs/theory/explicit.md#tool-motion): the default. It needs a tool that moves.
    #[default]
    EndOfLastMotion,
    /// At this time, in s.
    At(f64),
}

impl Default for Forming {
    /// The end of the last motion, and SPEC.md's defaults for the rest.
    fn default() -> Self {
        Self {
            end_time: EndTime::EndOfLastMotion,
            time_step_factor: Self::DEFAULT_TIME_STEP_FACTOR,
            thickness_integration_points: Self::DEFAULT_THICKNESS_INTEGRATION_POINTS,
            hourglass: Hourglass::default(),
            output_states: Self::DEFAULT_OUTPUT_STATES,
        }
    }
}

/// The hourglass coefficients rm, rb and rw of docs/theory/shell.md#hourglass-control.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hourglass {
    /// rm, for the membrane modes.
    pub membrane: f64,
    /// rb, for the bending modes.
    pub bending: f64,
    /// rw, for the transverse (w) mode.
    pub transverse: f64,
}

impl Hourglass {
    /// The default of each coefficient: 0.05 (SPEC.md, Defaults).
    pub const DEFAULT_COEFFICIENT: f64 = 0.05;
    /// The largest valid coefficient: 0.1. The smallest is above 0 (ADR-0009).
    pub const MAX_COEFFICIENT: f64 = 0.1;
}

impl Default for Hourglass {
    /// 0.05 for each coefficient.
    fn default() -> Self {
        Self {
            membrane: Self::DEFAULT_COEFFICIENT,
            bending: Self::DEFAULT_COEFFICIENT,
            transverse: Self::DEFAULT_COEFFICIENT,
        }
    }
}

impl Project {
    /// The value of the file's `format` field.
    pub const FORMAT: &'static str = "formsim-project";
    /// The version of the format that this crate reads and writes.
    pub const VERSION: u64 = 0;

    /// The end time of the run, in s: the time that [`Forming::end_time`] gives, or the end of
    /// the last motion, the largest [`PrescribedMotion::end`] over the tools, computed from
    /// the motions as they are now.
    ///
    /// `None` for the end of the last motion when no tool moves or a prescribed motion breaks
    /// a timing rule; [`Project::validate`] reports both.
    pub fn end_time(&self) -> Option<f64> {
        match self.forming.end_time {
            EndTime::At(time) => Some(time),
            EndTime::EndOfLastMotion => self.end_of_last_motion(),
        }
    }

    /// The end of the last motion, or `None` when no tool moves or a prescribed motion breaks
    /// a timing rule.
    fn end_of_last_motion(&self) -> Option<f64> {
        let mut end: Option<f64> = None;
        for tool in &self.tools {
            if let Motion::Prescribed(motion) = &tool.motion {
                if !motion.has_valid_timing() {
                    return None;
                }
                let t = motion.end();
                end = Some(end.map_or(t, |e| e.max(t)));
            }
        }
        end
    }
}
