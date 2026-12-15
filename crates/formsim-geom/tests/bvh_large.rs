//! The hierarchy on a mesh of about 20 000 triangles, the size of the benchmark: the query still
//! equals brute force, the tree is shallow enough for the query's fixed stack, and every leaf
//! holds one to four triangles (FS-107, criteria 9 and 10).

mod common;

use common::{bits, mesh, sphere};
use formsim_core::math::Vec3;
use formsim_core::testing::SplitMix64;
use formsim_geom::{Bvh, BvhNodeKind, closest_brute_force};

#[test]
fn a_large_mesh_gives_brute_forces_answer_in_a_shallow_tree() {
    let mesh = mesh(sphere(100, 100));
    assert_eq!(mesh.triangles().len(), 19_800);
    let bvh = Bvh::build(&mesh);

    // Leaves of one to four triangles, covering every triangle once; the depth of every node.
    let nodes = bvh.nodes();
    let mut depth = vec![0_usize; nodes.len()];
    let mut covered = 0;
    for (i, node) in nodes.iter().enumerate() {
        match node.kind {
            BvhNodeKind::Inner { left, right } => {
                depth[left as usize] = depth[i] + 1;
                depth[right as usize] = depth[i] + 1;
            }
            BvhNodeKind::Leaf { count, .. } => {
                assert!((1..=4).contains(&count), "node {i}: {count} triangles");
                covered += count as usize;
            }
        }
    }
    assert_eq!(covered, 19_800);
    // Each split halves a node: 19 800 triangles need at most 13 levels above the leaves.
    assert!(depth.iter().all(|&d| d <= 14), "{:?}", depth.iter().max());

    let mut rng = SplitMix64::new(1);
    for point in 0..40 {
        let x = Vec3::new(
            rng.uniform(-1.2, 1.2),
            rng.uniform(-1.2, 1.2),
            rng.uniform(-1.2, 1.2),
        );
        for radius in [0.01, 0.1, f64::INFINITY] {
            let expected = closest_brute_force(&mesh, x, radius);
            let actual = bvh.closest(&mesh, x, radius);
            assert_eq!(
                actual.map(|c| (
                    c.triangle,
                    bits(c.point),
                    c.distance_squared.to_bits(),
                    c.feature
                )),
                expected.map(|c| (
                    c.triangle,
                    bits(c.point),
                    c.distance_squared.to_bits(),
                    c.feature
                )),
                "point {point}, x = {x:?}, radius {radius}"
            );
        }
    }
}
