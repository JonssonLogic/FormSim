//! The bounding-volume hierarchy over a mesh's triangles and its closest-point query
//! (geometry.md, "Bounding-volume hierarchy").

use formsim_core::math::Vec3;

use crate::{ClosestPoint, TriId, TriMesh, closest_on_triangle};

/// A node of a [`Bvh`]: its axis-aligned box and what it holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhNode {
    /// The box's lower corner: the smallest vertex coordinates of the node's triangles, minus
    /// η on every axis.
    pub lo: Vec3,
    /// The box's upper corner: the largest vertex coordinates, plus η.
    pub hi: Vec3,
    /// An inner node or a leaf.
    pub kind: BvhNodeKind,
}

/// What a [`BvhNode`] holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BvhNodeKind {
    /// Two children, as indices into [`Bvh::nodes`].
    Inner {
        /// The child with the first ⌊n/2⌋ triangles of the sorted node.
        left: u32,
        /// The child with the rest.
        right: u32,
    },
    /// One to four triangles: `triangle_order()[first..first + count]`.
    Leaf {
        /// The first of the leaf's entries in [`Bvh::triangle_order`].
        first: u32,
        /// The number of triangles, 1 to 4.
        count: u32,
    },
}

/// The bounding-volume hierarchy of one mesh: a binary tree of axis-aligned boxes over its
/// triangles (geometry.md, "Bounding-volume hierarchy"). It is built once per tool, in the
/// tool's own frame; a query moves the point, not the tree.
#[derive(Clone, Debug, PartialEq)]
pub struct Bvh {
    /// The nodes, depth first; the root is node 0.
    nodes: Vec<BvhNode>,
    /// The triangles, in the order that the leaves refer to.
    order: Vec<TriId>,
}

impl Bvh {
    /// Builds the hierarchy of `mesh` top down and deterministically (geometry.md, "Build"):
    ///
    /// - η = 1e-9 L, with L = [`TriMesh::bbox_diagonal`].
    /// - A node's box is the bounding box of its triangles' vertices, enlarged by η on every
    ///   side.
    /// - A node of at most 4 triangles is a leaf. A larger node of n triangles is split: take
    ///   each triangle's centroid c = ((v0 + v1) + v2) / 3, computed in that order; the split
    ///   axis is the longest side of the centroids' bounding box, and on a tie the lower axis
    ///   (x before y before z); sort the node's triangles by c on that axis, compared with
    ///   `f64::total_cmp` (so −0.0 comes before +0.0), then by triangle index, and give the
    ///   first ⌊n/2⌋ to the left child and the rest to the right.
    /// - The nodes are stored in a flat array in depth-first pre-order: a node, then its left
    ///   subtree, then its right subtree. The root is node 0.
    ///
    /// Building the same mesh twice gives identical hierarchies.
    pub fn build(mesh: &TriMesh) -> Bvh {
        let triangle_count =
            u32::try_from(mesh.triangles().len()).expect("fewer than 2^32 triangles");
        let corners: Vec<[Vec3; 3]> = mesh
            .triangles()
            .iter()
            .map(|t| t.map(|v| mesh.vertices()[v.index()]))
            .collect();
        let centroids: Vec<Vec3> = corners
            .iter()
            .map(|&[a, b, c]| ((a + b) + c) / 3.0)
            .collect();
        let builder = Builder {
            corners: &corners,
            centroids: &centroids,
            eta: ETA_FRACTION * mesh.bbox_diagonal(),
        };
        let mut order: Vec<TriId> = (0..triangle_count).map(TriId::new).collect();
        let mut nodes = Vec::new();
        builder.node(&mut order, 0, &mut nodes);
        Bvh { nodes, order }
    }

    /// The nodes in depth-first pre-order; the root is node 0.
    pub fn nodes(&self) -> &[BvhNode] {
        &self.nodes
    }

    /// The triangles in the order that the leaves refer to ([`BvhNodeKind::Leaf`]); each
    /// triangle appears once.
    pub fn triangle_order(&self) -> &[TriId] {
        &self.order
    }

    /// The closest point of `mesh` to `x` within `radius`: the same result as
    /// [`closest_brute_force`](crate::closest_brute_force), bit for bit (triangle, point,
    /// squared distance and feature). `radius` is zero or positive, and may be infinite.
    /// `mesh` must be the mesh the hierarchy was built from: with another mesh the result
    /// means nothing, and a triangle index outside that mesh panics.
    ///
    /// The query (geometry.md, "Closest-point query"):
    ///
    /// - visits the nodes depth first, the nearer child first by the squared distance from `x`
    ///   to the child's box, Σ over the axes of max(lo − x, 0, x − hi)², and the left child
    ///   first on a tie;
    /// - skips a box whose squared distance is greater than the best squared distance so far,
    ///   or than `radius * radius` before the first candidate; a box at exactly that distance
    ///   is still visited, so that the tie rule sees every candidate;
    /// - in a leaf, applies [`closest_on_triangle`](crate::closest_on_triangle) to each
    ///   triangle with its corners in order (v0, v1, v2), and keeps the result by the rules of
    ///   [`closest_brute_force`](crate::closest_brute_force): a candidate is within
    ///   `radius * radius`; the smallest squared distance wins, and on an exact tie the lowest
    ///   triangle index.
    ///
    /// Hot code: contact calls it for every blank node and tool in every time step. It
    /// allocates nothing and, with the mesh it was built from, never panics. Each split
    /// halves a node, so a tree over at most 2³² triangles ([`TriId`] is a u32) is less
    /// than 32 levels deep, and a fixed stack of 64 entries, instead of a `Vec`, always
    /// suffices.
    pub fn closest(&self, mesh: &TriMesh, x: Vec3, radius: f64) -> Option<ClosestPoint> {
        // The squared distance that a triangle must not exceed: r² until the first
        // candidate, then the best so far.
        let mut bound = radius * radius;
        let mut best: Option<ClosestPoint> = None;
        // Each entry: a node and its box's squared distance when it was pushed. A node
        // pushed while its parent is visited leaves at most one sibling per level on the
        // stack, so the depth of the tree plus one entries suffice.
        let mut stack = [(0_u32, 0.0_f64); STACK_SIZE];
        let mut top = 1;
        stack[0] = (0, box_distance_squared(&self.nodes[0], x));
        while top > 0 {
            top -= 1;
            let (index, distance) = stack[top];
            if distance > bound {
                continue;
            }
            let node = &self.nodes[index as usize];
            match node.kind {
                BvhNodeKind::Inner { left, right } => {
                    let dl = box_distance_squared(&self.nodes[left as usize], x);
                    let dr = box_distance_squared(&self.nodes[right as usize], x);
                    // Pushed last, visited first: the nearer child, the left on a tie.
                    let (far, near) = if dr < dl {
                        ((left, dl), (right, dr))
                    } else {
                        ((right, dr), (left, dl))
                    };
                    stack[top] = far;
                    stack[top + 1] = near;
                    top += 2;
                }
                BvhNodeKind::Leaf { first, count } => {
                    let first = first as usize;
                    for &t in &self.order[first..first + count as usize] {
                        let [a, b, c] =
                            mesh.triangles()[t.index()].map(|v| mesh.vertices()[v.index()]);
                        let (point, distance_squared, feature) = closest_on_triangle(x, a, b, c);
                        let wins = distance_squared < bound
                            || (distance_squared == bound
                                && best.is_none_or(|b| t.0 < b.triangle.0));
                        if wins {
                            bound = distance_squared;
                            best = Some(ClosestPoint {
                                triangle: t,
                                point,
                                distance_squared,
                                feature,
                            });
                        }
                    }
                }
            }
        }
        best
    }
}

/// η = ETA_FRACTION · L, the margin of every box (geometry.md, "Bounding-volume hierarchy").
const ETA_FRACTION: f64 = 1e-9;

/// The most triangles in a leaf.
const LEAF_SIZE: usize = 4;

/// The size of the query's stack. Each split halves a node, so a tree over at most 2³²
/// triangles is at most 30 levels deep below the root, and the stack holds at most 31 entries.
const STACK_SIZE: usize = 64;

/// The squared distance from `x` to a node's box: Σ over the axes of max(lo − x, 0, x − hi)².
fn box_distance_squared(node: &BvhNode, x: Vec3) -> f64 {
    let mut sum = 0.0;
    for i in 0..3 {
        let d = (node.lo[i] - x[i]).max(0.0).max(x[i] - node.hi[i]);
        sum += d * d;
    }
    sum
}

/// What the top-down build reads: each triangle's corners and centroid, and η.
struct Builder<'a> {
    corners: &'a [[Vec3; 3]],
    centroids: &'a [Vec3],
    eta: f64,
}

impl Builder<'_> {
    /// Adds the node over `triangles` (the entries `offset..` of the order) and its subtree to
    /// `nodes` in pre-order, and returns the node's index. Sorts `triangles` in place.
    fn node(&self, triangles: &mut [TriId], offset: usize, nodes: &mut Vec<BvhNode>) -> u32 {
        let index = u32::try_from(nodes.len()).expect("fewer than 2^32 nodes");
        let (mut lo, mut hi) = (Vec3::repeat(f64::INFINITY), Vec3::repeat(f64::NEG_INFINITY));
        for t in triangles.iter() {
            for p in &self.corners[t.index()] {
                lo = lo.inf(p);
                hi = hi.sup(p);
            }
        }
        let kind = BvhNodeKind::Leaf {
            first: u32::try_from(offset).expect("fewer than 2^32 triangles"),
            count: u32::try_from(triangles.len()).expect("fewer than 2^32 triangles"),
        };
        nodes.push(BvhNode {
            lo: lo.add_scalar(-self.eta),
            hi: hi.add_scalar(self.eta),
            kind,
        });
        if triangles.len() <= LEAF_SIZE {
            return index;
        }
        let (mut clo, mut chi) = (Vec3::repeat(f64::INFINITY), Vec3::repeat(f64::NEG_INFINITY));
        for t in triangles.iter() {
            clo = clo.inf(&self.centroids[t.index()]);
            chi = chi.sup(&self.centroids[t.index()]);
        }
        let extent = chi - clo;
        let mut axis = 0;
        for i in 1..3 {
            if extent[i] > extent[axis] {
                axis = i;
            }
        }
        triangles.sort_unstable_by(|s, t| {
            self.centroids[s.index()][axis]
                .total_cmp(&self.centroids[t.index()][axis])
                .then(s.cmp(t))
        });
        let half = triangles.len() / 2;
        let (left_half, right_half) = triangles.split_at_mut(half);
        let left = self.node(left_half, offset, nodes);
        let right = self.node(right_half, offset + half, nodes);
        nodes[index as usize].kind = BvhNodeKind::Inner { left, right };
        index
    }
}
