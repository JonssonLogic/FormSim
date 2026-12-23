//! The check for initial penetrations (FS-112, criterion 8; explicit.md, "Contact in M1",
//! "Initial penetration").

mod common;

use common::{T0, assert_rel, at_rest, brute_force_gap, plate, roof, sphere};
use formsim_contact::{ContactTool, Penetration, initial_penetrations};
use formsim_core::math::Vec3;

/// The (node, tool) pairs of a list.
fn pairs(list: &[Penetration]) -> Vec<(u32, u32)> {
    list.iter().map(|p| (p.node.0, p.tool.0)).collect()
}

/// Criterion 8: with an infinite radius, nodes with g < −0.01 t0 against a feature that is
/// not on an open boundary are listed in node order, with their gaps: a node deep inside a
/// closed tool (a sphere of radius 5), a node at g = −0.011 t0 above a plate and a node
/// behind the plate. A node at g = −0.009 t0, a node beside the plate's open edge and below
/// it, and a node far from both tools are not listed.
#[test]
#[ignore = "FS-112"]
fn initial_penetrations_are_listed_by_node() {
    let ball = sphere(Vec3::new(30.0, 0.0, 0.0), 5.0, 12, 24);
    let flat = plate(-10.0, -10.0, 20.0, 2, 0.0, true);
    let tools = [at_rest(&ball), at_rest(&flat)];
    let nodes = [
        Vec3::new(30.0, 0.0, 0.0),
        Vec3::new(1.0, 2.0, 0.489),
        Vec3::new(1.0, 2.0, 0.491),
        Vec3::new(10.5, 2.0, -0.3),
        Vec3::new(-3.0, 4.0, -0.2),
        Vec3::new(30.0, 0.0, 4.0),
        Vec3::new(-5.0, -5.0, 3.0),
    ];
    let list = initial_penetrations(&nodes, T0, &tools);
    assert_eq!(pairs(&list), [(0, 0), (1, 1), (4, 1), (5, 0)]);
    for p in &list {
        let expected = brute_force_gap(&tools[p.tool.index()], nodes[p.node.index()], T0);
        assert_rel(p.gap, expected, 1e-12, &format!("the gap of {p:?}"));
    }
    assert_rel(list[1].gap, 0.489 - 0.5, 1e-12, "node 1 above the plate");
    assert_rel(list[2].gap, -0.2 - 0.5, 1e-12, "node 4 behind the plate");
    assert!(
        list[0].gap < -4.0,
        "node 0 is deep inside the sphere: {list:?}"
    );
}

/// Criterion 8: the threshold is −0.01 t0, not −0.01 mm. With t0 = 2, g = −0.022 is listed and
/// g = −0.018 is not. With t0 = 100 the threshold is −1 exactly, and a node at exactly g = −1
/// is not listed.
#[test]
#[ignore = "FS-112"]
fn the_threshold_scales_with_the_thickness() {
    let flat = plate(-200.0, -200.0, 400.0, 2, 0.0, true);
    let tools = [at_rest(&flat)];
    let nodes = [Vec3::new(1.0, 2.0, 0.978), Vec3::new(1.0, 2.0, 0.982)];
    assert_eq!(pairs(&initial_penetrations(&nodes, 2.0, &tools)), [(0, 0)]);

    assert_eq!(-0.01 * 100.0, -1.0, "the threshold for t0 = 100");
    let nodes = [Vec3::new(1.0, 2.0, 49.0), Vec3::new(1.0, 2.0, 48.99)];
    assert_eq!(
        pairs(&initial_penetrations(&nodes, 100.0, &tools)),
        [(1, 0)]
    );
}

/// Criterion 8: a node is listed once for each tool it penetrates, in tool order, and the
/// list is in node order. Tool 0 is the plate [−10, 10]² at z = 0, tool 1 the plate
/// [−10, 0]² at z = 0.2, both facing +Z. Node 1 penetrates both; node 2 only tool 0, being
/// beside tool 1's boundary.
#[test]
#[ignore = "FS-112"]
fn the_list_is_in_node_order_then_tool_order() {
    let wide = plate(-10.0, -10.0, 20.0, 2, 0.0, true);
    let half = plate(-10.0, -10.0, 10.0, 2, 0.2, true);
    let tools = [at_rest(&wide), at_rest(&half)];
    let nodes = [
        Vec3::new(0.0, 0.0, 5.0),
        Vec3::new(-5.0, -5.0, 0.25),
        Vec3::new(5.0, 5.0, 0.3),
    ];
    let list = initial_penetrations(&nodes, T0, &tools);
    assert_eq!(pairs(&list), [(1, 0), (1, 1), (2, 0)]);
    assert_rel(list[0].gap, 0.25 - 0.5, 1e-12, "node 1 against tool 0");
    assert_rel(
        list[1].gap,
        (0.25 - 0.2) - 0.5,
        1e-12,
        "node 1 against tool 1",
    );
    assert_rel(list[2].gap, 0.3 - 0.5, 1e-12, "node 2 against tool 0");
}

/// Criterion 8: the check takes each node into the tool's frame, as the pass does. Against a
/// plate translated by d = (0.5, −0.25, 2), a node 0.3 above the moved plate is listed with
/// g = 0.3 − 0.5, and one 0.6 above it is not. The list is that of the nodes moved by −d
/// against the plate at rest.
#[test]
#[ignore = "FS-112"]
fn initial_penetrations_are_found_in_the_tool_frame() {
    let flat = plate(-10.0, -10.0, 20.0, 2, 0.0, true);
    let d = Vec3::new(0.5, -0.25, 2.0);
    let moved = [ContactTool {
        surface: &flat,
        translation: d,
    }];
    let nodes = [Vec3::new(1.0, 2.0, 2.3), Vec3::new(1.0, 2.0, 2.6)];
    let list = initial_penetrations(&nodes, T0, &moved);
    assert_eq!(pairs(&list), [(0, 0)]);
    assert_rel(
        list[0].gap,
        0.3 - 0.5,
        1e-12,
        "node 0 above the moved plate",
    );
    let back: Vec<Vec3> = nodes.iter().map(|&x| x - d).collect();
    assert_eq!(initial_penetrations(&back, T0, &[at_rest(&flat)]), list);
}

/// Criterion 8: the check uses the feature's normal, as the pass does. A node near the roof's
/// convex edge has the gap 0.2√2 − 0.5 along the edge's pseudo-normal, not 0.2 − 0.5 along a
/// face normal.
#[test]
#[ignore = "FS-112"]
fn the_initial_gap_uses_the_feature_normal() {
    let surface = roof();
    let list = initial_penetrations(&[Vec3::new(0.2, 5.0, 0.2)], T0, &[at_rest(&surface)]);
    assert_eq!(pairs(&list), [(0, 0)]);
    assert_rel(
        list[0].gap,
        0.2 * 2.0_f64.sqrt() - 0.5,
        1e-12,
        "the gap at the edge",
    );
}

/// No tool, or no penetrating node: an empty list.
#[test]
#[ignore = "FS-112"]
fn without_penetrations_the_list_is_empty() {
    let flat = plate(-10.0, -10.0, 20.0, 2, 0.0, true);
    let nodes = [Vec3::new(1.0, 2.0, 0.6), Vec3::new(-3.0, 4.0, 2.0)];
    assert!(initial_penetrations(&nodes, T0, &[at_rest(&flat)]).is_empty());
    assert!(initial_penetrations(&nodes, T0, &[]).is_empty());
}
