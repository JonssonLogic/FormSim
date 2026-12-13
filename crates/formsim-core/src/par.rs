//! Deterministic parallel helpers: gather and ordered reductions.

use crate::error::CoreError;
use crate::id::NodeId;

/// Items per chunk in ordered reductions. Fixed, so results do not depend on threads.
pub const REDUCTION_CHUNK: usize = 1024;

/// Node-to-slot adjacency (compressed rows).
#[derive(Clone, Debug)]
pub struct Adjacency {
    offsets: Vec<usize>,
    slots: Vec<u32>,
}

impl Adjacency {
    /// `slot_nodes[s]` is the node that slot `s` contributes to.
    pub fn from_slot_nodes(n_nodes: usize, slot_nodes: &[NodeId]) -> Result<Self, CoreError> {
        let _ = (n_nodes, slot_nodes);
        todo!()
    }

    /// The number of nodes.
    pub fn n_nodes(&self) -> usize {
        let _ = &self.offsets;
        todo!()
    }

    /// The number of slots.
    pub fn n_slots(&self) -> usize {
        let _ = &self.slots;
        todo!()
    }

    /// The slots of `node`, in ascending order.
    pub fn slots_of(&self, node: NodeId) -> &[u32] {
        let _ = node;
        todo!()
    }
}

/// Overwrites `out[n]` with the sum of `contributions[s]` over the slots s of node n.
pub fn gather<const D: usize>(
    adjacency: &Adjacency,
    contributions: &[[f64; D]],
    out: &mut [[f64; D]],
) {
    let _ = (adjacency, contributions, out);
    todo!()
}

/// Σ f(i) for i in 0..len.
pub fn ordered_sum(len: usize, f: impl Fn(usize) -> f64 + Sync) -> f64 {
    let _ = (len, f);
    todo!()
}

/// The same, for D components at once.
pub fn ordered_sum_n<const D: usize>(len: usize, f: impl Fn(usize) -> [f64; D] + Sync) -> [f64; D] {
    let _ = (len, f);
    todo!()
}
