//! Behaviour that review round 1 found no test for (FS-107): a sliver that scaling makes
//! degenerate, a used vertex whose angles all round to zero, the border cases of the region
//! test, and ASCII numbers parsed straight to f32.

mod common;

use common::{ascii_stl, binary_stl, bits, facet, to_vec3, tri};
use formsim_core::math::Vec3;
use formsim_geom::{
    Feature, GeomError, LengthUnit, TriMesh, VertexId, closest_on_triangle, read_stl,
};

type Corners = [[f32; 3]; 3];

/// An ordinary triangle, far from the slivers.
const ORDINARY: Corners = [[5000.0, 0.0, 0.0], [5001.0, 0.0, 0.0], [5000.0, 1.0, 0.0]];

/// The cross product (v1 − v0) × (v2 − v0) of the f32 corners as f64, scaled by `scale` first.
fn cross(corners: Corners, scale: f64) -> Vec3 {
    let [p, q, r] = corners.map(|c| to_vec3(c) * scale);
    (q - p).cross(&(r - p))
}

/// A sliver whose cross product is not zero before the scaling but exactly zero after it, in
/// one unit and not in the other two: the unit decides whether it is removed. Step 4 of
/// `TriMesh::from_f32_corners` removes it, and nothing else does.
#[test]
#[allow(
    clippy::excessive_precision,
    reason = "the exact f32 values, written as the f64 numbers they equal"
)]
fn a_sliver_that_scaling_makes_degenerate_is_removed_in_that_unit_only() {
    // Zero only in inches, and zero only in metres.
    let slivers: [(LengthUnit, Corners); 2] = [
        (
            LengthUnit::Inch,
            [
                [1.2609699525864548e-13, 3.6223265055881915e-13, 0.0],
                [1_454.105_468_75, 1_304.445_312_5, 0.0],
                [814.667_968_75, 730.820_312_5, 0.0],
            ],
        ),
        (
            LengthUnit::Metre,
            [
                [-1.1637505941005342e-14, 1.6701316233312148e-14, 0.0],
                [268.226_562_5, -47.648_437_5, 0.0],
                [779.974_609_375, -138.556_640_625, 0.0],
            ],
        ),
    ];
    for (zero_in, sliver) in slivers {
        assert_ne!(
            cross(sliver, 1.0),
            Vec3::zeros(),
            "{zero_in:?}: the test needs a cross product that is not zero before scaling"
        );
        let bytes = binary_stl(b"", &[facet(sliver), facet(ORDINARY)]);
        for unit in [LengthUnit::Millimetre, LengthUnit::Metre, LengthUnit::Inch] {
            let zero = cross(sliver, unit.to_mm()) == Vec3::zeros();
            assert_eq!(zero, unit == zero_in, "{zero_in:?} sliver in {unit:?}");
            let what = format!("{zero_in:?} sliver in {unit:?}");
            let result = read_stl(&bytes, unit);
            if !zero && (zero_in, unit) == (LengthUnit::Metre, LengthUnit::Inch) {
                // The sliver stays, and one of its angles rounds to zero: it folds there.
                assert_eq!(
                    result.map(|import| import.mesh),
                    Err(GeomError::FoldedSurface {
                        edges: Vec::new(),
                        vertices: vec![VertexId::new(2)],
                    }),
                    "{what}"
                );
                continue;
            }
            let report = result.expect("a valid file").report;
            assert_eq!(
                (
                    report.triangles_read,
                    report.degenerate_removed,
                    report.triangles
                ),
                if zero { (2, 1, 1) } else { (2, 0, 2) },
                "{what}"
            );
        }
    }
}

/// A used vertex whose angles all round to zero still gets the fold check, and does not get
/// a zero normal: the facet (0, 0, 0), (1, 0, 0), (1e20, 1, 0) has equal edges out of its last
/// vertex in f64, so the angle there is atan2(0, ·) = 0, and |Σ θi ni| <= 10⁻⁶ Σ θi holds.
#[test]
fn a_used_vertex_whose_angles_round_to_zero_folds() {
    let corners: Corners = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1e20, 1.0, 0.0]];
    let [p, q, r] = corners.map(to_vec3);
    assert_eq!(
        p - r,
        q - r,
        "the test needs equal edges out of the last vertex"
    );
    let expected = Err(GeomError::FoldedSurface {
        edges: Vec::new(),
        vertices: vec![VertexId::new(2)],
    });
    let bytes = binary_stl(b"", &[facet(corners)]);
    assert_eq!(
        read_stl(&bytes, LengthUnit::Millimetre).map(|import| import.mesh),
        expected
    );
    assert_eq!(TriMesh::new(vec![p, q, r], vec![tri(0, 1, 2)]), expected);
}

fn v(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A point exactly on the border of two regions gets the first region's feature, in the order
/// of geometry.md: vertex a, vertex b, edge ab, vertex c, edge ac, edge bc. A point exactly
/// above a boundary edge must give the edge, not the face, so that contact finds no contact.
#[test]
fn a_point_on_the_border_of_two_regions_gets_the_first_regions_feature() {
    let (a, b, c) = (v(0.0, 0.0, 0.0), v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0));
    for (x, feature, p) in [
        (v(-1.0, 0.0, 0.0), Feature::Vertex(0), a),
        (v(0.0, -1.0, 0.0), Feature::Vertex(0), a),
        (v(1.0, -1.0, 0.0), Feature::Vertex(1), b),
        (v(-1.0, 1.0, 0.0), Feature::Vertex(2), c),
        (v(0.5, 0.0, 1.0), Feature::Edge(0), v(0.5, 0.0, 0.0)),
        (v(0.5, 0.5, 1.0), Feature::Edge(1), v(0.5, 0.5, 0.0)),
        (v(0.0, 0.5, 1.0), Feature::Edge(2), v(0.0, 0.5, 0.0)),
    ] {
        let (point, _, found) = closest_on_triangle(x, a, b, c);
        assert_eq!(found, feature, "x = {x:?}");
        assert_eq!(bits(point), bits(p), "x = {x:?}");
    }
}

/// ASCII numbers are parsed as f32 directly, which rounds once. 1.0000000596046447753906251
/// lies 10⁻²⁵ above 1 + 2⁻²⁴, the midpoint between 1 and 1 + 2⁻²³, so it rounds to
/// 1 + 2⁻²³ (0x3F800001). Parsed as f64 and cast, it would round to the midpoint first and
/// then, ties to even, to 1.0.
#[test]
fn ascii_numbers_round_once_to_f32() {
    let text = "solid t\n facet normal 0 0 1\n outer loop\n \
                vertex 1.0000000596046447753906251 0 0\n vertex 2 0 0\n vertex 1 1 0\n \
                endloop\n endfacet\nendsolid t\n";
    let import = read_stl(text.as_bytes(), LengthUnit::Millimetre).expect("a valid file");
    let expected = f64::from(f32::from_bits(0x3F80_0001));
    assert_eq!(import.mesh.vertices()[0].x.to_bits(), expected.to_bits());
    // The test file is not trivially the cube's: the writer of the other tests prints the
    // shortest text of an f32, which never rounds twice.
    let shortest = ascii_stl(&[(
        "t",
        &[facet([
            [f32::from_bits(0x3F80_0001), 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
        ])],
    )]);
    let again = read_stl(shortest.as_bytes(), LengthUnit::Millimetre).expect("a valid file");
    assert_eq!(again.mesh.vertices()[0].x.to_bits(), expected.to_bits());
}
