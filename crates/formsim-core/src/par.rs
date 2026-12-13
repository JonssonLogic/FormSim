//! Deterministic parallel helpers: gather and ordered reductions (ADR-0005, "Determinism").
//!
//! Floating-point addition is not associative, so a parallel sum whose order depends on the
//! scheduling changes its result with the number of threads (Higham 1993). The helpers here
//! fix the order of every addition and run in parallel only over independent parts, so their
//! results are bit-identical for any number of threads:
//!
//! - [`gather`] sums per-slot contributions to nodes, the second pass of "compute, then
//!   gather": elements write their contributions to their own slots, then each node sums its
//!   slots in ascending order. No atomics and no graph colouring.
//! - [`ordered_sum`] and [`ordered_sum_n`] sum fixed chunks of [`REDUCTION_CHUNK`] indices in
//!   order, the chunks in parallel, then the chunk sums in order. Use them instead of rayon's
//!   `sum` or `reduce`, whose combining tree depends on work stealing.
//!
//! Every sum starts from +0.0 and is folded explicitly: `Iterator::sum` for f64 starts from
//! −0.0 in recent Rust, which is not part of this contract.

use rayon::prelude::*;

use crate::error::CoreError;
use crate::id::NodeId;

/// Items per chunk in ordered reductions. Fixed, so results do not depend on threads.
pub const REDUCTION_CHUNK: usize = 1024;

/// Node-to-slot adjacency (compressed rows). A slot is one (element, local node) pair:
/// the position of one contribution in the per-slot buffer that `gather` reads.
#[derive(Clone, Debug)]
pub struct Adjacency {
    /// Node n's slots are `slots[offsets[n]..offsets[n + 1]]`; n_nodes + 1 entries.
    offsets: Vec<usize>,
    /// The slots of every node, node after node, each node's in ascending order.
    slots: Vec<u32>,
}

impl Adjacency {
    /// `slot_nodes[s]` is the node that slot `s` contributes to.
    ///
    /// A node that no slot names has no slots; [`gather`] gives it +0.0.
    ///
    /// # Errors
    ///
    /// - [`CoreError::NodeOutOfRange`] for the first slot whose node is not below `n_nodes`.
    /// - [`CoreError::IdOverflow`] with `kind` `"slot"` when there are more than 2³² slots,
    ///   since slots are stored as u32.
    pub fn from_slot_nodes(n_nodes: usize, slot_nodes: &[NodeId]) -> Result<Self, CoreError> {
        // Each node's slot count, checking the nodes on the way.
        let mut counts = vec![0_usize; n_nodes];
        for (slot, node) in slot_nodes.iter().enumerate() {
            match counts.get_mut(node.index()) {
                Some(count) => *count += 1,
                None => {
                    return Err(CoreError::NodeOutOfRange {
                        slot,
                        node: node.0,
                        n_nodes,
                    });
                }
            }
        }
        if let Some(last) = slot_nodes.len().checked_sub(1)
            && u32::try_from(last).is_err()
        {
            return Err(CoreError::IdOverflow {
                kind: "slot",
                index: last,
            });
        }

        let mut offsets = Vec::with_capacity(n_nodes + 1);
        offsets.push(0);
        let mut end = 0;
        for count in counts {
            end += count;
            offsets.push(end);
        }

        // A counting sort by node. It visits the slots in ascending order, so each node's
        // slots ascend.
        let mut next = offsets[..n_nodes].to_vec();
        let mut slots = vec![0_u32; slot_nodes.len()];
        for (slot, node) in slot_nodes.iter().enumerate() {
            let position = &mut next[node.index()];
            // The check above guarantees that every slot fits in a u32.
            slots[*position] = slot as u32;
            *position += 1;
        }
        Ok(Self { offsets, slots })
    }

    /// The number of nodes.
    pub fn n_nodes(&self) -> usize {
        self.offsets.len() - 1
    }

    /// The number of slots.
    pub fn n_slots(&self) -> usize {
        self.slots.len()
    }

    /// The slots of `node`, in ascending order.
    ///
    /// # Panics
    ///
    /// If `node` is not below [`n_nodes`](Self::n_nodes).
    pub fn slots_of(&self, node: NodeId) -> &[u32] {
        let n = node.index();
        assert!(
            n < self.n_nodes(),
            "slots_of: node {n} is out of range for {} nodes",
            self.n_nodes()
        );
        &self.slots[self.offsets[n]..self.offsets[n + 1]]
    }
}

/// Overwrites `out[n]` with the sum of `contributions[s]` over the slots s of node n,
/// added in ascending slot order starting from +0.0, in parallel over nodes.
/// Panics before the loop if contributions.len() != n_slots or out.len() != n_nodes.
///
/// Each node's sum depends only on its own slots, in a fixed order, so the result is
/// bit-identical for any number of threads. A node without slots gets +0.0, whatever `out`
/// held.
pub fn gather<const D: usize>(
    adjacency: &Adjacency,
    contributions: &[[f64; D]],
    out: &mut [[f64; D]],
) {
    assert_eq!(
        contributions.len(),
        adjacency.n_slots(),
        "gather: {} contributions for {} slots",
        contributions.len(),
        adjacency.n_slots()
    );
    assert_eq!(
        out.len(),
        adjacency.n_nodes(),
        "gather: an output of {} nodes for {} nodes",
        out.len(),
        adjacency.n_nodes()
    );
    out.par_iter_mut()
        .zip(adjacency.offsets.par_windows(2))
        .for_each(|(node_sum, range)| {
            *node_sum = sum_in_order(
                adjacency.slots[range[0]..range[1]]
                    .iter()
                    .map(|&slot| contributions[slot as usize]),
            );
        });
}

/// Σ f(i) for i in 0..len: each chunk of REDUCTION_CHUNK consecutive indices is summed
/// in order from +0.0 (chunks in parallel), then the chunk sums in order from +0.0.
///
/// Bit-identical for any number of threads. For len 0 the result is +0.0.
pub fn ordered_sum(len: usize, f: impl Fn(usize) -> f64 + Sync) -> f64 {
    let [sum] = ordered_sum_n(len, |i| [f(i)]);
    sum
}

/// The same, for D components at once (for example a total force).
///
/// Each component is summed exactly as [`ordered_sum`] sums it.
pub fn ordered_sum_n<const D: usize>(len: usize, f: impl Fn(usize) -> [f64; D] + Sync) -> [f64; D] {
    let chunk_sums: Vec<[f64; D]> = (0..len.div_ceil(REDUCTION_CHUNK))
        .into_par_iter()
        .map(|chunk| {
            let start = chunk * REDUCTION_CHUNK;
            let end = start + (len - start).min(REDUCTION_CHUNK);
            sum_in_order((start..end).map(&f))
        })
        .collect();
    sum_in_order(chunk_sums.into_iter())
}

/// The sum of `values` in their order, from +0.0, component by component.
fn sum_in_order<const D: usize>(values: impl Iterator<Item = [f64; D]>) -> [f64; D] {
    values.fold([0.0; D], |mut sum, value| {
        for (s, v) in sum.iter_mut().zip(value) {
            *s += v;
        }
        sum
    })
}
