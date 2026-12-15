//! Welded triangle meshes with their normals (geometry.md, "Welding" and "Normals").

use formsim_core::math::Vec3;

use crate::{Feature, GeomError};

formsim_core::define_id!(
    VertexId,
    "A vertex of a triangle mesh: its index in [`TriMesh::vertices`]."
);
formsim_core::define_id!(
    TriId,
    "A triangle of a triangle mesh: its index in [`TriMesh::triangles`]."
);

/// What welding did ([`TriMesh::from_f32_corners`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeldReport {
    /// The triangles given.
    pub triangles_read: usize,
    /// The degenerate triangles removed: two corners welded into one vertex, or zero area in
    /// f64, before or after the scaling ([`TriMesh::from_f32_corners`], steps 3 and 4).
    pub degenerate_removed: usize,
}

/// A rigid tool's surface: a consistently oriented triangle mesh in which every edge belongs
/// to one triangle (a boundary edge) or two, with the face normals and the pseudo-normals of
/// its edges and vertices (geometry.md, "Normals").
///
/// The private fields are the scaffold's suggestion; the implementer may change them.
#[derive(Clone, Debug, PartialEq)]
pub struct TriMesh {
    /// The vertices in mm.
    vertices: Vec<Vec3>,
    /// The triangles (v0, v1, v2), counterclockwise seen from the side the normal points to.
    triangles: Vec<[VertexId; 3]>,
    /// Per triangle, the unit face normal.
    face_normals: Vec<Vec3>,
    /// Per triangle and edge k (corner k to corner (k + 1) mod 3), the triangle on the other
    /// side of the edge, or None on a boundary edge.
    neighbours: Vec<[Option<TriId>; 3]>,
    /// Per vertex, the angle-weighted pseudo-normal; zero for a vertex that no triangle uses,
    /// since normalising its zero sum would give NaN, and a NaN would make the mesh unequal
    /// to itself.
    vertex_normals: Vec<Vec3>,
    /// Per vertex, whether it lies on a boundary edge.
    vertex_on_boundary: Vec<bool>,
    /// The number of boundary edges.
    boundary_edges: usize,
    /// The number of interior edges whose face normals are more than 120° apart.
    sharp_edges: usize,
    /// L: the diagonal of the bounding box of the vertices the triangles use.
    bbox_diagonal: f64,
}

impl TriMesh {
    /// Welds the corners of triangles read from a file, and builds the mesh in mm
    /// (geometry.md, "Welding"). `scale` converts the file's unit to mm
    /// ([`crate::LengthUnit::to_mm`]). In this order:
    ///
    /// 1. A corner coordinate that is NaN or infinite gives [`GeomError::NotFinite`] for the
    ///    first such triangle in the order given, before anything else is checked.
    /// 2. −0.0 becomes +0.0. Corners weld into one vertex when their three f32 coordinates are
    ///    equal, found by sorting with `f32::total_cmp` on x, then y, then z, and merging runs
    ///    of equal corners: never a hash map, never a tolerance.
    /// 3. A triangle with two corners welded into one vertex, or whose cross product
    ///    (v1 − v0) × (v2 − v0) of the unscaled corners `x as f64` is zero, is degenerate: it
    ///    is removed and counted. So whether a triangle is removed does not depend on the
    ///    unit.
    /// 4. Each coordinate becomes `(x as f64) * scale`, bit for bit. A remaining triangle
    ///    whose cross product of the scaled corners is zero is removed and counted too. No
    ///    such triangle is known for the three units; the rule makes sure that every triangle
    ///    of the mesh has a normal, so that [`GeomError::ZeroArea`] never comes from here.
    ///    The other triangles keep their order. With none left, [`GeomError::Empty`].
    /// 5. The vertices are numbered in order of first appearance in the remaining triangles
    ///    (triangle order, then corner order), so every vertex belongs to a triangle and the
    ///    numbering does not depend on the sort.
    /// 6. The edge checks, the normals and the fold check of [`TriMesh::new`].
    ///
    /// # Errors
    ///
    /// [`GeomError::NotFinite`], [`GeomError::Empty`], [`GeomError::NonManifoldEdges`],
    /// [`GeomError::InconsistentEdges`] and [`GeomError::FoldedSurface`], as above.
    ///
    /// # Panics
    ///
    /// When `scale` is not positive and finite: 0 would remove every triangle and give a
    /// misleading [`GeomError::Empty`], and a negative scale would mirror the tool.
    pub fn from_f32_corners(
        corners: &[[[f32; 3]; 3]],
        scale: f64,
    ) -> Result<(TriMesh, WeldReport), GeomError> {
        assert!(
            scale > 0.0 && scale.is_finite(),
            "the scale to mm must be positive and finite, not {scale}"
        );
        todo!(
            "FS-107: weld {} triangles and scale them by {scale}",
            corners.len()
        )
    }

    /// Builds a mesh from vertices in mm and the triangles that refer to them, and computes
    /// its normals (geometry.md, "Normals"). The checks, in this order:
    ///
    /// 1. No triangle: [`GeomError::Empty`].
    /// 2. Each triangle in order, with the first check it fails: a vertex index not below
    ///    `vertices.len()` gives [`GeomError::IndexOutOfRange`]; a corner coordinate that is
    ///    NaN or infinite, [`GeomError::NotFinite`]; a zero cross product
    ///    (v1 − v0) × (v2 − v0), [`GeomError::ZeroArea`] (a triangle with a repeated vertex
    ///    has one). The error names the first triangle that fails.
    /// 3. The edges, found by sorting the triangles' undirected edges (never a hash map): if
    ///    any edge belongs to three or more triangles, [`GeomError::NonManifoldEdges`];
    ///    otherwise, if two triangles run along an edge in the same direction,
    ///    [`GeomError::InconsistentEdges`]. Each lists every such edge as (lower vertex,
    ///    higher vertex), in ascending order.
    /// 4. The normals, and the folds (geometry.md, "Normals"). Where the face normals around
    ///    an interior edge or a vertex cancel, the surface folds back on itself and contact
    ///    has no normal there: [`GeomError::FoldedSurface`]. An interior edge folds when
    ///    |n1 + n2| <= 2·10⁻⁶ for the face normals n1 and n2 of its two triangles, that is
    ///    when the faces are within 2·10⁻⁶ rad of opposite (a double-sided sheet, or a fold of
    ///    180°). A vertex folds when |Σ θi ni| <= 10⁻⁶ Σ θi over its triangles i, with θi the
    ///    triangle's angle at the vertex, computed as for the vertex normal
    ///    ([`feature_normal`](Self::feature_normal)). The error lists every such edge as
    ///    (lower vertex, higher vertex) and every such vertex, each in ascending order.
    ///
    /// Vertices that no triangle uses are kept in [`vertices`](Self::vertices) but are not
    /// checked, and play no part in the normals, the queries or
    /// [`bbox_diagonal`](Self::bbox_diagonal). Their normal is stored as zero, so that the
    /// mesh equals itself.
    ///
    /// # Errors
    ///
    /// As listed above.
    pub fn new(vertices: Vec<Vec3>, triangles: Vec<[VertexId; 3]>) -> Result<TriMesh, GeomError> {
        todo!(
            "FS-107: a mesh of {} vertices and {} triangles",
            vertices.len(),
            triangles.len()
        )
    }

    /// The vertices in mm, in [`VertexId`] order.
    pub fn vertices(&self) -> &[Vec3] {
        todo!("FS-107: the vertices")
    }

    /// The triangles (v0, v1, v2), in [`TriId`] order.
    pub fn triangles(&self) -> &[[VertexId; 3]] {
        todo!("FS-107: the triangles")
    }

    /// The unit normal of triangle `t` by the right-hand rule:
    /// (v1 − v0) × (v2 − v0), normalised.
    ///
    /// # Panics
    ///
    /// When `t` is not a triangle of this mesh.
    pub fn face_normal(&self, t: TriId) -> Vec3 {
        todo!("FS-107: the face normal of {t:?}")
    }

    /// The contact normal of a feature of triangle `t` (geometry.md, "Normals"):
    ///
    /// - [`Feature::Face`]: the face normal;
    /// - [`Feature::Edge`]: the normalised sum of the face normals of the edge's two
    ///   triangles, or `t`'s face normal on a boundary edge;
    /// - [`Feature::Vertex`]: the normalised sum of the face normals of the vertex's
    ///   triangles, each weighted by the triangle's angle at the vertex (Thürmer and Wüthrich
    ///   1998), not by its area and not unweighted. The angle is
    ///   θ = atan2(|e1 × e2|, e1 · e2), with e1 and e2 the triangle's two edges out of the
    ///   vertex; not `acos` of the normalised dot product, which keeps only about half the
    ///   digits of a small angle (geometry.md, "Normals").
    ///
    /// Hot code: contact calls it for every node in contact in every time step.
    ///
    /// # Panics
    ///
    /// When `t` is not a triangle of this mesh, or the feature's index is not below 3.
    pub fn feature_normal(&self, t: TriId, feature: Feature) -> Vec3 {
        todo!("FS-107: the normal of {feature:?} of {t:?}")
    }

    /// Whether a feature of triangle `t` lies on the open boundary: a boundary edge (an edge
    /// of one triangle only) or a vertex on one. False for [`Feature::Face`]. Contact treats
    /// a closest point on the boundary as no contact (explicit.md, "Contact in M1").
    ///
    /// # Panics
    ///
    /// As [`feature_normal`](Self::feature_normal).
    pub fn on_boundary(&self, t: TriId, feature: Feature) -> bool {
        todo!("FS-107: whether {feature:?} of {t:?} lies on the boundary")
    }

    /// The number of boundary edges: edges of one triangle only.
    pub fn boundary_edges(&self) -> usize {
        todo!("FS-107: the boundary edges")
    }

    /// The number of interior edges whose two face normals are more than 120° apart (their
    /// dot product is below −0.5): knife edges, where the contact search radius can miss a
    /// node (explicit.md, "Contact in M1").
    pub fn sharp_edges(&self) -> usize {
        todo!("FS-107: the sharp edges")
    }

    /// L of geometry.md: the diagonal of the bounding box of the vertices that the triangles
    /// use.
    pub fn bbox_diagonal(&self) -> f64 {
        todo!("FS-107: the diagonal of the bounding box")
    }

    /// The mesh seen from its other side (the project's flip of a tool, geometry.md,
    /// "Normals"): every triangle (v0, v1, v2) becomes (v0, v2, v1), and every face, edge and
    /// vertex normal is negated. The vertices and the vertex and triangle IDs stay the same.
    /// So edge 0 of a flipped triangle lies along the original's edge 2, edge 1 along edge 1
    /// and edge 2 along edge 0; its vertex 1 is the original's vertex 2, and its vertex 2 the
    /// original's vertex 1. Flipping twice gives back the original mesh exactly.
    pub fn flipped(&self) -> TriMesh {
        todo!("FS-107: the flipped mesh")
    }
}
