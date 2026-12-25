//! The errors of `formsim-explicit`.

use std::fmt;

use formsim_contact::{ContactError, Penetration};
use formsim_core::error::CoreError;
use formsim_core::id::{ElemId, NodeId};
use formsim_core::math::Vec3;
use formsim_element::ElementError;
use formsim_results::ResultsError;

/// An error of the explicit solver: an input that breaks a rule, nodes that start inside a
/// tool, a failure in a step, or a failure of the results writer. Each message names the cause
/// and the fix; a failure in a step also names the step, its time and the node, element or
/// tool (explicit.md, "Central differences", "Failure checks").
///
/// The errors of the element pass, the contact pass and the writer are fields, not the error's
/// [`source`](std::error::Error::source), and their messages are part of this one, so that a
/// reporter that walks the chain of causes prints each once.
///
/// Not `#[non_exhaustive]` (the owner's decision of 2026-12-23): the facade's match over the
/// variants stays exhaustive, so a new variant cannot reach a user without a message ID
/// (FS-111).
#[derive(Clone, Debug, thiserror::Error)]
pub enum ExplicitError {
    /// A stroke breaks a rule of explicit.md, "Tool motion" ([`Stroke::new`](crate::Stroke::new)).
    #[error(
        "the stroke of S = {length} mm at V = {speed} mm/s with ramps of tr = {ramp} s is not \
         valid: {rule}; correct the tool's motion"
    )]
    InvalidStroke {
        /// S as given, in mm.
        length: f64,
        /// V as given, in mm/s.
        speed: f64,
        /// tr as given, in s.
        ramp: f64,
        /// The first rule it breaks.
        rule: StrokeRule,
    },

    /// The axis of a prescribed motion has no direction: a component is not finite, or all
    /// three are zero ([`Motion::prescribed`](crate::Motion::prescribed)).
    #[error(
        "the axis {} of a prescribed motion has no direction: its components must be finite \
         and not all zero; correct the tool's motion",
        Components(.axis)
    )]
    InvalidAxis {
        /// The axis as given.
        axis: Vec3,
    },

    /// The setup breaks a rule, found before the run wrote anything.
    #[error("{0}")]
    Setup(SetupError),

    /// Nodes start inside a tool: at t = 0 their gap is below −0.01 t0 against a feature that
    /// is not on an open boundary (explicit.md, "Contact in M1", "Initial penetration"). The
    /// run stops before its first step and before it writes anything.
    #[error("{}", PenetrationList::new(*.thickness, .penetrations))]
    InitialPenetration {
        /// The blank's initial thickness t0, in mm.
        thickness: f64,
        /// Every penetration that formsim-contact's `initial_penetrations` found, in
        /// ascending node order and, for one node, in tool order.
        penetrations: Vec<Penetration>,
    },

    /// The element pass failed: an element collapsed, inverted or stopped being convex, or
    /// the material update failed at an integration point (shell.md, "Element validity").
    #[error("in step {step} (t = {time:e} s): {error}")]
    Element {
        /// The step, counted from 1.
        step: u64,
        /// The time at the end of the step, tn+1, in s.
        time: f64,
        /// The element's error, which names the element.
        error: ElementError,
    },

    /// An element's time step Δte = Ls/c at xn+1 is not a finite number above 0.
    #[error(
        "in step {step} (t = {time:e} s), element {} got the time step {time_step:e} s, which \
         is not a finite number above 0: the simulation diverged; lower the time-step factor, \
         and report it as a bug in FormSim if the model is valid",
        .element.0
    )]
    ElementTimeStep {
        /// The step, counted from 1.
        step: u64,
        /// The time at the end of the step, in s.
        time: f64,
        /// The lowest such element.
        element: ElemId,
        /// Its Δte, in s.
        time_step: f64,
    },

    /// The next time step fell below 1 % of the first: an element is collapsing
    /// (explicit.md, "Central differences", "Failure checks").
    #[error(
        "in step {step} (t = {time:e} s), the time step fell to {time_step:e} s, below 1 % of \
         the first step ({first:e} s), at element {}: the element is collapsing; refine the \
         mesh there or lower the tool speed",
        .element.0
    )]
    TimeStepCollapse {
        /// The step, counted from 1.
        step: u64,
        /// The time at the end of the step, in s.
        time: f64,
        /// The element with the smallest Δte, the lowest one among equals.
        element: ElemId,
        /// The next step Δtn+3/2, in s.
        time_step: f64,
        /// The first step Δt1/2, in s.
        first: f64,
    },

    /// The contact pass failed: a node crossed a tool surface. Its other error, a position
    /// that is not finite, does not reach a run: the setup checks the mesh's positions, and in
    /// a step the element pass fails on such a position first.
    #[error("in step {step} (t = {time:e} s): {error}")]
    Contact {
        /// The step, counted from 1; 0 for the pass at the start.
        step: u64,
        /// The time at the end of the step, in s; 0 at the start.
        time: f64,
        /// The contact pass's error, which names the node, and for a crossing the tool.
        error: ContactError,
    },

    /// A node's acceleration an+1 or ω̇n+1 is not a finite number (explicit.md, "Central
    /// differences", "Failure checks").
    #[error(
        "in step {step} (t = {time:e} s), node {} got an acceleration that is not a finite \
         number: the simulation diverged; lower the time-step factor, and report it as a bug \
         in FormSim if the model is valid",
        .node.0
    )]
    Acceleration {
        /// The step, counted from 1; 0 for a0 at the start.
        step: u64,
        /// The time at the end of the step, in s; 0 at the start.
        time: f64,
        /// The lowest such node.
        node: NodeId,
    },

    /// The results writer failed. The records it wrote before stay readable.
    #[error("{0}")]
    Results(ResultsError),
}

/// A rule of a stroke (explicit.md, "Tool motion"), checked by [`Stroke::new`](crate::Stroke::new)
/// in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrokeRule {
    /// S must be a finite number above 0.
    LengthNotPositive,
    /// V must be a finite number above 0.
    SpeedNotPositive,
    /// tr must be a finite number of at least 0; 0 means no ramps.
    RampNegative,
    /// S >= V·tr: the stroke must be at least as long as its two ramps.
    ShorterThanRamps,
    /// T = S/V + tr must be a finite number above 0; only extreme values break it, where S/V
    /// overflows, or underflows to 0 with tr = 0.
    EndOutOfRange,
}

impl fmt::Display for StrokeRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::LengthNotPositive => "the stroke length S must be a finite number above 0",
            Self::SpeedNotPositive => "the speed V must be a finite number above 0",
            Self::RampNegative => {
                "the ramp time tr must be a finite number of at least 0 (0 means no ramps)"
            }
            Self::ShorterThanRamps => {
                "the stroke must be at least as long as its two ramps, S >= V·tr"
            }
            Self::EndOutOfRange => "its end T = S/V + tr must be a finite number above 0",
        })
    }
}

/// A rule of a [`FormingSetup`](crate::FormingSetup) that the setup breaks, found by
/// [`Solver::new`](crate::Solver::new) before the first step.
///
/// Not `#[non_exhaustive]`, for the same reason as [`ExplicitError`].
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum SetupError {
    /// The mesh has no elements.
    #[error("the blank's mesh has no elements, so there is nothing to simulate: mesh the blank")]
    NoElements,

    /// A node's coordinate is not finite.
    #[error(
        "node {} of the blank has a coordinate that is not a finite number: re-mesh the blank",
        .node.0
    )]
    NodeNotFinite {
        /// The lowest such node.
        node: NodeId,
    },

    /// An element names a node that the mesh does not have.
    #[error(
        "element {} names node {}, but the blank has {nodes} nodes: re-mesh the blank; if \
         FormSim made the mesh, report this as a bug in FormSim",
        .element.0,
        .node.0
    )]
    ElementNodeOutOfRange {
        /// The lowest such element.
        element: ElemId,
        /// Its first node out of range.
        node: NodeId,
        /// The number of nodes.
        nodes: usize,
    },

    /// A node belongs to no element, so it has no mass.
    #[error(
        "node {} belongs to no element, so it has no mass: re-mesh the blank; if FormSim made \
         the mesh, report this as a bug in FormSim",
        .node.0
    )]
    NodeWithoutElement {
        /// The lowest such node.
        node: NodeId,
    },

    /// An element has no frame at the start: its diagonals are parallel or its side from node
    /// 1 to node 2 has no length in its plane.
    #[error(
        "element {} has no area at the start (its diagonals are parallel, or its side from \
         node 1 to node 2 has no length in its plane): re-mesh the blank",
        .element.0
    )]
    ElementDegenerate {
        /// The lowest such element.
        element: ElemId,
    },

    /// A corner Jacobian of an element is not positive at the start (shell.md, "Element
    /// validity"): the element is not convex, or its sides cross. The frame comes from the
    /// element's own diagonals, so an element numbered clockwise is not caught here: its
    /// normal points the other way.
    #[error(
        "element {} is not convex at the start, or its sides cross: the Jacobian at its corner \
         {corner} (counted from 0) is {jacobian:e} mm²; re-mesh the blank",
        .element.0
    )]
    ElementInverted {
        /// The lowest such element.
        element: ElemId,
        /// Its first such corner, counted from 0.
        corner: usize,
        /// That corner's Jacobian, in mm².
        jacobian: f64,
    },

    /// An element's time step Δte = Ls/c at the start is not a finite number above 0.
    #[error(
        "element {} has the time step {time_step:e} s at the start, which is not a finite \
         number above 0: the density and Young's modulus give a wave speed \
         c = √(E/(ρ(1 − ν²))) that is not finite; check their units (density in t/mm³, E in \
         MPa)",
        .element.0
    )]
    ElementTimeStep {
        /// The lowest such element.
        element: ElemId,
        /// Its Δte, in s.
        time_step: f64,
    },

    /// The initial thickness is not a finite number above 0.
    #[error(
        "the blank's thickness t0 = {value} mm is not valid: it must be a finite number above 0"
    )]
    Thickness {
        /// t0 as given, in mm.
        value: f64,
    },

    /// The density is not a finite number above 0.
    #[error(
        "the density {value} t/mm³ is not valid: it must be a finite number above 0 (steel: \
         7.85e-9 t/mm³)"
    )]
    Density {
        /// ρ as given, in t/mm³.
        value: f64,
    },

    /// The time-step factor lies outside (0, 1].
    #[error(
        "the time-step factor {value} is not valid: it must be above 0 and at most 1 (the \
         default is 0.9)"
    )]
    TimeStepFactor {
        /// The factor as given.
        value: f64,
    },

    /// The end time is not a finite number above 0.
    #[error("the end time {value} s is not valid: it must be a finite number above 0")]
    EndTime {
        /// The end time as given, in s.
        value: f64,
    },

    /// An output time does not lie from 0 to the end time.
    #[error(
        "output time {index} (counted from 0), {value} s, is not valid: it must be a finite \
         number from 0 to the end time, {end_time} s"
    )]
    OutputTime {
        /// The first such output time, counted from 0.
        index: usize,
        /// Its value as given, in s.
        value: f64,
        /// The end time, in s.
        end_time: f64,
    },

    /// A clamp names a node that the mesh does not have.
    #[error(
        "clamp {index} (counted from 0) names node {}, but the blank has {nodes} nodes: \
         correct the clamped nodes",
        .node.0
    )]
    ClampOutOfRange {
        /// The first such clamp, counted from 0.
        index: usize,
        /// The node it names.
        node: NodeId,
        /// The number of nodes.
        nodes: usize,
    },

    /// The axis of a tool's prescribed motion is not a unit vector: its length is not 1 within
    /// 1e-12, or not finite (explicit.md, "Tool motion"). [`Motion::prescribed`] normalises
    /// the axis, but the enum's fields are public.
    ///
    /// [`Motion::prescribed`]: crate::Motion::prescribed
    #[error(
        "the axis {} of tool {tool} (counted from 0) has the length {}, but it must be a unit \
         vector, of length 1 within 1e-12: build the motion with Motion::prescribed, which \
         normalises the axis",
        Components(.axis),
        .axis.norm()
    )]
    ToolAxis {
        /// The first such tool, counted from 0.
        tool: usize,
        /// Its axis, as given.
        axis: Vec3,
    },

    /// The first time step Δt1/2 = factor · min Δte(x0) is not a normal number above 0: the
    /// factor is so small that the product underflows, and the time would not advance.
    #[error(
        "the first time step Δt1/2, the time-step factor {factor:e} times the smallest element \
         time step {smallest:e} s, is {time_step:e} s, which is not a normal number above 0, \
         so the time would not advance: raise the time-step factor (the default is 0.9)"
    )]
    FirstTimeStep {
        /// The time-step factor as given.
        factor: f64,
        /// The smallest Δte at x0, in s.
        smallest: f64,
        /// Their product, in s.
        time_step: f64,
    },

    /// The start option does not have one entry per node.
    #[error(
        "the initial velocities have {found} entries for {nodes} nodes: give one per node, or \
         none for a blank at rest"
    )]
    InitialVelocityCount {
        /// The number of entries given.
        found: usize,
        /// The number of nodes.
        nodes: usize,
    },

    /// A node's initial velocity or angular velocity has a component that is not finite.
    #[error(
        "the initial velocity or angular velocity of node {} has a component that is not \
         finite: give finite velocities",
        .node.0
    )]
    InitialVelocity {
        /// The lowest such node.
        node: NodeId,
    },

    /// The mesh has more nodes, or more slots (four per element), than 32-bit IDs can number.
    #[error("{0}")]
    TooLarge(CoreError),
}

impl From<SetupError> for ExplicitError {
    fn from(error: SetupError) -> Self {
        Self::Setup(error)
    }
}

/// A vector as (x, y, z), for messages.
struct Components<'a>(&'a Vec3);

impl fmt::Display for Components<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {}, {})", self.0.x, self.0.y, self.0.z)
    }
}

/// The most nodes that the message of [`ExplicitError::InitialPenetration`] lists in one
/// group; the error itself keeps them all.
const LISTED_NODES: usize = 10;

/// The message of [`ExplicitError::InitialPenetration`]: the nodes in two groups per tool,
/// each with its own fix (explicit.md, "Contact in M1", "Initial penetration"). A gap below
/// −t0/2 puts the node's mid-surface behind the tool's surface; a gap from −t0/2 to −0.01 t0
/// puts the blank within half its thickness of the tool.
struct PenetrationList<'a> {
    thickness: f64,
    penetrations: &'a [Penetration],
}

impl<'a> PenetrationList<'a> {
    fn new(thickness: f64, penetrations: &'a [Penetration]) -> Self {
        Self {
            thickness,
            penetrations,
        }
    }
}

impl fmt::Display for PenetrationList<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let half = 0.5 * self.thickness;
        write!(
            f,
            "the blank starts inside a tool, which penalty contact cannot resolve, so the run \
             did not start:"
        )?;
        let mut tools: Vec<_> = self.penetrations.iter().map(|p| p.tool).collect();
        tools.sort_unstable();
        tools.dedup();
        let mut first = true;
        for tool in tools {
            for behind in [true, false] {
                let group: Vec<&Penetration> = self
                    .penetrations
                    .iter()
                    .filter(|p| p.tool == tool && (p.gap < -half) == behind)
                    .collect();
                if group.is_empty() {
                    continue;
                }
                f.write_str(if first { " " } else { "; " })?;
                first = false;
                let lowest = group.iter().map(|p| p.gap).fold(f64::INFINITY, f64::min);
                write!(f, "{} ", if group.len() == 1 { "node" } else { "nodes" })?;
                for (i, p) in group.iter().take(LISTED_NODES).enumerate() {
                    write!(f, "{}{}", if i == 0 { "" } else { ", " }, p.node.0)?;
                }
                if group.len() > LISTED_NODES {
                    write!(f, " and {} more", group.len() - LISTED_NODES)?;
                }
                let verb = if group.len() == 1 { "lies" } else { "lie" };
                if behind {
                    write!(
                        f,
                        " {verb} behind the surface of tool {} (gap down to {lowest:e} mm, below \
                         −t0/2 = {:e} mm): check the tool's normals and its position",
                        tool.0, -half
                    )?;
                } else {
                    write!(
                        f,
                        " {verb} within half the blank's thickness of tool {} (gap down to \
                         {lowest:e} mm, below −0.01 t0 = {:e} mm): move the tool or the blank \
                         apart",
                        tool.0,
                        -0.01 * self.thickness
                    )?;
                }
            }
        }
        Ok(())
    }
}
