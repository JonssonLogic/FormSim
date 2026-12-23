//! The quality report of a quad mesh (mesh.md, "Quality metrics"; R-MESH-01).

use formsim_core::id::ElemId;
use formsim_core::math::Vec3;

use crate::QuadMesh;

/// The minimum and the maximum of one metric over a mesh, with the element where each
/// occurs: the lowest element ID on ties.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Extremes {
    /// The smallest value.
    pub min: f64,
    /// The lowest-numbered element with the smallest value.
    pub min_element: ElemId,
    /// The largest value.
    pub max: f64,
    /// The lowest-numbered element with the largest value.
    pub max_element: ElemId,
}

/// The quality report of a quad mesh (mesh.md, "Quality metrics"), which every blank mesh
/// gives (R-MESH-01). [`quality`] defines the metrics.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QualityReport {
    /// The corner angles θI in degrees, over the four corners of every element.
    pub corner_angle_deg: Extremes,
    /// Each element's Jacobian ratio, min JI / max JI over its corners: 1 for a
    /// parallelogram.
    pub jacobian_ratio: Extremes,
    /// Each element's aspect ratio, max |eI| / min |eI| over its edges.
    pub aspect_ratio: Extremes,
    /// Each element's mean edge length divided by the target size h.
    pub size_ratio: Extremes,
    /// Each element's warpage in degrees: 0 for a planar element.
    pub warpage_deg: Extremes,
    /// The number of invalid elements: those with a corner Jacobian that is not positive.
    pub invalid_elements: usize,
}

/// The quality report of `mesh` (mesh.md, "Quality metrics"), with `normal` the blank's
/// unit normal and `h` the target element size (h > 0). `None` for a mesh without elements.
///
/// For an element with the corners x1, x2, x3, x4 in its node order, the edges
/// eI = xI+1 − xI (cyclic, so e4 = x1 − x4) and, at corner I, a = eI and b = −eI−1, its two
/// edges out of the corner:
///
/// - **Corner angle** θI = atan2(|a × b|, a · b) in degrees, between 0° and 180°. Not
///   `acos` of the normalised dot product, which keeps only about half the digits of a small
///   angle (geometry.md, "Normals").
/// - **Corner Jacobian** JI = (a × b) · `normal`. The element is invalid when any JI is not
///   positive (≤ 0, or NaN): a clockwise element has JI < 0 at every corner, a non-convex
///   element at its reflex corner.
/// - **Jacobian ratio** min JI / max JI.
/// - **Aspect ratio** max |eI| / min |eI|.
/// - **Size ratio** (|e1| + |e2| + |e3| + |e4|)/4 divided by `h`.
/// - **Warpage:** the larger of two angles, in degrees: between the normals of the triangles
///   (x1, x2, x3) and (x1, x3, x4), and between those of (x1, x2, x4) and (x2, x3, x4). A
///   triangle (p, q, r) has the normal (q − p) × (r − p), and the angle between two normals
///   n and m is atan2(|n × m|, n · m). The larger of the two does not depend on which corner
///   is numbered first: numbering from x2 swaps the pairs.
///
/// The extremes take the elements in ID order, and the corners of an element in their order.
/// A value replaces the current minimum only when it is smaller, and the maximum only when it
/// is larger, so a tie keeps the lowest element ID.
///
/// # Panics
///
/// If an element names a node that is not below `mesh.nodes.len()`.
pub fn quality(mesh: &QuadMesh, normal: Vec3, h: f64) -> Option<QualityReport> {
    todo!(
        "FS-103: the quality report of {} elements about {normal:?} at h = {h}",
        mesh.elements.len()
    )
}
