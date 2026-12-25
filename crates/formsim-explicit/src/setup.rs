//! What a forming run needs, in solver terms, and its validation before the first step.

use formsim_core::id::{ElemId, NodeId};
use formsim_core::math::Vec3;
use formsim_core::par::Adjacency;
use formsim_element::{Geometry, ShellParams, time_steps};
use formsim_geom::TriMesh;
use formsim_material::VonMises;
use formsim_mesh::QuadMesh;
use rayon::prelude::*;

use crate::{Motion, SetupError};

/// Everything a forming run needs, in solver terms (explicit.md): the blank's mesh, thickness,
/// density, material and shell parameters, the clamped degrees of freedom, the rigid tools
/// with their motions, the end time, the time-step factor and the output times.
///
/// FS-111 maps a project to it. [`Solver::new`](crate::Solver::new) and [`run`](crate::run)
/// check it before the first step and before they write anything ([`SetupError`]).
#[derive(Clone, Debug)]
pub struct FormingSetup {
    /// The blank's mesh at t = 0, in mm: quadrilaterals whose nodes are counterclockwise about
    /// the blank's normal (mesh.md, "Conventions"), as formsim-mesh makes them. Every node
    /// belongs to an element.
    pub mesh: QuadMesh,
    /// The blank's initial thickness t0, in mm, the same in every element.
    pub thickness: f64,
    /// The density ρ, in t/mm³.
    pub density: f64,
    /// The material.
    pub material: VonMises,
    /// The integration points through the thickness and the hourglass coefficients.
    pub shell: ShellParams,
    /// The clamped degrees of freedom. A node may appear more than once: a degree of freedom
    /// is clamped if any of the node's clamps clamps it.
    pub clamps: Vec<Clamp>,
    /// The rigid tools, numbered from 0 in this order in the results.
    pub tools: Vec<Tool>,
    /// The end time tend, in s: the run ends at the first step whose time reaches it
    /// (explicit.md, "Central differences", step 11).
    pub end_time: f64,
    /// The time-step factor: each step is the factor times the smallest Δte of the elements,
    /// above 0 and at most 1. SPEC.md's default is 0.9.
    pub time_step_factor: f64,
    /// The times of the states between the start and the end, in s, each from 0 to the end
    /// time, in any order. Each gives the state of the first step at or after it, once per
    /// step; the run also writes the states at t = 0 and at the end (explicit.md, "Output").
    pub output_times: Vec<f64>,
    /// The start option: each node's velocity v0 and angular velocity ω0 at t = 0, one entry
    /// per node, for tests of energy and stability; `None` starts the blank at rest, as
    /// forming does. The project file does not expose it. A clamped degree of freedom starts
    /// at 0, whatever its entry.
    pub initial_velocities: Option<Vec<NodeVelocity>>,
}

/// One node's entry of the start option ([`FormingSetup::initial_velocities`]): its velocity
/// and angular velocity at t = 0.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NodeVelocity {
    /// The velocity v0, in mm/s.
    pub velocity: Vec3,
    /// The angular velocity ω0, in rad/s, in global components by the right-hand rule
    /// (shell.md, "Nodal variables and element state").
    pub angular_velocity: Vec3,
}

impl NodeVelocity {
    /// A node that translates at `velocity`, in mm/s, and does not turn: ω0 = 0.
    pub fn translation(velocity: Vec3) -> Self {
        Self {
            velocity,
            angular_velocity: Vec3::zeros(),
        }
    }
}

/// The clamped degrees of freedom of one node: their velocities and accelerations stay
/// exactly zero (explicit.md, "Central differences", step 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clamp {
    /// The node.
    pub node: NodeId,
    /// Which of its degrees of freedom are clamped.
    pub fixed: Fixed,
}

/// Which degrees of freedom of a node a [`Clamp`] clamps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fixed {
    /// The three translations; the rotations stay free.
    Translations,
    /// The three translations and the three rotations.
    All,
}

/// A rigid tool: its surface and its motion (ADR-0004).
#[derive(Clone, Debug)]
pub struct Tool {
    /// The tool's name, as the user knows it, for example `"punch"`; the results list it.
    pub name: String,
    /// The surface in the tool's own frame, in mm, with its normals toward the blank
    /// (FS-107). The tool's position at time t is `motion.translation(t)`.
    pub mesh: TriMesh,
    /// How the tool moves.
    pub motion: Motion,
}

/// What the validation derives from a valid setup.
pub(crate) struct Checked {
    /// The node-to-slot table of the gather, slot 4e + I for node I of element e.
    pub adjacency: Adjacency,
    /// The first step Δt1/2 = factor · min Δte(x0), in s: a normal number above 0.
    pub first_time_step: f64,
    /// The nodes whose translations are clamped, ascending.
    pub fixed_translations: Vec<usize>,
    /// The nodes whose rotations are clamped, ascending.
    pub fixed_rotations: Vec<usize>,
}

/// Checks `setup` against the rules of [`SetupError`], in this order: the scalars, the mesh,
/// the elements at x0, the first time step, the output times, the clamps, the tools and the
/// start option. Returns the first rule broken.
pub(crate) fn check(setup: &FormingSetup) -> Result<Checked, SetupError> {
    check_scalars(setup)?;
    let adjacency = check_mesh(&setup.mesh)?;
    let time_steps = check_elements(setup)?;
    let first_time_step = check_first_time_step(&time_steps, setup.time_step_factor)?;
    check_output_times(&setup.output_times, setup.end_time)?;
    let n_nodes = setup.mesh.nodes.len();
    let (fixed_translations, fixed_rotations) = check_clamps(&setup.clamps, n_nodes)?;
    check_tools(&setup.tools)?;
    check_initial_velocities(setup.initial_velocities.as_deref(), n_nodes)?;
    Ok(Checked {
        adjacency,
        first_time_step,
        fixed_translations,
        fixed_rotations,
    })
}

/// Whether `value` is a finite number above 0.
fn positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

/// Whether all three components are finite.
pub(crate) fn finite(v: &Vec3) -> bool {
    v.x.is_finite() && v.y.is_finite() && v.z.is_finite()
}

fn check_scalars(setup: &FormingSetup) -> Result<(), SetupError> {
    if !positive(setup.thickness) {
        return Err(SetupError::Thickness {
            value: setup.thickness,
        });
    }
    if !positive(setup.density) {
        return Err(SetupError::Density {
            value: setup.density,
        });
    }
    let factor = setup.time_step_factor;
    if !(factor > 0.0 && factor <= 1.0) {
        return Err(SetupError::TimeStepFactor { value: factor });
    }
    if !positive(setup.end_time) {
        return Err(SetupError::EndTime {
            value: setup.end_time,
        });
    }
    Ok(())
}

/// The node-to-slot table of a mesh whose nodes are finite, whose elements name existing
/// nodes, and whose nodes each belong to an element.
fn check_mesh(mesh: &QuadMesh) -> Result<Adjacency, SetupError> {
    if mesh.elements.is_empty() {
        return Err(SetupError::NoElements);
    }
    let n_nodes = mesh.nodes.len();
    if let Some(last) = n_nodes.checked_sub(1) {
        NodeId::try_from_index(last).map_err(SetupError::TooLarge)?;
    }
    if let Some(node) = mesh.nodes.iter().position(|x| !finite(x)) {
        return Err(SetupError::NodeNotFinite {
            node: node_id(node),
        });
    }
    for (e, element) in mesh.elements.iter().enumerate() {
        if let Some(&node) = element.iter().find(|node| node.index() >= n_nodes) {
            return Err(SetupError::ElementNodeOutOfRange {
                element: element_id(e),
                node,
                nodes: n_nodes,
            });
        }
    }
    let slot_nodes: Vec<NodeId> = mesh.elements.iter().flatten().copied().collect();
    let adjacency =
        Adjacency::from_slot_nodes(n_nodes, &slot_nodes).map_err(SetupError::TooLarge)?;
    if let Some(node) = (0..n_nodes).find(|&n| adjacency.slots_of(node_id(n)).is_empty()) {
        return Err(SetupError::NodeWithoutElement {
            node: node_id(node),
        });
    }
    Ok(adjacency)
}

/// Each element's Δte at x0, after checking that every element has a frame and positive
/// corner Jacobians there (shell.md, "Element validity") and a Δte that is a finite number
/// above 0.
fn check_elements(setup: &FormingSetup) -> Result<Vec<f64>, SetupError> {
    let mesh = &setup.mesh;
    let invalid = mesh
        .elements
        .par_iter()
        .enumerate()
        .find_map_first(|(e, element)| {
            let x = element.map(|node| mesh.nodes[node.index()]);
            let Some(geometry) = Geometry::new(&x) else {
                return Some(SetupError::ElementDegenerate {
                    element: element_id(e),
                });
            };
            let jacobians = geometry.corner_jacobians();
            // A Jacobian that is NaN is not positive either.
            let corner = jacobians.iter().position(|&j| j.is_nan() || j <= 0.0)?;
            Some(SetupError::ElementInverted {
                element: element_id(e),
                corner,
                jacobian: jacobians[corner],
            })
        });
    if let Some(error) = invalid {
        return Err(error);
    }
    let mut dte = vec![0.0; mesh.elements.len()];
    time_steps(
        &mesh.nodes,
        &mesh.elements,
        &setup.material.elastic,
        setup.density,
        &mut dte,
    );
    if let Some(e) = dte.iter().position(|&dt| !positive(dt)) {
        return Err(SetupError::ElementTimeStep {
            element: element_id(e),
            time_step: dte[e],
        });
    }
    Ok(dte)
}

/// The first step Δt1/2 = factor · min Δte(x0) (explicit.md, "Central differences", "Start"),
/// which must be a normal number above 0: a factor so small that the product is 0 or
/// subnormal would keep the time from advancing, and the check of the collapsing time step,
/// Δt < 0.01 Δt1/2, could not fire.
fn check_first_time_step(time_steps: &[f64], factor: f64) -> Result<f64, SetupError> {
    let smallest = time_steps.iter().copied().fold(f64::INFINITY, f64::min);
    let time_step = factor * smallest;
    if !(time_step.is_normal() && time_step > 0.0) {
        return Err(SetupError::FirstTimeStep {
            factor,
            smallest,
            time_step,
        });
    }
    Ok(time_step)
}

/// Each output time lies from 0 to the end time.
fn check_output_times(times: &[f64], end_time: f64) -> Result<(), SetupError> {
    match times
        .iter()
        .position(|&t| !(t.is_finite() && (0.0..=end_time).contains(&t)))
    {
        Some(index) => Err(SetupError::OutputTime {
            index,
            value: times[index],
            end_time,
        }),
        None => Ok(()),
    }
}

/// The nodes whose translations, and those whose rotations, are clamped, each ascending and
/// once.
fn check_clamps(clamps: &[Clamp], n_nodes: usize) -> Result<(Vec<usize>, Vec<usize>), SetupError> {
    if let Some(index) = clamps.iter().position(|c| c.node.index() >= n_nodes) {
        return Err(SetupError::ClampOutOfRange {
            index,
            node: clamps[index].node,
            nodes: n_nodes,
        });
    }
    let mut translations: Vec<usize> = clamps.iter().map(|c| c.node.index()).collect();
    let mut rotations: Vec<usize> = clamps
        .iter()
        .filter(|c| c.fixed == Fixed::All)
        .map(|c| c.node.index())
        .collect();
    for nodes in [&mut translations, &mut rotations] {
        nodes.sort_unstable();
        nodes.dedup();
    }
    Ok((translations, rotations))
}

/// How far the length of a prescribed motion's axis may lie from 1.
const AXIS_TOLERANCE: f64 = 1e-12;

/// A prescribed motion's axis must be a unit vector, of length 1 within 1e-12 (explicit.md,
/// "Tool motion"): [`Motion::prescribed`] normalises it, but the enum's fields are public. A
/// longer axis would move the tool by more than the stroke that the histories record. The
/// check also bounds |s(t) a| by S (1 + 1e-12), so the translations stay finite: the contact
/// pass panics on one that is not.
fn check_tools(tools: &[Tool]) -> Result<(), SetupError> {
    for (tool, t) in tools.iter().enumerate() {
        if let Motion::Prescribed { axis, .. } = t.motion {
            // A NaN length fails the comparison, and an axis that overflows has the length ∞.
            let unit = (axis.norm() - 1.0).abs() <= AXIS_TOLERANCE;
            if !unit {
                return Err(SetupError::ToolAxis { tool, axis });
            }
        }
    }
    Ok(())
}

/// The start option has one entry per node, each finite.
fn check_initial_velocities(
    start: Option<&[NodeVelocity]>,
    n_nodes: usize,
) -> Result<(), SetupError> {
    let Some(start) = start else {
        return Ok(());
    };
    if start.len() != n_nodes {
        return Err(SetupError::InitialVelocityCount {
            found: start.len(),
            nodes: n_nodes,
        });
    }
    if let Some(node) = start
        .iter()
        .position(|v| !(finite(&v.velocity) && finite(&v.angular_velocity)))
    {
        return Err(SetupError::InitialVelocity {
            node: node_id(node),
        });
    }
    Ok(())
}

/// The ID of node `n` of a checked mesh, whose node count fits in a NodeId.
pub(crate) fn node_id(n: usize) -> NodeId {
    NodeId::try_from_index(n).expect("the nodes of a checked mesh fit in a NodeId")
}

/// The ID of element `e` of a checked mesh, which has at most 2³⁰ elements: four slots each
/// in a slot table of u32.
pub(crate) fn element_id(e: usize) -> ElemId {
    ElemId::try_from_index(e).expect("the elements of a checked mesh fit in an ElemId")
}
