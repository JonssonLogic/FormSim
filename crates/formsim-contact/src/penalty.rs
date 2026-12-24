//! The penalty contact of M1 (explicit.md, "Contact in M1").

use formsim_core::id::{NodeId, ToolId};
use formsim_core::math::Vec3;
use formsim_core::par::ordered_sum_n;
use rayon::prelude::*;

use crate::{ContactError, ContactTool};

/// The results of the contact pass, and its working memory. They are sized once, for a mesh
/// and a tool count, so that the pass allocates nothing per node in the time loop: only the
/// chunk sums of [`ordered_sum_n`](formsim_core::par::ordered_sum_n), one per 1024 nodes and
/// tool.
///
/// After a pass that returned `Ok`, it holds each node's force from each tool
/// ([`force`](Self::force)), each node's total ([`node_forces`](Self::node_forces)) and each
/// tool's total ([`tool_forces`](Self::tool_forces)), in N. Before the first pass, every force
/// is zero.
#[derive(Clone, Debug)]
pub struct ContactForces {
    n_tools: usize,
    /// The force of tool T on node a at a·n_tools + T: node-major, so that
    /// `par_chunks_mut(n_tools)` gives each node its own slice.
    per_tool: Vec<Vec3>,
    /// Each node's total.
    nodes: Vec<Vec3>,
    /// Each tool's total.
    tools: Vec<Vec3>,
}

impl ContactForces {
    /// The forces of `n_nodes` nodes and `n_tools` tools, all zero.
    pub fn new(n_nodes: usize, n_tools: usize) -> ContactForces {
        ContactForces {
            n_tools,
            per_tool: vec![Vec3::zeros(); n_nodes * n_tools],
            nodes: vec![Vec3::zeros(); n_nodes],
            tools: vec![Vec3::zeros(); n_tools],
        }
    }

    /// Each node's total contact force, in node order.
    pub fn node_forces(&self) -> &[Vec3] {
        &self.nodes
    }

    /// Each tool's total force on the blank, in tool order. The force on the tool is its
    /// negative.
    pub fn tool_forces(&self) -> &[Vec3] {
        &self.tools
    }

    /// The force of `tool` on `node`: the zero vector where they had no contact.
    ///
    /// # Panics
    ///
    /// If `node` or `tool` is not below the count that [`new`](Self::new) got.
    pub fn force(&self, node: NodeId, tool: ToolId) -> Vec3 {
        assert!(
            node.index() < self.nodes.len() && tool.index() < self.n_tools,
            "ContactForces::force: node {} and tool {} must be below {} and {}",
            node.0,
            tool.0,
            self.nodes.len(),
            self.n_tools
        );
        self.per_tool[node.index() * self.n_tools + tool.index()]
    }
}

/// The contact pass at one time (explicit.md, "Contact in M1"), in parallel over the nodes.
///
/// `nodes` are the blank's node positions x in mm, and `masses` their lumped masses m in t.
/// `t0` is the blank's initial thickness in mm, and `dt_next` the time step Δt in s that
/// follows the pass (explicit.md, "Central differences"). `tools[T]` is tool T. For each node
/// a, and each tool T in tool order:
///
/// 1. **Closest point:** the query point is q = xa − `translation`, the node in the tool's own
///    frame. `surface.bvh().closest(surface.mesh(), q, t0)` gives the closest point p within
///    the radius t0, with its triangle and feature. Without one, the node has no contact with
///    T. The normal n is the feature's, from
///    [`TriMesh::feature_normal`](formsim_geom::TriMesh::feature_normal), oriented from the
///    tool toward the blank.
/// 2. **Open boundary:** if [`TriMesh::on_boundary`](formsim_geom::TriMesh::on_boundary)
///    holds for the feature, the node has no contact with T. This rule comes before step 3:
///    a node beside an open edge is not behind the surface, wherever it lies.
/// 3. **Crossing:** d = (q − p)·n. If d < 0, the node's mid-surface has passed through the
///    surface: [`ContactError::Crossing`]. d = 0 is not a crossing.
/// 4. **Gap:** g = d − t0/2.
/// 5. **Force:** if g < 0, the force of T on the node is fa,T = −k g n, with
///    k = 0.1 ma/Δt² computed as `0.1 * mass / (dt_next * dt_next)` and the force as
///    `n * (-k * g)`. Otherwise it is the zero vector.
///
/// A node farther than t0 from a tool has no contact with it, on either side of the surface:
/// a node behind the surface by more than t0 goes unseen. The time step keeps nodes from
/// getting there (explicit.md, "Contact in M1", step 1).
///
/// The pass overwrites `forces` with:
///
/// - **per tool:** each fa,T, and the zero vector (+0.0 in each component) where node a has
///   no contact with T;
/// - **per node:** the node's total, the zero vector (+0.0 in each component) plus fa,0,
///   fa,1, …, added in tool order;
/// - **per tool total:** the force of tool T on the blank, Σa fa,T, computed with
///   [`ordered_sum_n`](formsim_core::par::ordered_sum_n) over the nodes in node order.
///
/// With no tools, every node total is the zero vector, +0.0 in each component, there are no
/// tool totals, and [`ContactError::NotFinite`] is still checked. With no nodes, each tool
/// total is the zero vector, +0.0 in each component.
///
/// Each node reads only its own position and mass, and writes only its own entries; the tool
/// totals are ordered sums. So every result is bit-identical for any number of threads
/// (ADR-0005). The pass runs in the caller's rayon pool. It allocates nothing apart from the
/// chunk sums of `ordered_sum_n`. Hot code: the explicit loop calls it in every time step.
///
/// `dt_next` must be finite and positive, and each mass finite and positive. The pass does
/// not check them: they come from the element's lumped masses and time step (FS-105), and a
/// NaN in them makes the positions NaN, which the next pass reports as
/// [`ContactError::NotFinite`].
///
/// # Errors
///
/// The failure of the lowest failing node, so that the report does not depend on the number
/// of threads. Within a node, in this order:
///
/// 1. [`ContactError::NotFinite`] if a coordinate of its position is NaN or infinite. This is
///    checked before any query, since the query would find nothing for such a node.
/// 2. [`ContactError::Crossing`] for the first tool, in tool order, that it has crossed, with
///    d as `distance`.
///
/// After an error, `forces` holds unspecified values: the caller ends the run.
///
/// # Panics
///
/// Before the loop, with a message that starts with `contact_pass:`, if:
///
/// - `masses` does not have one entry per node;
/// - `forces` was made for another number of nodes or tools;
/// - `t0` is not finite and positive;
/// - a tool's translation is not finite.
///
/// These are bugs in the caller. The caller computes the translations anew in each step
/// (FS-106), and a translation or a `t0` that is not finite would make every query find
/// nothing: the run would go on without contact and without an error.
pub fn contact_pass(
    nodes: &[Vec3],
    masses: &[f64],
    t0: f64,
    dt_next: f64,
    tools: &[ContactTool<'_>],
    forces: &mut ContactForces,
) -> Result<(), ContactError> {
    assert!(
        masses.len() == nodes.len(),
        "contact_pass: {} masses for {} nodes; there must be one mass per node",
        masses.len(),
        nodes.len()
    );
    assert!(
        forces.nodes.len() == nodes.len() && forces.n_tools == tools.len(),
        "contact_pass: the forces were made for {} nodes and {} tools, but the pass has {} \
         nodes and {} tools",
        forces.nodes.len(),
        forces.n_tools,
        nodes.len(),
        tools.len()
    );
    assert!(
        t0.is_finite() && t0 > 0.0,
        "contact_pass: the thickness t0 must be finite and positive, not {t0}"
    );
    check_translations("contact_pass", tools);

    let n_tools = tools.len();
    let failure = if n_tools == 0 {
        // par_chunks_mut(0) panics: there is no per-tool storage, and every total is zero.
        forces
            .nodes
            .par_iter_mut()
            .enumerate()
            .map(|(a, total)| {
                *total = Vec3::zeros();
                check_finite(a, nodes[a])
            })
            .reduce(|| None, lowest_node)
    } else {
        forces
            .per_tool
            .par_chunks_mut(n_tools)
            .zip(forces.nodes.par_iter_mut())
            .enumerate()
            .map(|(a, (per_tool, total))| {
                let k = 0.1 * masses[a] / (dt_next * dt_next);
                node_forces(nodes[a], a, k, t0, tools, per_tool, total).err()
            })
            .reduce(|| None, lowest_node)
    };
    if let Some(error) = failure {
        return Err(error);
    }

    for (t, tool_total) in forces.tools.iter_mut().enumerate() {
        let per_tool = &forces.per_tool;
        let [x, y, z] = ordered_sum_n(nodes.len(), |a| {
            let f = per_tool[a * n_tools + t];
            [f.x, f.y, f.z]
        });
        *tool_total = Vec3::new(x, y, z);
    }
    Ok(())
}

/// Panics, with a message that starts with `who:`, if a tool's translation is not finite; it
/// names the first such tool and its translation.
fn check_translations(who: &str, tools: &[ContactTool<'_>]) {
    if let Some((t, tool)) = tools
        .iter()
        .enumerate()
        .find(|(_, tool)| !is_finite(tool.translation))
    {
        panic!(
            "{who}: the translation of tool {t} must be finite, not {:?}",
            tool.translation
        );
    }
}

/// Whether all three components are finite.
fn is_finite(v: Vec3) -> bool {
    v.x.is_finite() && v.y.is_finite() && v.z.is_finite()
}

/// The error for node `a` if its position is not finite.
fn check_finite(a: usize, x: Vec3) -> Option<ContactError> {
    (!is_finite(x)).then(|| ContactError::NotFinite { node: node_id(a) })
}

/// The node of an error.
fn error_node(error: &ContactError) -> NodeId {
    match *error {
        ContactError::Crossing { node, .. } | ContactError::NotFinite { node } => node,
    }
}

/// The failure of the lower node. Associative, so the reduction does not depend on how rayon
/// splits the nodes.
fn lowest_node(a: Option<ContactError>, b: Option<ContactError>) -> Option<ContactError> {
    match (a, b) {
        (Some(a), Some(b)) => Some(if error_node(&b) < error_node(&a) {
            b
        } else {
            a
        }),
        (a, None) => a,
        (None, b) => b,
    }
}

/// Steps 1 and 2 for one node against one tool: the normal n of the closest feature within
/// `radius` and d = (q − p)·n, or `None` where the node has no contact (nothing within the
/// radius, or the feature is on an open boundary).
fn query(tool: &ContactTool<'_>, x: Vec3, radius: f64) -> Option<(Vec3, f64)> {
    let surface = tool.surface;
    let mesh = surface.mesh();
    let q = x - tool.translation;
    let hit = surface.bvh().closest(mesh, q, radius)?;
    if mesh.on_boundary(hit.triangle, hit.feature) {
        return None;
    }
    let n = mesh.feature_normal(hit.triangle, hit.feature);
    Some((n, (q - hit.point).dot(&n)))
}

/// One node against all tools: writes its per-tool forces and its total, or returns its
/// failure.
fn node_forces(
    x: Vec3,
    a: usize,
    k: f64,
    t0: f64,
    tools: &[ContactTool<'_>],
    per_tool: &mut [Vec3],
    total: &mut Vec3,
) -> Result<(), ContactError> {
    if let Some(error) = check_finite(a, x) {
        return Err(error);
    }
    let mut sum = Vec3::zeros();
    for (t, (tool, slot)) in tools.iter().zip(per_tool.iter_mut()).enumerate() {
        *slot = Vec3::zeros();
        let Some((n, d)) = query(tool, x, t0) else {
            continue;
        };
        if d < 0.0 {
            return Err(ContactError::Crossing {
                node: node_id(a),
                tool: tool_id(t),
                distance: d,
            });
        }
        let g = d - t0 / 2.0;
        if g < 0.0 {
            *slot = n * (-k * g);
        }
        sum += *slot;
    }
    *total = sum;
    Ok(())
}

/// A node that starts inside a tool (explicit.md, "Contact in M1", "Initial penetration").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Penetration {
    /// The node.
    pub node: NodeId,
    /// The tool.
    pub tool: ToolId,
    /// The gap g = (q − p)·n − t0/2 in mm, below −0.01 t0.
    pub gap: f64,
}

/// The nodes that start inside a tool, for the check at t = 0 (explicit.md, "Contact in M1",
/// "Initial penetration").
///
/// For each node and each tool, steps 1, 2 and 4 of [`contact_pass`] run with an infinite
/// query radius, so that a node deep inside a tool is found too:
///
/// - A node with g < −0.01 t0 against a feature that is not on an open boundary is listed,
///   once for each such tool. The threshold is computed as `-0.01 * t0`, and a node exactly
///   at it is not listed.
/// - A node behind the surface (d < 0) is listed as a penetration, with its gap. At t = 0
///   there is no crossing error: the run has not started.
///
/// The list is in ascending node order, and for one node in tool order. It is empty when no
/// node penetrates. The function may run in parallel; the list does not depend on the number
/// of threads.
///
/// A node with a coordinate that is NaN or infinite is skipped, and not listed: the check
/// tests each position first. With an infinite radius the query would find a point for a
/// node at infinity, where every triangle is at the same infinite distance, and the gap would
/// be infinite or NaN. The positions are the mesher's, so this does not happen in a run; the
/// explicit loop reports such a node in its first pass.
///
/// # Panics
///
/// With a message that starts with `initial_penetrations:`, if `t0` is not finite and
/// positive, or a tool's translation is not finite.
pub fn initial_penetrations(
    nodes: &[Vec3],
    t0: f64,
    tools: &[ContactTool<'_>],
) -> Vec<Penetration> {
    assert!(
        t0.is_finite() && t0 > 0.0,
        "initial_penetrations: the thickness t0 must be finite and positive, not {t0}"
    );
    check_translations("initial_penetrations", tools);

    let threshold = -0.01 * t0;
    nodes
        .par_iter()
        .enumerate()
        .flat_map_iter(|(a, &x)| {
            let finite = is_finite(x);
            tools.iter().enumerate().filter_map(move |(t, tool)| {
                if !finite {
                    return None;
                }
                let (_, d) = query(tool, x, f64::INFINITY)?;
                let gap = d - t0 / 2.0;
                (gap < threshold).then(|| Penetration {
                    node: node_id(a),
                    tool: tool_id(t),
                    gap,
                })
            })
        })
        .collect()
}

/// The ID of node `a`. A mesh has fewer than 2³² nodes: the mesher's IDs are u32.
fn node_id(a: usize) -> NodeId {
    NodeId::try_from_index(a).expect("a mesh has fewer than 2^32 nodes")
}

/// The ID of tool `t`.
fn tool_id(t: usize) -> ToolId {
    ToolId::try_from_index(t).expect("a project has fewer than 2^32 tools")
}
