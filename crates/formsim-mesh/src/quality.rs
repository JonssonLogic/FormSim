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
    /// Each element's Jacobian ratio, min JI / max |JI| over its corners: 1 for a valid
    /// parallelogram, and 0 or less, or NaN, for an invalid element.
    pub jacobian_ratio: Extremes,
    /// Each element's aspect ratio, max |eI| / min |eI| over its edges.
    pub aspect_ratio: Extremes,
    /// Each element's mean edge length divided by the target size h.
    pub size_ratio: Extremes,
    /// Each element's warpage in degrees: 0 for a planar convex element. A planar element
    /// with a reflex corner gives 180°: one of its triangle pairs folds over.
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
/// - **Jacobian ratio** min JI / max |JI|. For a valid element, where every JI > 0, this is
///   min JI / max JI. An invalid element gives 0 or less, or NaN, so it shows in the
///   extremes: a clockwise element gives −1, not 1.
/// - **Aspect ratio** max |eI| / min |eI|.
/// - **Size ratio** (|e1| + |e2| + |e3| + |e4|)/4 divided by `h`.
/// - **Warpage:** the larger of two angles, in degrees: between the normals of the triangles
///   (x1, x2, x3) and (x1, x3, x4), and between those of (x1, x2, x4) and (x2, x3, x4). A
///   triangle (p, q, r) has the normal (q − p) × (r − p), and the angle between two normals
///   n and m is atan2(|n × m|, n · m). The larger of the two does not depend on which corner
///   is numbered first: numbering from x2 swaps the pairs.
///
/// A metric is NaN when one of its inputs is NaN, or when its formula gives NaN, such as the
/// Jacobian ratio 0/0 of an element collapsed onto a line. The minima and maxima within an
/// element keep a NaN: `f64::min` and `f64::max`, which skip it, do not do here.
///
/// Each metric's minimum and maximum start from its first value. They take the elements in
/// ID order, and the corners of an element in their order:
///
/// - A value replaces the minimum only when it is smaller, and the maximum only when it is
///   larger, so a tie keeps the lowest element ID.
/// - A NaN is the worst value: it replaces a minimum or maximum that is not NaN, and nothing
///   replaces it. So both extremes of a metric with a NaN name the lowest element with one.
///
/// # Panics
///
/// If an element names a node that is not below `mesh.nodes.len()`.
pub fn quality(mesh: &QuadMesh, normal: Vec3, h: f64) -> Option<QualityReport> {
    let elements: Vec<ElementMetrics> = mesh
        .elements
        .iter()
        .map(|element| {
            let corners: [Vec3; 4] = std::array::from_fn(|k| mesh.nodes[element[k].index()]);
            element_metrics(&corners, normal, h)
        })
        .collect();
    Some(QualityReport {
        corner_angle_deg: extremes_of(&elements, |m| (m.corner_min_deg, m.corner_max_deg))?,
        jacobian_ratio: extremes_of(&elements, |m| (m.jacobian_ratio, m.jacobian_ratio))?,
        aspect_ratio: extremes_of(&elements, |m| (m.aspect_ratio, m.aspect_ratio))?,
        size_ratio: extremes_of(&elements, |m| (m.size_ratio, m.size_ratio))?,
        warpage_deg: extremes_of(&elements, |m| (m.warpage_deg, m.warpage_deg))?,
        invalid_elements: elements.iter().filter(|m| m.invalid).count(),
    })
}

/// One element's metrics. A metric that one element has as a range (the corner angles) gives
/// its smallest and largest value; the others give one value, as both ends.
struct ElementMetrics {
    corner_min_deg: f64,
    corner_max_deg: f64,
    jacobian_ratio: f64,
    aspect_ratio: f64,
    size_ratio: f64,
    warpage_deg: f64,
    invalid: bool,
}

/// The metrics of one element with the corners `corners` (mesh.md, "Quality metrics"), about
/// the unit normal `normal`, at the target size `h`.
fn element_metrics(corners: &[Vec3; 4], normal: Vec3, h: f64) -> ElementMetrics {
    // The edges eI = xI+1 − xI, cyclic.
    let edges: [Vec3; 4] = std::array::from_fn(|i| corners[(i + 1) % 4] - corners[i]);
    // Corner I lies between a = eI and b = −eI−1, its two edges out of the corner.
    let corner_pairs: [(Vec3, Vec3); 4] = std::array::from_fn(|i| (edges[i], -edges[(i + 3) % 4]));

    let angles: [f64; 4] = std::array::from_fn(|i| {
        let (a, b) = corner_pairs[i];
        a.cross(&b).norm().atan2(a.dot(&b)).to_degrees()
    });
    let jacobians: [f64; 4] = std::array::from_fn(|i| {
        let (a, b) = corner_pairs[i];
        a.cross(&b).dot(&normal)
    });
    let min_jacobian = jacobians
        .iter()
        .copied()
        .fold(jacobians[0], min_keeping_nan);
    let max_magnitude = jacobians
        .iter()
        .map(|j| j.abs())
        .fold(jacobians[0].abs(), max_keeping_nan);

    let lengths: [f64; 4] = std::array::from_fn(|i| edges[i].norm());
    let longest = lengths.iter().copied().fold(lengths[0], max_keeping_nan);
    let shortest = lengths.iter().copied().fold(lengths[0], min_keeping_nan);
    let mean_length = (lengths[0] + lengths[1] + lengths[2] + lengths[3]) / 4.0;

    // Warpage: the larger angle between the normals of the two triangle pairs.
    let triangle =
        |p: usize, q: usize, r: usize| (corners[q] - corners[p]).cross(&(corners[r] - corners[p]));
    let angle_between = |n: Vec3, m: Vec3| n.cross(&m).norm().atan2(n.dot(&m));
    let pair_a = angle_between(triangle(0, 1, 2), triangle(0, 2, 3));
    let pair_b = angle_between(triangle(0, 1, 3), triangle(1, 2, 3));

    ElementMetrics {
        corner_min_deg: angles.iter().copied().fold(angles[0], min_keeping_nan),
        corner_max_deg: angles.iter().copied().fold(angles[0], max_keeping_nan),
        jacobian_ratio: min_jacobian / max_magnitude,
        aspect_ratio: longest / shortest,
        size_ratio: mean_length / h,
        warpage_deg: max_keeping_nan(pair_a, pair_b).to_degrees(),
        invalid: jacobians.iter().any(|j| j.is_nan() || *j <= 0.0),
    }
}

/// The smaller of `a` and `b`, but NaN if either is NaN: within an element, a NaN keeps.
fn min_keeping_nan(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if b < a {
        b
    } else {
        a
    }
}

/// The larger of `a` and `b`, but NaN if either is NaN: within an element, a NaN keeps.
fn max_keeping_nan(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if b > a {
        b
    } else {
        a
    }
}

/// The extremes of one metric over the elements, in ID order. `range` gives an element's
/// smallest and largest value. A value replaces the minimum only when it is smaller and the
/// maximum only when it is larger, so ties keep the lowest ID; a NaN replaces a minimum or
/// maximum that is not NaN and nothing replaces it. `None` without elements.
fn extremes_of(
    elements: &[ElementMetrics],
    range: impl Fn(&ElementMetrics) -> (f64, f64),
) -> Option<Extremes> {
    let (first, rest) = elements.split_first()?;
    let (lo, hi) = range(first);
    let mut extremes = Extremes {
        min: lo,
        min_element: ElemId::new(0),
        max: hi,
        max_element: ElemId::new(0),
    };
    for (index, element) in rest.iter().enumerate() {
        let id = ElemId::try_from_index(index + 1).expect("a mesh's elements have u32 IDs");
        let (lo, hi) = range(element);
        if !extremes.min.is_nan() && (lo.is_nan() || lo < extremes.min) {
            extremes.min = lo;
            extremes.min_element = id;
        }
        if !extremes.max.is_nan() && (hi.is_nan() || hi > extremes.max) {
            extremes.max = hi;
            extremes.max_element = id;
        }
    }
    Some(extremes)
}
