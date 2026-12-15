//! The bounding-volume hierarchy over a mesh's triangles and its closest-point query
//! (geometry.md, "Bounding-volume hierarchy").

use formsim_core::math::Vec3;

use crate::{ClosestPoint, TriId, TriMesh};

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
///
/// The private fields are the scaffold's suggestion; the implementer may change them.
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
        let _ = mesh;
        todo!("FS-107: the hierarchy of a mesh")
    }

    /// The nodes in depth-first pre-order; the root is node 0.
    pub fn nodes(&self) -> &[BvhNode] {
        todo!("FS-107: the nodes")
    }

    /// The triangles in the order that the leaves refer to ([`BvhNodeKind::Leaf`]); each
    /// triangle appears once.
    pub fn triangle_order(&self) -> &[TriId] {
        todo!("FS-107: the triangle order")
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
        let _ = mesh;
        todo!("FS-107: the closest point to {x:?} within {radius}")
    }
}
