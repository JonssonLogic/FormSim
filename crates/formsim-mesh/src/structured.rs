//! Structured all-quad meshes of a rectangle and a circle (mesh.md, "Rectangle" and
//! "Circle").

use std::f64::consts::PI;

use formsim_core::id::NodeId;
use formsim_core::math::{Vec2, Vec3};

use crate::{MeshError, Size};

/// The most nodes a mesh may have: the 2³² values of a u32 ID.
const MAX_NODES: f64 = 4_294_967_296.0;

/// A size must be finite and greater than zero; the error names it.
fn check_size(value: f64, size: Size) -> Result<(), MeshError> {
    if value.is_finite() && value > 0.0 {
        Ok(())
    } else {
        Err(MeshError::InvalidSize { size, value })
    }
}

/// Refuses a node count above 2³², which the u32 IDs cannot number. `nodes` is computed in f64
/// before anything is allocated. The count goes into `TooManyNodes` with `as u64`, which
/// saturates: exact below 2⁵³, and u64::MAX for a count that is infinite or 2⁶⁴ or more.
fn check_node_count(nodes: f64) -> Result<(), MeshError> {
    if nodes > MAX_NODES {
        Err(MeshError::TooManyNodes {
            nodes: nodes as u64,
        })
    } else {
        Ok(())
    }
}

/// The ID of the node at `index`. Only called for meshes that [`check_node_count`] has
/// accepted, so every index is below 2³².
fn node_id(index: usize) -> NodeId {
    NodeId::try_from_index(index).expect("check_node_count keeps every node index below 2^32")
}

/// The tensor-product grid of the nodes at the coordinates `xs` × `ys`, in the plane z = z0,
/// with the elements and numbering of mesh.md, "Rectangle". `xs` and `ys` have nx + 1 and
/// ny + 1 entries, nx, ny >= 1.
fn grid(xs: &[f64], ys: &[f64], z0: f64) -> QuadMesh {
    let (nx, ny) = (xs.len() - 1, ys.len() - 1);
    let mut nodes = Vec::with_capacity(xs.len() * ys.len());
    for &y in ys {
        for &x in xs {
            nodes.push(Vec3::new(x, y, z0));
        }
    }
    let mut elements = Vec::with_capacity(nx * ny);
    for j in 0..ny {
        for i in 0..nx {
            let id = |i: usize, j: usize| node_id(j * (nx + 1) + i);
            elements.push([id(i, j), id(i + 1, j), id(i + 1, j + 1), id(i, j + 1)]);
        }
    }
    QuadMesh { nodes, elements }
}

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
        let mut edges: Vec<(u32, u32)> = self
            .elements
            .iter()
            .flat_map(|element| {
                (0..4).map(move |k| {
                    let (a, b) = (element[k].0, element[(k + 1) % 4].0);
                    (a.min(b), a.max(b))
                })
            })
            .collect();
        edges.sort_unstable();
        let mut nodes: Vec<u32> = edges
            .chunk_by(|a, b| a == b)
            .filter(|run| run.len() == 1)
            .flat_map(|run| [run[0].0, run[0].1])
            .collect();
        nodes.sort_unstable();
        nodes.dedup();
        nodes.into_iter().map(NodeId::new).collect()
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
        check_size(self.width, Size::Width)?;
        check_size(self.height, Size::Height)?;
        check_size(h, Size::ElementSize)?;
        let nx = (self.width / h).round().max(1.0);
        let ny = (self.height / h).round().max(1.0);
        check_node_count((nx + 1.0) * (ny + 1.0))?;
        Ok((nx as usize, ny as usize))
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
        let (nx, ny) = self.divisions(h)?;
        let xs: Vec<f64> = (0..=nx)
            .map(|i| self.corner.x + self.width * (i as f64 / nx as f64))
            .collect();
        let ys: Vec<f64> = (0..=ny)
            .map(|j| self.corner.y + self.height * (j as f64 / ny as f64))
            .collect();
        Ok(grid(&xs, &ys, z0))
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
        check_size(self.radius, Size::Radius)?;
        check_size(h, Size::ElementSize)?;
        let r = self.radius;
        let s = r / 2.0;
        let n = ((2.0 * s + PI * r / 2.0) / (2.0 * h)).round().max(2.0);
        let m = ((r - s) / h).round().max(1.0);
        check_node_count((n + 1.0) * (n + 1.0) + 4.0 * n * m)?;
        Ok((n as usize, m as usize))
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
        let (n, big_m) = self.divisions(h)?;
        let (r, centre) = (self.radius, self.centre);
        let s = r / 2.0;
        let nf = n as f64;
        let four_n = 4 * n;
        // The square's grid lines: c + (−s + 2s·(k/N)) along each axis, the quotient first.
        let offset = |k: usize| -s + 2.0 * s * (k as f64 / nf);
        let xs: Vec<f64> = (0..=n).map(|i| centre.x + offset(i)).collect();
        let ys: Vec<f64> = (0..=n).map(|j| centre.y + offset(j)).collect();
        // The inner square, with the IDs of the rectangle's numbering.
        let mut mesh = grid(&xs, &ys, z0);
        // The rings add 4NM nodes and 4NM elements: reserve them now, so that the mesh is
        // allocated once.
        mesh.nodes.reserve_exact(four_n * big_m);
        mesh.elements.reserve_exact(four_n * big_m);

        // Ring position p = bN + k: its square point (i, j), counterclockwise from the corner
        // at −45°, the k-th node along side b (mesh.md, "Circle").
        let square_point = |p: usize| -> (usize, usize) {
            let (b, k) = (p / n, p % n);
            match b {
                0 => (n, k),
                1 => (n - k, n),
                2 => (0, n - k),
                _ => (k, 0),
            }
        };
        // The ID of ring node (ring, p), where ring 0 is the square's boundary.
        let ring_id = |ring: usize, p: usize| -> usize {
            if ring == 0 {
                let (i, j) = square_point(p);
                j * (n + 1) + i
            } else {
                (n + 1) * (n + 1) + (ring - 1) * four_n + p
            }
        };

        for ring in 1..=big_m {
            let t = ring as f64 / big_m as f64;
            for p in 0..four_n {
                let (i, j) = square_point(p);
                let sp = Vec2::new(xs[i], ys[j]);
                let phi = -PI / 4.0 + p as f64 * PI / (2.0 * nf);
                let cp = centre + r * Vec2::new(phi.cos(), phi.sin());
                let x = (1.0 - t) * sp + t * cp;
                mesh.nodes.push(Vec3::new(x.x, x.y, z0));
            }
        }
        for ring in 0..big_m {
            for p in 0..four_n {
                let q = (p + 1) % four_n;
                mesh.elements.push([
                    node_id(ring_id(ring, p)),
                    node_id(ring_id(ring + 1, p)),
                    node_id(ring_id(ring + 1, q)),
                    node_id(ring_id(ring, q)),
                ]);
            }
        }
        Ok(mesh)
    }
}
