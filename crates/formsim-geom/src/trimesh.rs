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
#[derive(Clone, Debug, PartialEq)]
pub struct TriMesh {
    /// The vertices in mm.
    vertices: Vec<Vec3>,
    /// The triangles (v0, v1, v2), counterclockwise seen from the side the normal points to.
    triangles: Vec<[VertexId; 3]>,
    /// Per triangle, the unit face normal.
    face_normals: Vec<Vec3>,
    /// Per triangle and edge k, the pseudo-normal of the edge: the normalised sum of the two
    /// face normals, or the triangle's face normal on a boundary edge.
    edge_normals: Vec<[Vec3; 3]>,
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
    ///    is removed and counted. So this step does not depend on the unit.
    /// 4. Each coordinate becomes `(x as f64) * scale`, bit for bit. A remaining triangle
    ///    whose cross product of the scaled corners is exactly zero is removed and counted
    ///    too. Such slivers exist: f32 corners whose cross product is not zero before the
    ///    scaling and rounds to zero after it, in one unit and not in the others (the test
    ///    `a_sliver_that_scaling_makes_degenerate_is_removed_in_that_unit_only`). For them
    ///    the unit decides the outcome (geometry.md, "Welding"): the sliver is removed in one
    ///    unit, and in another it stays, and its vertex angles can round to zero, which gives
    ///    [`GeomError::FoldedSurface`] in step 6. The rule makes sure that every triangle of
    ///    the mesh has a normal, so that [`GeomError::ZeroArea`] never comes from here. The
    ///    remaining triangles keep their file order. With none left, [`GeomError::Empty`].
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
        // 1. The first triangle with a coordinate that is not finite.
        if let Some(triangle) = corners
            .iter()
            .position(|t| t.iter().flatten().any(|x| !x.is_finite()))
        {
            return Err(GeomError::NotFinite { triangle });
        }
        // 2. Weld: sort the corners (triangle, corner) by their coordinates, −0.0 as +0.0,
        // with the position as the last key, and number the runs of equal corners.
        let key = |c: usize| corners[c / 3][c % 3].map(|x| if x == 0.0 { 0.0 } else { x });
        let mut sorted: Vec<usize> = (0..3 * corners.len()).collect();
        sorted.sort_unstable_by(|&p, &q| {
            let (kp, kq) = (key(p), key(q));
            kp[0]
                .total_cmp(&kq[0])
                .then(kp[1].total_cmp(&kq[1]))
                .then(kp[2].total_cmp(&kq[2]))
                .then(p.cmp(&q))
        });
        let mut welded = vec![0_u32; 3 * corners.len()];
        let mut run = 0_u32;
        for (i, &c) in sorted.iter().enumerate() {
            if i > 0 && key(sorted[i - 1]) != key(c) {
                run += 1;
            }
            welded[c] = run;
        }
        // 3. The triangles that stay: three distinct vertices and a cross product that is not
        // zero in f64 before the scaling. 4. And after it.
        let mut kept: Vec<usize> = Vec::new();
        for t in 0..corners.len() {
            let [a, b, c] = [welded[3 * t], welded[3 * t + 1], welded[3 * t + 2]];
            if a == b || b == c || a == c {
                continue;
            }
            let [p, q, r] = [0, 1, 2].map(|k| {
                let [x, y, z] = key(3 * t + k);
                Vec3::new(x.into(), y.into(), z.into())
            });
            if is_zero(&(q - p).cross(&(r - p))) {
                continue;
            }
            let [p, q, r] = [p, q, r].map(|v| v * scale);
            if is_zero(&(q - p).cross(&(r - p))) {
                continue;
            }
            kept.push(t);
        }
        let report = WeldReport {
            triangles_read: corners.len(),
            degenerate_removed: corners.len() - kept.len(),
        };
        // 5. Number the vertices by first appearance in the triangles that stay.
        let mut number = vec![u32::MAX; usize::try_from(run + 1).expect("a few corners")];
        let mut vertices: Vec<Vec3> = Vec::new();
        let mut triangles: Vec<[VertexId; 3]> = Vec::with_capacity(kept.len());
        for &t in &kept {
            let mut ids = [VertexId::new(0); 3];
            for (k, id) in ids.iter_mut().enumerate() {
                let slot = &mut number[welded[3 * t + k] as usize];
                if *slot == u32::MAX {
                    *slot = u32::try_from(vertices.len()).expect("fewer than 2^32 vertices");
                    let [x, y, z] = key(3 * t + k);
                    vertices.push(Vec3::new(
                        f64::from(x) * scale,
                        f64::from(y) * scale,
                        f64::from(z) * scale,
                    ));
                }
                *id = VertexId::new(*slot);
            }
            triangles.push(ids);
        }
        // 6. The edge checks, the normals and the folds.
        Ok((TriMesh::new(vertices, triangles)?, report))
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
        // 1 and 2: the triangles, each with the first check it fails.
        if triangles.is_empty() {
            return Err(GeomError::Empty);
        }
        let mut face_normals = Vec::with_capacity(triangles.len());
        let (mut lo, mut hi) = (Vec3::repeat(f64::INFINITY), Vec3::repeat(f64::NEG_INFINITY));
        for (triangle, ids) in triangles.iter().enumerate() {
            if ids.iter().any(|v| v.index() >= vertices.len()) {
                return Err(GeomError::IndexOutOfRange { triangle });
            }
            let [p, q, r] = ids.map(|v| vertices[v.index()]);
            if [p, q, r].iter().any(|v| !v.iter().all(|x| x.is_finite())) {
                return Err(GeomError::NotFinite { triangle });
            }
            let cross = (q - p).cross(&(r - p));
            if is_zero(&cross) {
                return Err(GeomError::ZeroArea { triangle });
            }
            face_normals.push(cross.normalize());
            for v in [p, q, r] {
                lo = lo.inf(&v);
                hi = hi.sup(&v);
            }
        }

        // 3. The edges: every (lower vertex, higher vertex, triangle, edge number), sorted.
        let triangle_id =
            |t: usize| TriId::new(u32::try_from(t).expect("fewer than 2^32 triangles"));
        let mut uses: Vec<(u32, u32, u32, u8)> = Vec::with_capacity(3 * triangles.len());
        for (t, ids) in triangles.iter().enumerate() {
            for k in 0..3_u8 {
                let (a, b) = (ids[usize::from(k)].0, ids[(usize::from(k) + 1) % 3].0);
                uses.push((a.min(b), a.max(b), triangle_id(t).0, k));
            }
        }
        uses.sort_unstable();
        let mut neighbours = vec![[None; 3]; triangles.len()];
        let mut edge_normals = vec![[Vec3::zeros(); 3]; triangles.len()];
        let mut vertex_on_boundary = vec![false; vertices.len()];
        let (mut boundary_edges, mut sharp_edges) = (0, 0);
        let (mut non_manifold, mut inconsistent, mut folded_edges) =
            (Vec::new(), Vec::new(), Vec::new());
        let mut start = 0;
        while start < uses.len() {
            let (lo_vertex, hi_vertex, ..) = uses[start];
            let end = start
                + uses[start..]
                    .iter()
                    .take_while(|u| (u.0, u.1) == (lo_vertex, hi_vertex))
                    .count();
            let edge = (VertexId::new(lo_vertex), VertexId::new(hi_vertex));
            match uses[start..end] {
                [(_, _, t, k)] => {
                    boundary_edges += 1;
                    vertex_on_boundary[lo_vertex as usize] = true;
                    vertex_on_boundary[hi_vertex as usize] = true;
                    edge_normals[t as usize][usize::from(k)] = face_normals[t as usize];
                }
                [(_, _, t, k), (_, _, u, m)] => {
                    let (t, u) = (t as usize, u as usize);
                    let runs_up =
                        |tri: usize, edge_k: u8| triangles[tri][usize::from(edge_k)].0 == lo_vertex;
                    if runs_up(t, k) == runs_up(u, m) {
                        inconsistent.push(edge);
                    } else {
                        neighbours[t][usize::from(k)] = Some(triangle_id(u));
                        neighbours[u][usize::from(m)] = Some(triangle_id(t));
                        let sum = face_normals[t] + face_normals[u];
                        let norm = sum.norm();
                        if norm <= EDGE_FOLD {
                            folded_edges.push(edge);
                        } else {
                            edge_normals[t][usize::from(k)] = sum / norm;
                            edge_normals[u][usize::from(m)] = sum / norm;
                        }
                        if face_normals[t].dot(&face_normals[u]) < -0.5 {
                            sharp_edges += 1;
                        }
                    }
                }
                _ => non_manifold.push(edge),
            }
            start = end;
        }
        if !non_manifold.is_empty() {
            return Err(GeomError::NonManifoldEdges {
                edges: non_manifold,
            });
        }
        if !inconsistent.is_empty() {
            return Err(GeomError::InconsistentEdges {
                edges: inconsistent,
            });
        }

        // 4. The vertex normals, and the folds at the vertices.
        let mut weighted = vec![Vec3::zeros(); vertices.len()];
        let mut angle_sums = vec![0.0; vertices.len()];
        let mut used = vec![false; vertices.len()];
        for (t, ids) in triangles.iter().enumerate() {
            for k in 0..3 {
                let v = ids[k].index();
                let e1 = vertices[ids[(k + 1) % 3].index()] - vertices[v];
                let e2 = vertices[ids[(k + 2) % 3].index()] - vertices[v];
                let angle = e1.cross(&e2).norm().atan2(e1.dot(&e2));
                weighted[v] += angle * face_normals[t];
                angle_sums[v] += angle;
                used[v] = true;
            }
        }
        let mut folded_vertices = Vec::new();
        let mut vertex_normals = vec![Vec3::zeros(); vertices.len()];
        for (v, (sum, &angles)) in weighted.iter().zip(&angle_sums).enumerate() {
            if !used[v] {
                continue; // no triangle uses the vertex
            }
            let norm = sum.norm();
            if norm <= VERTEX_FOLD * angles {
                folded_vertices.push(VertexId::new(
                    u32::try_from(v).expect("fewer than 2^32 vertices"),
                ));
            } else {
                vertex_normals[v] = sum / norm;
            }
        }
        if !folded_edges.is_empty() || !folded_vertices.is_empty() {
            return Err(GeomError::FoldedSurface {
                edges: folded_edges,
                vertices: folded_vertices,
            });
        }
        Ok(TriMesh {
            vertices,
            triangles,
            face_normals,
            edge_normals,
            neighbours,
            vertex_normals,
            vertex_on_boundary,
            boundary_edges,
            sharp_edges,
            bbox_diagonal: (hi - lo).norm(),
        })
    }

    /// The vertices in mm, in [`VertexId`] order.
    pub fn vertices(&self) -> &[Vec3] {
        &self.vertices
    }

    /// The triangles (v0, v1, v2), in [`TriId`] order.
    pub fn triangles(&self) -> &[[VertexId; 3]] {
        &self.triangles
    }

    /// The unit normal of triangle `t` by the right-hand rule:
    /// (v1 − v0) × (v2 − v0), normalised.
    ///
    /// # Panics
    ///
    /// When `t` is not a triangle of this mesh.
    pub fn face_normal(&self, t: TriId) -> Vec3 {
        self.face_normals[t.index()]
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
        match feature {
            Feature::Face => self.face_normals[t.index()],
            Feature::Edge(k) => self.edge_normals[t.index()][usize::from(k)],
            Feature::Vertex(k) => {
                self.vertex_normals[self.triangles[t.index()][usize::from(k)].index()]
            }
        }
    }

    /// Whether a feature of triangle `t` lies on the open boundary: a boundary edge (an edge
    /// of one triangle only) or a vertex on one. False for [`Feature::Face`]. Contact treats
    /// a closest point on the boundary as no contact (explicit.md, "Contact in M1").
    ///
    /// # Panics
    ///
    /// As [`feature_normal`](Self::feature_normal).
    pub fn on_boundary(&self, t: TriId, feature: Feature) -> bool {
        match feature {
            Feature::Face => false,
            Feature::Edge(k) => self.neighbours[t.index()][usize::from(k)].is_none(),
            Feature::Vertex(k) => {
                self.vertex_on_boundary[self.triangles[t.index()][usize::from(k)].index()]
            }
        }
    }

    /// The number of boundary edges: edges of one triangle only.
    pub fn boundary_edges(&self) -> usize {
        self.boundary_edges
    }

    /// The number of interior edges whose two face normals are more than 120° apart (their
    /// dot product is below −0.5): knife edges, where the contact search radius can miss a
    /// node (explicit.md, "Contact in M1").
    pub fn sharp_edges(&self) -> usize {
        self.sharp_edges
    }

    /// L of geometry.md: the diagonal of the bounding box of the vertices that the triangles
    /// use.
    pub fn bbox_diagonal(&self) -> f64 {
        self.bbox_diagonal
    }

    /// The mesh seen from its other side (the project's flip of a tool, geometry.md,
    /// "Normals"): every triangle (v0, v1, v2) becomes (v0, v2, v1), and every face, edge and
    /// vertex normal is negated. The vertices and the vertex and triangle IDs stay the same.
    /// So edge 0 of a flipped triangle lies along the original's edge 2, edge 1 along edge 1
    /// and edge 2 along edge 0; its vertex 1 is the original's vertex 2, and its vertex 2 the
    /// original's vertex 1. Flipping twice gives back the original mesh exactly.
    pub fn flipped(&self) -> TriMesh {
        let negated = |normals: &[Vec3]| normals.iter().map(|n| -n).collect::<Vec<_>>();
        TriMesh {
            vertices: self.vertices.clone(),
            triangles: self.triangles.iter().map(|&[a, b, c]| [a, c, b]).collect(),
            face_normals: negated(&self.face_normals),
            // Edge 0 of the flipped triangle lies along edge 2, edge 2 along edge 0.
            edge_normals: self
                .edge_normals
                .iter()
                .map(|&[e0, e1, e2]| [-e2, -e1, -e0])
                .collect(),
            neighbours: self
                .neighbours
                .iter()
                .map(|&[n0, n1, n2]| [n2, n1, n0])
                .collect(),
            vertex_normals: negated(&self.vertex_normals),
            vertex_on_boundary: self.vertex_on_boundary.clone(),
            boundary_edges: self.boundary_edges,
            sharp_edges: self.sharp_edges,
            bbox_diagonal: self.bbox_diagonal,
        }
    }
}

/// An interior edge folds when |n1 + n2| is at most this (geometry.md, "Normals").
const EDGE_FOLD: f64 = 2e-6;

/// A vertex folds when |Σ θi ni| is at most this times Σ θi.
const VERTEX_FOLD: f64 = 1e-6;

/// Whether all three components are zero: a cross product without a direction.
fn is_zero(v: &Vec3) -> bool {
    v.x == 0.0 && v.y == 0.0 && v.z == 0.0
}
