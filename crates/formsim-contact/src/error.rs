//! The errors of `formsim-contact`.

use formsim_core::id::{NodeId, ToolId};

/// A failure of the contact pass ([`contact_pass`](crate::contact_pass)). Each message names
/// the cause and the fix. The pass names the node; the time loop adds the step when it reports
/// the error (explicit.md, "Contact in M1").
///
/// Not `#[non_exhaustive]` (the owner's decision of 2026-12-23): the facade's match over the
/// variants stays exhaustive, so a new variant cannot reach a user without a message ID
/// (FS-111).
#[derive(Clone, Copy, Debug, PartialEq, thiserror::Error)]
pub enum ContactError {
    /// A node's mid-surface has passed through a tool surface: (x − p)·n < 0 within the query
    /// radius t0, at a feature that is not on the surface's open boundary (explicit.md,
    /// "Contact in M1", step 3). Penalty contact cannot push the node back.
    ///
    /// The fixes the message names, likeliest first: two tools that come closer to each
    /// other than the blank's thickness squeeze the blank through one of them. Otherwise the
    /// contact pressure has overcome the penalty, which gives way by about
    /// 10 p Δt²/(ρ t0) under a pressure p, whatever the tool's speed; smaller elements give a
    /// smaller time step, and so stiffer contact. Tool normals that point away from the blank
    /// are found at t = 0, by [`initial_penetrations`](crate::initial_penetrations).
    #[error(
        "node {} has passed through the surface of tool {}: its distance from the surface \
         along the surface's normal is {distance:e} mm, and penalty contact cannot push it \
         back; check that no two tools come closer to each other than the blank's thickness, \
         also at the ends of their strokes, and if none does, make the blank's elements \
         smaller, which makes the contact stiffer",
        .node.0,
        .tool.0
    )]
    Crossing {
        /// The node.
        node: NodeId,
        /// The first tool, in tool order, that the node has crossed.
        tool: ToolId,
        /// (x − p)·n in mm, below 0: x is the node in the tool's frame, p its closest point
        /// on the tool, and n the normal of p's feature.
        distance: f64,
    },

    /// A coordinate of a node's position is NaN or infinite: the simulation has diverged. The
    /// hierarchy's query would find no contact for such a node, without a signal (FS-107's
    /// review), so the pass reports it.
    #[error(
        "node {} has a position that is not a finite number: the simulation has diverged; \
         lower the time-step factor, and report it as a bug in FormSim if the model is valid",
        .node.0
    )]
    NotFinite {
        /// The node.
        node: NodeId,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crossing_names_the_node_the_tool_and_the_distance() {
        let error = ContactError::Crossing {
            node: NodeId::new(17),
            tool: ToolId::new(1),
            distance: -0.25,
        };
        assert_eq!(
            error.to_string(),
            "node 17 has passed through the surface of tool 1: its distance from the surface \
             along the surface's normal is -2.5e-1 mm, and penalty contact cannot push it \
             back; check that no two tools come closer to each other than the blank's \
             thickness, also at the ends of their strokes, and if none does, make the blank's \
             elements smaller, which makes the contact stiffer"
        );
    }

    #[test]
    fn not_finite_names_the_node_and_the_fix() {
        let error = ContactError::NotFinite {
            node: NodeId::new(4),
        };
        assert_eq!(
            error.to_string(),
            "node 4 has a position that is not a finite number: the simulation has diverged; \
             lower the time-step factor, and report it as a bug in FormSim if the model is valid"
        );
    }
}
