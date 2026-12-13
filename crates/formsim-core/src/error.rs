//! The errors of `formsim-core`.

/// An error of `formsim-core`. Each message names the cause and the fix.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum CoreError {
    /// An index does not fit in a u32 ID; `kind` names the ID type.
    #[error(
        "index {index} does not fit in a {kind}, whose largest index is 4294967295 (u32::MAX); \
         split the model or report a bug if it is not that large"
    )]
    IdOverflow {
        /// The ID type, for example `"NodeId"`.
        kind: &'static str,
        /// The index that does not fit.
        index: usize,
    },

    /// Slot `slot` names node `node`, but the adjacency has `n_nodes` nodes.
    #[error(
        "slot {slot} names node {node}, but the adjacency has {n_nodes} nodes; every slot must \
         name a node below the node count"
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
