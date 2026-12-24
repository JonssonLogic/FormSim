//! The vertex pseudo-normal in the pass (FS-112, criterion 5's feature rule; review round 1).
//! The reference values are the verifier's (pull request #31, section 5).

mod common;

use common::{DT, MASS, T0, assert_rel, at_rest, node, run, tool_id};
use formsim_contact::ToolSurface;
use formsim_core::math::Vec3;
use formsim_geom::{TriMesh, VertexId};

/// The closed cube [−1, 1]³ with outward normals, 12 triangles. The top face is split along
/// the diagonal 5-7, so that the corner (1, 1, 1), vertex 6, has one triangle of the top
/// face and two of each side face. An angle-weighted vertex normal there is (1, 1, 1)/√3
/// whatever the split; an unweighted one is (2, 2, 1)/3, normalised.
fn cube() -> ToolSurface {
    let signs = [
        (-1.0, -1.0, -1.0),
        (1.0, -1.0, -1.0),
        (1.0, 1.0, -1.0),
        (-1.0, 1.0, -1.0),
        (-1.0, -1.0, 1.0),
        (1.0, -1.0, 1.0),
        (1.0, 1.0, 1.0),
        (-1.0, 1.0, 1.0),
    ];
    let vertices = signs.iter().map(|&(x, y, z)| Vec3::new(x, y, z)).collect();
    let tri = |a: u32, b: u32, c: u32| [VertexId::new(a), VertexId::new(b), VertexId::new(c)];
    let triangles = vec![
        tri(0, 3, 2),
        tri(0, 2, 1),
        tri(4, 5, 7),
        tri(5, 6, 7),
        tri(0, 1, 5),
        tri(0, 5, 4),
        tri(3, 7, 6),
        tri(3, 6, 2),
        tri(0, 4, 7),
        tri(0, 7, 3),
        tri(1, 2, 6),
        tri(1, 6, 5),
    ];
    ToolSurface::new(TriMesh::new(vertices, triangles).expect("a valid cube"))
}

/// The nodes' force from the cube, one tool.
fn forces_on(nodes: &[Vec3]) -> Vec<Vec3> {
    let cube = cube();
    let masses = vec![MASS; nodes.len()];
    let forces = run(nodes, &masses, &[at_rest(&cube)]).expect("no crossing");
    (0..nodes.len())
        .map(|a| forces.force(node(a), tool_id(0)))
        .collect()
}

/// A node on the diagonal beyond the corner, at d = 0.499 along (1, 1, 1)/√3, gets the
/// force k (t0/2 − d) (1, 1, 1)/√3 = 6.4150029909958418279 N in each component, so the
/// vertex's normal is the angle-weighted one. Its closest point is the vertex.
///
/// The tolerance is 1e-12, not 1e-13: the gap is only −0.001 mm, so the rounding of the node's
/// coordinates to f64 (1.1e-16 each) shows up 1000 times larger in the force. The force for
/// the rounded node is 6.4150029909968809 N, 1.9e-13 relative to the reference.
#[test]
fn a_node_beyond_a_cube_corner_gets_the_angle_weighted_vertex_normal() {
    assert_eq!(MASS, 1e-8);
    assert_eq!(DT, 3e-7);
    assert_eq!(T0, 1.0);
    let x = Vec3::repeat(1.0 + 0.499 / 3.0_f64.sqrt());
    let force = forces_on(&[x])[0];
    for (component, name) in [(force.x, "x"), (force.y, "y"), (force.z, "z")] {
        assert_rel(
            component,
            6.415_002_990_995_842,
            1e-12,
            &format!("the {name} component along the vertex normal"),
        );
    }
}

/// A node off the diagonal at (1.2, 1.1, 1.3), whose closest feature is the same vertex, gets
/// 985.27927327569869172 N in each component: the force is along the vertex normal, not
/// toward the node from the vertex, and not along a face normal.
#[test]
fn a_node_off_the_diagonal_is_pushed_along_the_vertex_normal() {
    let force = forces_on(&[Vec3::new(1.2, 1.1, 1.3)])[0];
    for (component, name) in [(force.x, "x"), (force.y, "y"), (force.z, "z")] {
        assert_rel(
            component,
            985.279_273_275_698_7,
            1e-13,
            &format!("the {name} component along the vertex normal"),
        );
    }
}
