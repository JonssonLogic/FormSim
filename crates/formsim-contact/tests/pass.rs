//! The contact pass (FS-112, criteria 1 to 7; explicit.md, "Contact in M1").

mod common;

use common::{
    DT, K, MASS, T0, assert_rel, assert_vec_rel, at_rest, bits, masses, node, plate,
    random_direction, roof, run, sphere, tool_id,
};
use formsim_contact::{ContactError, ContactForces, ContactTool, contact_pass};
use formsim_core::math::Vec3;
use formsim_core::par::ordered_sum_n;
use formsim_core::testing::{SplitMix64, THREAD_COUNTS};

/// Criterion 1: a node of mass 1e-8 t at the gap −0.001 mm above a face, with t0 = 1 mm and
/// Δt = 3e-7 s, gets −k g n = 11.1111111111111 N along the face normal +Z, with
/// k = 0.1 m/Δt² = 11111.1111111111 N/mm (explicit.md, "Reference values"). The tool's total
/// is the same vector. A node of twice the mass at twice the depth gets four times the force.
#[test]
#[ignore = "FS-112"]
fn a_node_in_contact_gets_the_penalty_force() {
    assert_rel(K, 11111.1111111111, 1e-14, "k from explicit.md");
    let surface = plate(-10.0, -10.0, 20.0, 2, 0.0, true);
    let tools = [at_rest(&surface)];

    // g = 0.499 − 0.5 = −0.001.
    let forces = run(&[Vec3::new(3.0, 1.0, 0.499)], &[MASS], &tools).expect("no crossing");
    let expected = Vec3::new(0.0, 0.0, K * 0.001);
    assert_rel(
        expected.z,
        11.1111111111111,
        1e-14,
        "the force of explicit.md",
    );
    assert_vec_rel(forces.node_forces()[0], expected, 1e-13, "the node's force");
    assert_eq!(
        forces.force(node(0), tool_id(0)),
        forces.node_forces()[0],
        "the force of tool 0 on node 0"
    );
    assert_eq!(
        forces.tool_forces()[0],
        forces.node_forces()[0],
        "the tool's force on the blank"
    );

    // The stiffness is the node's own: twice the mass at g = −0.002.
    let nodes = [Vec3::new(3.0, 1.0, 0.499), Vec3::new(-5.0, -3.0, 0.498)];
    let forces = run(&nodes, &[MASS, 2.0 * MASS], &tools).expect("no crossing");
    assert_vec_rel(
        forces.node_forces()[0],
        expected,
        1e-13,
        "the first node, unchanged",
    );
    let heavier = Vec3::new(0.0, 0.0, 2.0 * K * 0.002);
    assert_vec_rel(forces.node_forces()[1], heavier, 1e-12, "the heavier node");
    assert_vec_rel(
        forces.tool_forces()[0],
        expected + heavier,
        1e-12,
        "the tool's total",
    );
}

/// Criterion 2: no force at g > 0, at g = 0 exactly, at the radius t0 (g = t0/2), or farther
/// than t0 from the tool, on either side of the surface: a node more than t0 behind it goes
/// unseen. Without contact, every force is the zero vector, +0.0 in each component.
#[test]
#[ignore = "FS-112"]
fn open_and_distant_nodes_get_no_force() {
    let surface = plate(-10.0, -10.0, 20.0, 2, 0.0, true);
    let tools = [at_rest(&surface)];
    let nodes = [
        Vec3::new(3.0, 1.0, 0.6),
        Vec3::new(3.0, 1.0, 0.5),
        Vec3::new(3.0, 1.0, 1.0),
        Vec3::new(3.0, 1.0, 1.5),
        Vec3::new(3.0, 1.0, -1.5),
    ];
    let forces = run(&nodes, &masses(nodes.len()), &tools).expect("no crossing");
    for (a, force) in forces.node_forces().iter().enumerate() {
        assert_eq!(bits(*force), [0; 3], "node {a}: {force:?}");
        let from_tool = forces.force(node(a), tool_id(0));
        assert_eq!(
            bits(from_tool),
            [0; 3],
            "node {a} from tool 0: {from_tool:?}"
        );
    }
    assert_eq!(bits(forces.tool_forces()[0]), [0; 3], "the tool's total");
}

/// Criterion 3: a node behind the surface within the radius t0 is a crossing, with the node,
/// the tool and d = (x − p)·n: at d = −0.1, at d = −0.9, deeper than t0/2, and at d = −1 = −t0,
/// since the query's radius is inclusive. A node on the surface, d = 0, is not one: it gets
/// the force of g = −t0/2.
#[test]
#[ignore = "FS-112"]
fn a_node_behind_the_surface_is_a_crossing() {
    let surface = plate(-10.0, -10.0, 20.0, 2, 0.0, true);
    let tools = [at_rest(&surface)];
    let nodes = [Vec3::new(3.0, 1.0, 0.3), Vec3::new(3.0, 1.0, -0.1)];
    assert_eq!(
        run(&nodes, &masses(2), &tools).err(),
        Some(ContactError::Crossing {
            node: node(1),
            tool: tool_id(0),
            distance: -0.1,
        })
    );
    for depth in [-0.9, -1.0] {
        assert_eq!(
            run(&[Vec3::new(3.0, 1.0, depth)], &[MASS], &tools).err(),
            Some(ContactError::Crossing {
                node: node(0),
                tool: tool_id(0),
                distance: depth,
            }),
            "a node at d = {depth}"
        );
    }
    let forces =
        run(&[Vec3::new(3.0, 1.0, 0.0)], &[MASS], &tools).expect("d = 0 is not a crossing");
    assert_vec_rel(
        forces.node_forces()[0],
        Vec3::new(0.0, 0.0, K * 0.5),
        1e-12,
        "on the surface",
    );
}

/// Criterion 3: with several crossing nodes, the lowest is named, in pools of 1, 2, 3, 7 and
/// 16 threads. Node 1234 crosses, and so does every node from 1500 on, so that a search that
/// stops at the first crossing any thread finds names another node in almost every run. A
/// node that crosses two tools names the first in tool order.
#[test]
#[ignore = "FS-112"]
fn the_lowest_crossing_node_is_named_for_any_thread_count() {
    let surface = plate(-10.0, -10.0, 20.0, 4, 0.0, true);
    let tools = [at_rest(&surface)];
    // 3000 nodes over the plate, in contact or open, but node 1234 and nodes 1500 to 2999
    // behind it.
    let mut rng = SplitMix64::new(3);
    let mut nodes: Vec<Vec3> = (0..3000)
        .map(|_| {
            Vec3::new(
                rng.uniform(-9.0, 9.0),
                rng.uniform(-9.0, 9.0),
                rng.uniform(0.05, 0.9),
            )
        })
        .collect();
    for node in &mut nodes[1500..] {
        node.z = -0.2;
    }
    nodes[1234].z = -0.3;
    let expected = ContactError::Crossing {
        node: node(1234),
        tool: tool_id(0),
        distance: -0.3,
    };
    for threads in THREAD_COUNTS {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .expect("a rayon pool");
        let result = pool.install(|| run(&nodes, &masses(nodes.len()), &tools));
        assert_eq!(result.err(), Some(expected), "{threads} threads");
    }

    // Plates at z = 0, 0.3 and 0.5, all facing +Z: a node at z = 0.2 is in front of the
    // first and behind the other two.
    let plates = [0.0, 0.3, 0.5].map(|z| plate(-10.0, -10.0, 20.0, 2, z, true));
    let tools: Vec<ContactTool<'_>> = plates.iter().map(at_rest).collect();
    assert_eq!(
        run(&[Vec3::new(3.0, 1.0, 0.2)], &[MASS], &tools).err(),
        Some(ContactError::Crossing {
            node: node(0),
            tool: tool_id(1),
            distance: 0.2 - 0.3,
        })
    );
}

/// A node whose position is not finite is an error, checked before any query. The lowest
/// failing node is named, whatever its failure.
#[test]
#[ignore = "FS-112"]
fn a_position_that_is_not_finite_is_an_error() {
    let surface = plate(-10.0, -10.0, 20.0, 2, 0.0, true);
    let tools = [at_rest(&surface)];
    let fine = Vec3::new(3.0, 1.0, 0.3);
    for bad in [
        Vec3::new(f64::NAN, 1.0, 0.3),
        Vec3::new(3.0, f64::INFINITY, 0.3),
        Vec3::new(3.0, 1.0, f64::NEG_INFINITY),
    ] {
        assert_eq!(
            run(&[fine, bad], &masses(2), &tools).err(),
            Some(ContactError::NotFinite { node: node(1) }),
            "{bad:?}"
        );
    }
    let behind = Vec3::new(3.0, 1.0, -0.1);
    let nan = Vec3::new(f64::NAN, 1.0, 0.3);
    assert_eq!(
        run(&[behind, nan], &masses(2), &tools).err(),
        Some(ContactError::Crossing {
            node: node(0),
            tool: tool_id(0),
            distance: -0.1,
        })
    );
    assert_eq!(
        run(&[nan, behind], &masses(2), &tools).err(),
        Some(ContactError::NotFinite { node: node(0) })
    );
}

/// Criterion 4: on the plate [0, 10]² of 2 × 2 squares, a node beside a boundary edge, beside
/// a vertex on the boundary or beside a corner gets no force, even where its gap would be
/// negative. Beside the boundary and below the plane, it is not a crossing either: the
/// boundary rule comes first. At the same height over an interior edge, or over the face
/// near the boundary, a node gets the force of g = −0.2.
#[test]
#[ignore = "FS-112"]
fn the_open_boundary_gives_no_contact() {
    let surface = plate(0.0, 0.0, 10.0, 2, 0.0, true);
    let tools = [at_rest(&surface)];
    let nodes = [
        Vec3::new(10.2, 2.5, 0.3),
        Vec3::new(10.2, 2.5, -0.1),
        Vec3::new(10.2, 5.0, 0.3),
        Vec3::new(10.2, 10.2, 0.3),
        Vec3::new(5.0, 2.5, 0.3),
        Vec3::new(9.9, 2.5, 0.3),
    ];
    let forces =
        run(&nodes, &masses(nodes.len()), &tools).expect("no crossing beside an open boundary");
    let contact = Vec3::new(0.0, 0.0, K * 0.2);
    for (a, &force) in forces.node_forces().iter().enumerate() {
        if a < 4 {
            assert_eq!(
                bits(force),
                [0; 3],
                "node {a} beside the boundary: {force:?}"
            );
        } else {
            assert_vec_rel(force, contact, 1e-12, &format!("node {a} over the plate"));
        }
    }
}

/// Criterion 5: a node near the convex edge between two faces at 90° gets its force along the
/// edge's pseudo-normal (1, 0, 1)/√2, the bisector of the face normals, not along either face
/// normal. The gap is measured along that normal, not as the distance: the node
/// (0.3, 5, 0.1) is √0.1 from the edge, but has the same d = 0.2√2 as (0.2, 5, 0.2) on the
/// bisector. Over a face, away from the edge, the face normal holds.
#[test]
#[ignore = "FS-112"]
fn a_node_at_a_convex_edge_gets_the_edge_normal() {
    let surface = roof();
    let tools = [at_rest(&surface)];
    let nodes = [
        Vec3::new(0.2, 5.0, 0.2),
        Vec3::new(-3.0, 5.0, 0.3),
        Vec3::new(0.3, 5.0, 0.1),
    ];
    let forces = run(&nodes, &masses(3), &tools).expect("no crossing");
    // At the edge, p = (0, 5, 0): d = 0.2√2 and g = 0.2√2 − 0.5, for nodes 0 and 2.
    let n = Vec3::new(1.0, 0.0, 1.0) / 2.0_f64.sqrt();
    let g = 0.2 * 2.0_f64.sqrt() - 0.5;
    assert_vec_rel(forces.node_forces()[0], n * (-K * g), 1e-12, "at the edge");
    assert_vec_rel(
        forces.node_forces()[2],
        n * (-K * g),
        1e-12,
        "at the edge, off the bisector",
    );
    assert_vec_rel(
        forces.node_forces()[1],
        Vec3::new(0.0, 0.0, K * 0.2),
        1e-12,
        "over the top face",
    );
}

/// Criterion 6: a tool translated by d gives the same forces as the nodes translated by −d.
/// 500 nodes around a sphere of radius 10 translated by d = (1.5, −2.25, 3.0), between 10 and
/// 10.6 from its centre.
#[test]
#[ignore = "FS-112"]
fn a_translated_tool_gives_the_forces_of_translated_nodes() {
    let surface = sphere(Vec3::zeros(), 10.0, 12, 24);
    let d = Vec3::new(1.5, -2.25, 3.0);
    let mut rng = SplitMix64::new(5);
    let moved: Vec<Vec3> = (0..500)
        .map(|_| d + random_direction(&mut rng) * rng.uniform(10.0, 10.6))
        .collect();
    let back: Vec<Vec3> = moved.iter().map(|&x| x - d).collect();
    let translated_tool = [ContactTool {
        surface: &surface,
        translation: d,
    }];
    let translated = run(&moved, &masses(500), &translated_tool).expect("no crossing");
    let fixed = run(&back, &masses(500), &[at_rest(&surface)]).expect("no crossing");
    let mut in_contact = 0;
    for (a, (&force, &reference)) in translated
        .node_forces()
        .iter()
        .zip(fixed.node_forces())
        .enumerate()
    {
        assert_vec_rel(force, reference, 1e-12, &format!("node {a}"));
        if reference != Vec3::zeros() {
            in_contact += 1;
        }
    }
    assert!(in_contact > 50, "only {in_contact} nodes in contact");
    assert_vec_rel(
        translated.tool_forces()[0],
        fixed.tool_forces()[0],
        1e-12,
        "the tool's total",
    );
}

/// Criterion 7: a node pinched between two parallel tools gets the sum of both forces, and
/// each tool's total is its own force on the node. Plates at z = 0 (facing +Z) and z = 0.9
/// (facing −Z): at z = 0.42 the gaps are −0.08 and −0.02.
#[test]
#[ignore = "FS-112"]
fn a_pinched_node_gets_both_forces() {
    let below = plate(-10.0, -10.0, 20.0, 2, 0.0, true);
    let above = plate(-10.0, -10.0, 20.0, 2, 0.9, false);
    let tools = [at_rest(&below), at_rest(&above)];
    let forces = run(&[Vec3::new(3.0, 1.0, 0.42)], &[MASS], &tools).expect("no crossing");
    let from_below = Vec3::new(0.0, 0.0, K * 0.08);
    let from_above = Vec3::new(0.0, 0.0, -K * 0.02);
    assert_vec_rel(
        forces.force(node(0), tool_id(0)),
        from_below,
        1e-12,
        "from below",
    );
    assert_vec_rel(
        forces.force(node(0), tool_id(1)),
        from_above,
        1e-12,
        "from above",
    );
    assert_vec_rel(
        forces.node_forces()[0],
        from_below + from_above,
        1e-12,
        "the node's total",
    );
    assert_vec_rel(forces.tool_forces()[0], from_below, 1e-12, "tool 0's total");
    assert_vec_rel(forces.tool_forces()[1], from_above, 1e-12, "tool 1's total");
}

/// Criterion 7: a node's total is the zero vector plus its tools' forces in tool order, and a
/// tool's total is `ordered_sum_n` over the nodes in node order, bit for bit. Each tool's part
/// is what that tool alone gives. 3000 nodes (three chunks of the ordered sum) between three
/// plates, about 375 of them touching all three; the test checks that it is not vacuous: the
/// reverse tool order and a plain sum over the nodes change some bits.
#[test]
#[ignore = "FS-112"]
fn the_totals_add_in_tool_order_and_node_order() {
    let plates = [
        plate(-10.0, -10.0, 20.0, 2, 0.0, true),
        plate(-10.0, -10.0, 20.0, 2, 0.9, false),
        plate(-10.0, -10.0, 20.0, 2, 0.02, true),
    ];
    let tools: Vec<ContactTool<'_>> = plates.iter().map(at_rest).collect();
    let mut rng = SplitMix64::new(7);
    let n = 3000;
    let nodes: Vec<Vec3> = (0..n)
        .map(|_| {
            Vec3::new(
                rng.uniform(-9.0, 9.0),
                rng.uniform(-9.0, 9.0),
                rng.uniform(0.05, 0.85),
            )
        })
        .collect();
    let node_masses: Vec<f64> = (0..n).map(|_| rng.uniform(0.5e-8, 2e-8)).collect();
    let forces = run(&nodes, &node_masses, &tools).expect("no crossing");
    let part = |a: usize, t: usize| forces.force(node(a), tool_id(t));

    let mut order_matters = false;
    for (a, &total) in forces.node_forces().iter().enumerate() {
        let in_order = (0..3).fold(Vec3::zeros(), |sum, t| sum + part(a, t));
        assert_eq!(bits(total), bits(in_order), "node {a}");
        let reversed = (0..3).rev().fold(Vec3::zeros(), |sum, t| sum + part(a, t));
        order_matters |= bits(reversed) != bits(in_order);
    }
    assert!(
        order_matters,
        "the tool order changes no bit: the test is vacuous"
    );

    let mut chunks_matter = false;
    for (t, &total) in forces.tool_forces().iter().enumerate() {
        let [x, y, z] = ordered_sum_n(n, |a| {
            let f = part(a, t);
            [f.x, f.y, f.z]
        });
        let ordered = Vec3::new(x, y, z);
        assert_eq!(bits(total), bits(ordered), "tool {t}");
        let plain = (0..n).fold(Vec3::zeros(), |sum, a| sum + part(a, t));
        chunks_matter |= bits(plain) != bits(ordered);
    }
    assert!(
        chunks_matter,
        "a plain sum changes no bit: the test is vacuous"
    );

    for (t, tool) in tools.iter().enumerate() {
        let alone = run(&nodes, &node_masses, std::slice::from_ref(tool)).expect("no crossing");
        for (a, &own) in alone.node_forces().iter().enumerate() {
            assert_eq!(part(a, t), own, "node {a}, tool {t}");
        }
    }
}

/// The pass overwrites every result: a second pass into the same forces gives what a pass into
/// fresh forces gives, also where a contact of the first pass has opened.
#[test]
#[ignore = "FS-112"]
fn a_second_pass_overwrites_the_first() {
    let below = plate(-10.0, -10.0, 20.0, 2, 0.0, true);
    let above = plate(-10.0, -10.0, 20.0, 2, 0.9, false);
    let tools = [at_rest(&below), at_rest(&above)];
    let first = [Vec3::new(3.0, 1.0, 0.42), Vec3::new(-3.0, 2.0, 0.3)];
    // Node 1 leaves the lower plate and touches the upper one.
    let second = [Vec3::new(3.0, 1.0, 0.45), Vec3::new(-3.0, 2.0, 0.7)];
    let mut forces = ContactForces::new(2, 2);
    contact_pass(&first, &masses(2), T0, DT, &tools, &mut forces).expect("no crossing");
    contact_pass(&second, &masses(2), T0, DT, &tools, &mut forces).expect("no crossing");
    let fresh = run(&second, &masses(2), &tools).expect("no crossing");
    for a in 0..2 {
        assert_eq!(
            bits(forces.node_forces()[a]),
            bits(fresh.node_forces()[a]),
            "node {a}"
        );
        for t in 0..2 {
            assert_eq!(
                bits(forces.force(node(a), tool_id(t))),
                bits(fresh.force(node(a), tool_id(t))),
                "node {a}, tool {t}"
            );
        }
    }
    for t in 0..2 {
        assert_eq!(
            bits(forces.tool_forces()[t]),
            bits(fresh.tool_forces()[t]),
            "tool {t}"
        );
    }
    assert_eq!(
        bits(forces.force(node(1), tool_id(0))),
        [0; 3],
        "node 1 has left tool 0"
    );
}

/// A pass without tools gives every node the total +0.0, bit for bit, and no tool totals. A
/// node whose position is not finite is still an error. (Rayon's `par_chunks_mut` panics for
/// a chunk size of 0, so a pass that splits the per-tool forces by the tool count needs a
/// case of its own here.)
#[test]
#[ignore = "FS-112"]
fn a_pass_without_tools_gives_zero_forces() {
    let nodes = [Vec3::new(3.0, 1.0, 0.3), Vec3::new(-2.0, 4.0, -1.0)];
    let forces = run(&nodes, &masses(2), &[]).expect("no tools, no crossing");
    for (a, &force) in forces.node_forces().iter().enumerate() {
        assert_eq!(bits(force), [0; 3], "node {a}: {force:?}");
    }
    assert!(forces.tool_forces().is_empty(), "no tool totals");
    let nan = Vec3::new(f64::NAN, 1.0, 0.3);
    assert_eq!(
        run(&[nodes[0], nan], &masses(2), &[]).err(),
        Some(ContactError::NotFinite { node: node(1) })
    );
}

/// A pass without nodes gives each tool the total +0.0, bit for bit.
#[test]
#[ignore = "FS-112"]
fn a_pass_without_nodes_gives_zero_tool_totals() {
    let below = plate(-10.0, -10.0, 20.0, 2, 0.0, true);
    let above = plate(-10.0, -10.0, 20.0, 2, 0.9, false);
    let forces = run(&[], &[], &[at_rest(&below), at_rest(&above)]).expect("no nodes");
    assert!(forces.node_forces().is_empty(), "no node totals");
    assert_eq!(forces.tool_forces().len(), 2);
    for (t, &total) in forces.tool_forces().iter().enumerate() {
        assert_eq!(bits(total), [0; 3], "tool {t}: {total:?}");
    }
}

/// Two nodes over the plate, for the tests of the panics.
fn two_nodes() -> [Vec3; 2] {
    [Vec3::new(3.0, 1.0, 0.3), Vec3::new(-3.0, 1.0, 0.3)]
}

/// The pass panics before the loop when `masses` has another length than `nodes`: rayon's
/// `zip` would otherwise stop at the shorter slice without a word.
#[test]
#[ignore = "FS-112"]
#[should_panic(expected = "contact_pass:")]
fn masses_of_another_length_panic() {
    let surface = plate(-10.0, -10.0, 20.0, 2, 0.0, true);
    let _ = run(&two_nodes(), &masses(3), &[at_rest(&surface)]);
}

/// The pass panics before the loop when `forces` was made for another number of nodes.
#[test]
#[ignore = "FS-112"]
#[should_panic(expected = "contact_pass:")]
fn forces_for_another_node_count_panic() {
    let surface = plate(-10.0, -10.0, 20.0, 2, 0.0, true);
    let mut forces = ContactForces::new(3, 1);
    let _ = contact_pass(
        &two_nodes(),
        &masses(2),
        T0,
        DT,
        &[at_rest(&surface)],
        &mut forces,
    );
}

/// The pass panics before the loop when `forces` was made for another number of tools.
#[test]
#[ignore = "FS-112"]
#[should_panic(expected = "contact_pass:")]
fn forces_for_another_tool_count_panic() {
    let surface = plate(-10.0, -10.0, 20.0, 2, 0.0, true);
    let mut forces = ContactForces::new(2, 2);
    let _ = contact_pass(
        &two_nodes(),
        &masses(2),
        T0,
        DT,
        &[at_rest(&surface)],
        &mut forces,
    );
}

/// The pass panics before the loop when a tool's translation is not finite: every query
/// would find nothing, and the run would go on without contact and without an error.
#[test]
#[ignore = "FS-112"]
#[should_panic(expected = "contact_pass:")]
fn a_translation_that_is_not_finite_panics() {
    let surface = plate(-10.0, -10.0, 20.0, 2, 0.0, true);
    let tools = [
        at_rest(&surface),
        ContactTool {
            surface: &surface,
            translation: Vec3::new(0.0, f64::NAN, 0.0),
        },
    ];
    let _ = run(&two_nodes(), &masses(2), &tools);
}

/// The pass panics before the loop when `t0` is not positive: the query radius 0 would find
/// nothing.
#[test]
#[ignore = "FS-112"]
#[should_panic(expected = "contact_pass:")]
fn a_thickness_of_zero_panics() {
    let surface = plate(-10.0, -10.0, 20.0, 2, 0.0, true);
    let mut forces = ContactForces::new(2, 1);
    let _ = contact_pass(
        &two_nodes(),
        &masses(2),
        0.0,
        DT,
        &[at_rest(&surface)],
        &mut forces,
    );
}
