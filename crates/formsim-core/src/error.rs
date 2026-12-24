//! The errors of `formsim-core`.

/// An error of `formsim-core`. Each message names the cause and the fix.
///
/// Not `#[non_exhaustive]` (the owner's decision of 2026-12-23): the facade's match over the
/// variants stays exhaustive, so a new variant cannot reach a user without a message ID
/// (FS-111).
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum CoreError {
    /// An index does not fit in a u32 ID; `kind` names the ID type, or is `"slot"` for a slot
    /// of an [`Adjacency`](crate::par::Adjacency).
    #[error(
        "{kind} index {index} does not fit in 32 bits (the largest is 4294967295): use a \
         coarser mesh; if the model is not that large, report this as a bug in FormSim"
    )]
    IdOverflow {
        /// The ID type, for example `"NodeId"`, or `"slot"` for a slot of an adjacency.
        kind: &'static str,
        /// The index that does not fit.
        index: usize,
    },

    /// Slot `slot` names node `node`, but the adjacency has `n_nodes` nodes.
    #[error(
        "slot {slot} names node {node}, but the adjacency has {n_nodes} nodes: re-mesh the \
         blank; if FormSim made the mesh, report this as a bug in FormSim"
    )]
    NodeOutOfRange {
        /// The slot that names the node.
        slot: usize,
        /// The node it names.
        node: u32,
        /// The number of nodes of the adjacency.
        n_nodes: usize,
    },
}
