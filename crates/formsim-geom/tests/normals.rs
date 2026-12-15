//! Normals: face normals, the pseudo-normals of edges and vertices, the boundary, the flip,
//! and the folds where the face normals cancel (FS-107, criteria 5, 7, 11 and 12;
//! geometry.md, "Normals").

mod common;

use common::{
    Model, Parts, assert_close, assert_vec_close, binary_stl, facet, fan, height_field, mesh,
    sphere, tri,
};
use formsim_core::math::Vec3;
use formsim_core::testing::SplitMix64;
use formsim_geom::{Feature, GeomError, LengthUnit, TriId, TriMesh, VertexId, read_stl};

fn id(t: usize) -> TriId {
    TriId::new(u32::try_from(t).expect("a small mesh"))
}

/// The edge (a, b) of vertex numbers.
fn edge(a: u32, b: u32) -> (VertexId, VertexId) {
    (VertexId::new(a), VertexId::new(b))
}

/// The test meshes: the fan, an open height field and a closed sphere.
fn meshes() -> Vec<(&'static str, Parts)> {
    let mut rng = SplitMix64::new(1);
    vec![
        ("fan", fan()),
        ("height field", height_field(6, 5, 0.8, &mut rng)),
        ("sphere", sphere(8, 12)),
    ]
}

// Criterion 7: the normals.

/// The vertex normal at the fan's centre is weighted by the angles, 90°, 125.26° and 125.26°:
/// (0.300193840300891, 0.300193840300891, 0.9054100267231451) (computed by the orchestrator),
/// within 1e-14 relative, which neither the area-weighted nor the unweighted mean meets.
#[test]
#[ignore = "FS-107"]
fn the_vertex_normal_is_weighted_by_the_angles() {
    let (vertices, triangles) = fan();
    let mesh = mesh((vertices.clone(), triangles.clone()));
    let expected = Vec3::new(0.300193840300891, 0.300193840300891, 0.9054100267231451);
    // The centre is corner 0 of all three triangles.
    for t in 0..3 {
        let normal = mesh.feature_normal(id(t), Feature::Vertex(0));
        for i in 0..3 {
            assert_close(
                normal[i],
                expected[i],
                1e-14,
                0.0,
                &format!("triangle {t}, component {i}"),
            );
        }
    }
    // The wrong weightings miss by far more than the tolerance.
    let model = Model::new(&vertices, &triangles);
    let (mut by_area, mut unweighted) = (Vec3::zeros(), Vec3::zeros());
    for (t, triangle) in triangles.iter().enumerate() {
        let [v0, v1, v2] = triangle.map(|v| vertices[v.index()]);
        by_area += (v1 - v0).cross(&(v2 - v0)).norm() / 2.0 * model.face(t);
        unweighted += model.face(t);
    }
    for wrong in [by_area.normalize(), unweighted.normalize()] {
        assert!((wrong - expected).norm() > 1e-3, "{wrong:?}");
    }
}

/// Face normals follow the right-hand rule; an interior edge gets the normalised sum of its
/// two face normals, a boundary edge its face normal.
#[test]
#[ignore = "FS-107"]
fn face_normals_follow_the_right_hand_rule_and_edges_sum_their_two_faces() {
    let mesh = mesh(fan());
    let s = 0.5_f64.sqrt();
    let faces = [
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(s, 0.0, s),
        Vec3::new(0.0, s, s),
    ];
    for (t, &face) in faces.iter().enumerate() {
        assert_vec_close(mesh.face_normal(id(t)), face, 1e-15, "face normal");
        assert_vec_close(
            mesh.feature_normal(id(t), Feature::Face),
            face,
            1e-15,
            "Feature::Face",
        );
    }
    // The edge from the centre to (2, 0, 0): edge 0 of triangle 0, edge 2 of triangle 2.
    let interior = (faces[0] + faces[2]).normalize();
    assert_vec_close(
        mesh.feature_normal(id(0), Feature::Edge(0)),
        interior,
        1e-15,
        "interior edge, triangle 0",
    );
    assert_vec_close(
        mesh.feature_normal(id(2), Feature::Edge(2)),
        interior,
        1e-15,
        "interior edge, triangle 2",
    );
    // The edge from (2, 0, 0) to (0, 1, 0): edge 1 of triangle 0, a boundary edge.
    assert_vec_close(
        mesh.feature_normal(id(0), Feature::Edge(1)),
        faces[0],
        1e-15,
        "boundary edge",
    );
}

// Criterion 11: feature normals and the boundary.

/// Every feature of every triangle has the normal and the boundary flag of an independent
/// model of geometry.md's definitions, on the fan, an open height field and a closed sphere.
#[test]
#[ignore = "FS-107"]
fn feature_normals_and_the_boundary_match_an_independent_model() {
    for (name, (vertices, triangles)) in meshes() {
        let mesh = mesh((vertices.clone(), triangles.clone()));
        let model = Model::new(&vertices, &triangles);
        assert_eq!(
            mesh.boundary_edges(),
            model.boundary_edges(),
            "{name}: boundary edges"
        );
        for t in 0..triangles.len() {
            let what = |feature: Feature| format!("{name}, triangle {t}, {feature:?}");
            assert_vec_close(
                mesh.feature_normal(id(t), Feature::Face),
                model.face(t),
                1e-14,
                &what(Feature::Face),
            );
            assert!(
                !mesh.on_boundary(id(t), Feature::Face),
                "{}",
                what(Feature::Face)
            );
            for k in 0..3 {
                let edge = Feature::Edge(k as u8);
                assert_vec_close(
                    mesh.feature_normal(id(t), edge),
                    model.edge(t, k),
                    1e-14,
                    &what(edge),
                );
                assert_eq!(
                    mesh.on_boundary(id(t), edge),
                    model.edge_on_boundary(t, k),
                    "{}",
                    what(edge)
                );
                let vertex = Feature::Vertex(k as u8);
                let v = model.vertex_of(t, k);
                assert_vec_close(
                    mesh.feature_normal(id(t), vertex),
                    model.vertex(v),
                    1e-14,
                    &what(vertex),
                );
                assert_eq!(
                    mesh.on_boundary(id(t), vertex),
                    model.vertex_on_boundary(v),
                    "{}",
                    what(vertex)
                );
            }
        }
    }
}

// Criterion 12: the flip.

/// `flipped` turns (v0, v1, v2) into (v0, v2, v1) and negates every normal, with the features
/// renumbered accordingly; flipping twice gives back the original mesh.
#[test]
#[ignore = "FS-107"]
fn flipping_reverses_the_triangles_and_negates_every_normal() {
    for (name, parts) in meshes() {
        let mesh: TriMesh = mesh(parts);
        let flipped = mesh.flipped();
        assert_eq!(flipped.vertices(), mesh.vertices(), "{name}");
        assert_eq!(flipped.boundary_edges(), mesh.boundary_edges(), "{name}");
        assert_eq!(flipped.sharp_edges(), mesh.sharp_edges(), "{name}");
        assert_eq!(flipped.bbox_diagonal(), mesh.bbox_diagonal(), "{name}");
        for (t, &[v0, v1, v2]) in mesh.triangles().iter().enumerate() {
            assert_eq!(flipped.triangles()[t], [v0, v2, v1], "{name}, triangle {t}");
            assert_vec_close(
                flipped.face_normal(id(t)),
                -mesh.face_normal(id(t)),
                1e-15,
                &format!("{name}, triangle {t}, face"),
            );
            // Feature k of the flipped triangle and the original's feature it lies on.
            for (flipped_feature, original) in [
                (Feature::Face, Feature::Face),
                (Feature::Edge(0), Feature::Edge(2)),
                (Feature::Edge(1), Feature::Edge(1)),
                (Feature::Edge(2), Feature::Edge(0)),
                (Feature::Vertex(0), Feature::Vertex(0)),
                (Feature::Vertex(1), Feature::Vertex(2)),
                (Feature::Vertex(2), Feature::Vertex(1)),
            ] {
                let what = format!("{name}, triangle {t}, {flipped_feature:?}");
                assert_vec_close(
                    flipped.feature_normal(id(t), flipped_feature),
                    -mesh.feature_normal(id(t), original),
                    1e-15,
                    &what,
                );
                assert_eq!(
                    flipped.on_boundary(id(t), flipped_feature),
                    mesh.on_boundary(id(t), original),
                    "{what}"
                );
            }
        }
        assert_eq!(flipped.flipped(), mesh, "{name}: flipping twice");
    }
}

// Criterion 5: surfaces that fold back on themselves, where the face normals cancel.

/// Two triangles folded along their shared edge (a, b): (a, b, c) and (b, a, d), with a = 0,
/// b = (1, 0, 0), c = (0, 1, 0) and d = (0.5, 2, z). Their face normals are (0, 0, 1) and
/// (0, z, −2)/|(0, z, −2)|, so |n1 + n2| ≈ z/2.
fn fold(z: f64) -> Parts {
    let vertices = vec![
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.5, 2.0, z),
    ];
    (vertices, vec![tri(0, 1, 2), tri(1, 0, 3)])
}

/// A needle: three triangles from the apex (0, 0, 1) down to (2s, 0, 0), (−s, 2s, 0) and
/// (−s, −s, 0), oriented outward. Around the apex, |Σ θi ni| / Σ θi ≈ 0.92 s, although no two
/// of its faces are near opposite.
fn needle(s: f64) -> Parts {
    let vertices = vec![
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(2.0 * s, 0.0, 0.0),
        Vec3::new(-s, 2.0 * s, 0.0),
        Vec3::new(-s, -s, 0.0),
    ];
    (vertices, vec![tri(0, 1, 2), tri(0, 2, 3), tri(0, 3, 1)])
}

/// A double-sided triangle, (a, b, c) and (a, c, b), is a closed and consistently oriented
/// surface whose face normals cancel at every edge and vertex: FoldedSurface lists them all,
/// from `TriMesh::new` and from an STL file.
#[test]
#[ignore = "FS-107"]
fn a_double_sided_triangle_folds_at_every_edge_and_vertex() {
    let expected = Err(GeomError::FoldedSurface {
        edges: vec![edge(0, 1), edge(0, 2), edge(1, 2)],
        vertices: [0, 1, 2].map(VertexId::new).to_vec(),
    });
    let vertices = vec![
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
    ];
    assert_eq!(
        TriMesh::new(vertices, vec![tri(0, 1, 2), tri(0, 2, 1)]),
        expected
    );
    let (a, b, c) = ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let bytes = binary_stl(b"", &[facet([a, b, c]), facet([a, c, b])]);
    assert_eq!(
        read_stl(&bytes, LengthUnit::Millimetre).map(|import| import.mesh),
        expected,
        "from an STL file"
    );
}

/// An interior edge folds when |n1 + n2| <= 2·10⁻⁶: the fold of exactly 180° (z = 0) and the
/// one at |n1 + n2| = 1.8·10⁻⁶ (z = 3.6·10⁻⁶) fold at their edge, and not at their vertices,
/// whose angles differ; at 2.2·10⁻⁶ (z = 4.4·10⁻⁶) the mesh is accepted.
#[test]
#[ignore = "FS-107"]
fn two_triangles_folded_by_180_degrees_fold_at_their_edge() {
    for z in [0.0, 3.6e-6] {
        let (vertices, triangles) = fold(z);
        assert_eq!(
            TriMesh::new(vertices, triangles),
            Err(GeomError::FoldedSurface {
                edges: vec![edge(0, 1)],
                vertices: Vec::new(),
            }),
            "z = {z}"
        );
    }
    assert_eq!(mesh(fold(4.4e-6)).triangles().len(), 2);
}

/// A vertex folds when |Σ θi ni| <= 10⁻⁶ Σ θi, also where no edge folds: the apex of the
/// needle folds at 0.875·10⁻⁶ (s = 0.95·10⁻⁶), not at 1.15·10⁻⁶ (s = 1.25·10⁻⁶), with the
/// angles θi = atan2(|e1 × e2|, e1 · e2) of `TriMesh::feature_normal`. With `acos`, which keeps
/// only about 5 digits of these angles of about 2·10⁻⁶ rad, the ratio would be about 4.8·10⁻⁶;
/// without the angles as weights, |Σ ni| / 3 would be 0.058.
#[test]
#[ignore = "FS-107"]
fn the_tip_of_a_needle_folds_at_its_vertex() {
    let (vertices, triangles) = needle(0.95e-6);
    assert_eq!(
        TriMesh::new(vertices, triangles),
        Err(GeomError::FoldedSurface {
            edges: Vec::new(),
            vertices: vec![VertexId::new(0)],
        })
    );
    assert_eq!(mesh(needle(1.25e-6)).triangles().len(), 3);
}

/// The edge checks come before the folds: a double-sided triangle beside two triangles that
/// run along their shared edge (3, 4) the same way gives InconsistentEdges.
#[test]
#[ignore = "FS-107"]
fn the_edge_checks_come_before_the_folds() {
    let vertices = vec![
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(5.0, 0.0, 0.0),
        Vec3::new(6.0, 0.0, 0.0),
        Vec3::new(5.0, 1.0, 0.0),
        Vec3::new(5.0, -1.0, 0.0),
    ];
    let triangles = vec![tri(0, 1, 2), tri(0, 2, 1), tri(3, 4, 5), tri(3, 4, 6)];
    assert_eq!(
        TriMesh::new(vertices, triangles),
        Err(GeomError::InconsistentEdges {
            edges: vec![edge(3, 4)],
        })
    );
}
