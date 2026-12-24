//! Structured all-quad meshes of a rectangle and a circle (mesh.md, "Rectangle" and
//! "Circle").

use formsim_core::id::NodeId;
use formsim_core::math::{Vec2, Vec3};

use crate::MeshError;

/// An all-quad mesh.
#[derive(Clone, Debug, PartialEq)]
pub struct QuadMesh {
    /// The node positions in mm, in [`NodeId`] order.
    pub nodes: Vec<Vec3>,
    /// Each element's four nodes, counterclockwise about the blank normal (mesh.md,
    /// "Conventions"), in `ElemId` order.
    pub elements: Vec<[NodeId; 4]>,
}

impl QuadMesh {
    /// The nodes on the mesh's boundary, each once, in ascending order: the nodes of the edges
    /// that belong to one element only.
    ///
    /// An edge is the unordered pair of two consecutive nodes of an element, corner k and
    /// corner (k + 1) mod 4: the edge from a to b of one element and the edge from b to a of
    /// its neighbour are the same edge. Find the edges by sorting them, not with a hash map,
    /// so that nothing depends on hash order (ARCHITECTURE.md, "Threads and determinism").
    ///
    /// Nodes that no element names are not on the boundary. A mesh without elements has no
    /// boundary nodes.
    pub fn boundary_nodes(&self) -> Vec<NodeId> {
        todo!("FS-103: the nodes of the edges of one element only, ascending")
    }
}

/// A rectangular blank: the corner (x0, y0) and the sizes W and H, in mm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rectangle {
    /// The corner (x0, y0) with the smallest coordinates.
    pub corner: Vec2,
    /// The width W along X.
    pub width: f64,
    /// The height H along Y.
    pub height: f64,
}

impl Rectangle {
    /// The divisions (nx, ny) = (max(1, round(W/h)), max(1, round(H/h))) of mesh.md,
    /// "Rectangle", for the target element size h. `round` is `f64::round`, which rounds half
    /// away from zero (mesh.md, "Conventions"): W/h = 2.5 gives 3, where rounding half to even
    /// would give 2.
    ///
    /// # Errors
    ///
    /// In this order:
    ///
    /// 1. [`MeshError::InvalidSize`] for the first of the width
    ///    ([`Size::Width`](crate::Size::Width)), the height
    ///    ([`Size::Height`](crate::Size::Height)) and h
    ///    ([`Size::ElementSize`](crate::Size::ElementSize)) that is zero, negative or not
    ///    finite.
    /// 2. [`MeshError::TooManyNodes`] when the node count (nx + 1)(ny + 1) exceeds 2³², the
    ///    number of u32 IDs. The count is computed in f64, from nx and ny as f64, before they
    ///    are converted to `usize`, so that it cannot overflow; W/h may itself be infinite.
    pub fn divisions(&self, h: f64) -> Result<(usize, usize), MeshError> {
        todo!("FS-103: mesh.md, Rectangle: (nx, ny) at h = {h}, with the checks above")
    }

    /// The mesh of mesh.md, "Rectangle", in the plane z = z0, with (nx, ny) from
    /// [`divisions`](Self::divisions):
    ///
    /// - **Nodes:** node (i, j), for i = 0..=nx and j = 0..=ny, has the ID j(nx + 1) + i and
    ///   the position (x0 + W·(i/nx), y0 + H·(j/ny), z0), computed exactly in this order:
    ///   `x0 + w * (i as f64 / nx as f64)`, and the same for y. The quotient comes first, so
    ///   i = nx gives the factor 1 exactly and the last node lies at x0 + W bit for bit, where
    ///   adding W/nx up nx times can miss it (mesh.md, "Conventions").
    /// - **Elements:** element (i, j), for i = 0..nx and j = 0..ny, has the ID j·nx + i and
    ///   the nodes (i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1): counterclockwise about +Z.
    ///
    /// The corner and z0 are not checked: a coordinate that is not finite gives nodes with
    /// coordinates that are not finite. The project's validation rejects such numbers before
    /// a blank is meshed (FS-101).
    ///
    /// # Errors
    ///
    /// Those of [`divisions`](Self::divisions), found before anything is allocated.
    pub fn mesh(&self, z0: f64, h: f64) -> Result<QuadMesh, MeshError> {
        todo!("FS-103: mesh.md, Rectangle: the mesh at z0 = {z0}, h = {h}")
    }
}

/// A circular blank: the centre and the radius R, in mm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Circle {
    /// The centre c.
    pub centre: Vec2,
    /// The radius R.
    pub radius: f64,
}

impl Circle {
    /// The divisions (N, M) of mesh.md, "Circle", for the target element size h, with
    /// s = R/2, the half-side of the inner square:
    ///
    /// - N = max(2, round((2s + πR/2)/(2h))), the elements along each side of the square and
    ///   each quarter arc, computed as `(2.0 * s + PI * r / 2.0) / (2.0 * h)`;
    /// - M = max(1, round((R − s)/h)), the elements across each outer block, computed as
    ///   `(r - s) / h`.
    ///
    /// `round` is `f64::round`, which rounds half away from zero: R 50 with h 2 gives
    /// (R − s)/h = 12.5 and M = 13, where rounding half to even would give 12 (mesh.md,
    /// "Reference values").
    ///
    /// # Errors
    ///
    /// In this order:
    ///
    /// 1. [`MeshError::InvalidSize`] for the first of the radius
    ///    ([`Size::Radius`](crate::Size::Radius)) and h
    ///    ([`Size::ElementSize`](crate::Size::ElementSize)) that is zero, negative or not
    ///    finite.
    /// 2. [`MeshError::TooManyNodes`] when the node count (N + 1)² + 4NM exceeds 2³², the
    ///    number of u32 IDs. The count is computed in f64, from N and M as f64, before they
    ///    are converted to `usize`, so that it cannot overflow; (2s + πR/2)/(2h) and
    ///    (R − s)/h may themselves be infinite.
    pub fn divisions(&self, h: f64) -> Result<(usize, usize), MeshError> {
        todo!("FS-103: mesh.md, Circle: (N, M) at h = {h}, with the checks above")
    }

    /// The O-grid of mesh.md, "Circle", in the plane z = z0, with (N, M) from
    /// [`divisions`](Self::divisions), s = R/2 and c the centre:
    ///
    /// - **The inner square:** (N + 1)² nodes, node (i, j) for i, j = 0..=N with the ID
    ///   j(N + 1) + i at c + (−s + 2s·(i/N), −s + 2s·(j/N)), i/N computed first; its N²
    ///   elements numbered and connected as the rectangle's with nx = ny = N, IDs 0 to N² − 1.
    /// - **Ring positions:** p = bN + k, for the block b = 0 (east), 1 (north), 2 (west) or
    ///   3 (south) and k = 0..N, runs counterclockwise from the ray through the square's corner
    ///   at −45°. Its square point Sp is the k-th node along side b of the square,
    ///   counterclockwise: (i, j) = (N, k) for b = 0, (N − k, N) for b = 1, (0, N − k) for
    ///   b = 2 and (k, 0) for b = 3. Its circle point is Cp = c + R(cos φp, sin φp) with
    ///   φp = −π/4 + p·π/(2N).
    /// - **Ring nodes:** node (m, p), for the ring m = 1..=M and p = 0..4N, has the ID
    ///   (N + 1)² + (m − 1)·4N + p and the position (1 − t)·Sp + t·Cp with t = m/M computed
    ///   first, so that for m = M, where t = 1, the position is Cp exactly. Ring 0 is the
    ///   square's boundary: node (0, p) is the square node Sp, not a node of its own.
    /// - **Outer elements:** for m = 0..M and p = 0..4N, the element with the ID
    ///   N² + m·4N + p has the nodes (m, p), (m + 1, p), (m + 1, p + 1), (m, p + 1), with
    ///   p + 1 taken modulo 4N: outward, then counterclockwise, so counterclockwise about +Z.
    ///
    /// The mesh has (N + 1)² + 4NM nodes and N² + 4NM elements. It is a polygon inscribed in
    /// the circle, so its area is 2N R² sin(π/(2N)), slightly less than πR².
    ///
    /// The centre and z0 are not checked, as in [`Rectangle::mesh`].
    ///
    /// # Errors
    ///
    /// Those of [`divisions`](Self::divisions), found before anything is allocated.
    pub fn mesh(&self, z0: f64, h: f64) -> Result<QuadMesh, MeshError> {
        todo!("FS-103: mesh.md, Circle: the O-grid at z0 = {z0}, h = {h}")
    }
}
