//! The closest point on a triangle, and over a whole mesh by brute force (geometry.md,
//! "Closest point on a triangle" and "Bounding-volume hierarchy").

use formsim_core::math::Vec3;

use crate::{TriId, TriMesh};

/// The part of a triangle (v0, v1, v2) that a closest point lies on.
///
/// Vertex k is corner k, and edge k runs from corner k to corner (k + 1) mod 3. For the
/// triangle (a, b, c) of geometry.md: `Vertex(0)` is a, `Vertex(1)` b, `Vertex(2)` c;
/// `Edge(0)` is ab, `Edge(1)` bc and `Edge(2)` ca, the table's "edge ac".
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Feature {
    /// The triangle's interior.
    Face,
    /// Edge k, k in 0..3.
    Edge(u8),
    /// Vertex k, k in 0..3.
    Vertex(u8),
}

/// The closest point of a mesh to a query point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClosestPoint {
    /// The triangle the point lies on.
    pub triangle: TriId,
    /// The closest point p, in mm.
    pub point: Vec3,
    /// |x − p|² in mm².
    pub distance_squared: f64,
    /// The feature of the triangle that p lies on, which selects the contact normal
    /// ([`TriMesh::feature_normal`]).
    pub feature: Feature,
}

/// The closest point to `x` on the triangle (a, b, c), by Ericson's region test exactly as
/// geometry.md, "Closest point on a triangle", writes it: the regions tested in its order
/// (vertex a, vertex b, edge ab, vertex c, edge ac, edge bc, face), with its comparisons,
/// so that a point on the border of two regions gets the first region's feature.
///
/// Returns the point p, the squared distance computed as `(x - p).norm_squared()`, and the
/// feature, numbered as [`Feature`] says. The triangle is not degenerate. Hot code: no
/// allocation, no panic.
pub fn closest_on_triangle(x: Vec3, a: Vec3, b: Vec3, c: Vec3) -> (Vec3, f64, Feature) {
    todo!("FS-107: the closest point to {x:?} on ({a:?}, {b:?}, {c:?})")
}

/// The closest point of `mesh` to `x` within `radius`, by [`closest_on_triangle`] on every
/// triangle, with the corners in the triangle's order (v0, v1, v2):
///
/// - a triangle is a candidate when its squared distance is at most `radius * radius`, so
///   a triangle at exactly `radius` is one;
/// - the result is the candidate with the smallest squared distance, and on an exact tie
///   the lowest triangle index;
/// - with no candidate, None.
///
/// `radius` is zero or positive, and may be infinite. The reference that
/// [`Bvh::closest`](crate::Bvh::closest) must equal bit for bit; tests and checks use it,
/// contact does not.
pub fn closest_brute_force(mesh: &TriMesh, x: Vec3, radius: f64) -> Option<ClosestPoint> {
    let _ = mesh;
    todo!("FS-107: the closest point to {x:?} within {radius}, over every triangle")
}
