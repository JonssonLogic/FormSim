//! A results state as the renderer's meshes (FS-109 takes plain arrays, not results files), and
//! what the viewer needs to know of a state before it shows it.

use formsim_api::{StateView, nodal_thinning_percent};
use formsim_render::{ShellMesh, ToolMesh, Values};

/// What the renderer draws of a state: the blank and the tools.
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    /// The blank, with its thinning in % at each node ([`shell_mesh`]).
    pub shell: ShellMesh,
    /// The tools at the state's positions ([`tool_meshes`]).
    pub tools: Vec<ToolMesh>,
}

/// What the viewer needs to know of a state before it shows it: computed for every state when
/// a file opens, on the loader's thread.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StateSummary {
    /// The state's time, in s, as the file gives it.
    pub time: f64,
    /// The range (min, max) of the state's thinning in % over its nodes, if the state can be
    /// drawn; `None` if it cannot. A state cannot be drawn if it has no nodes, or if a value
    /// of it, or one that the viewer computes from it, is not finite (NaN or infinite; FS-113,
    /// criterion 7):
    ///
    /// - its time;
    /// - a coordinate of a node;
    /// - a value of its thickness, stress, plastic strain or transverse shear: version 0 shows
    ///   only the thinning, but a value that is not finite means a bug or a damaged file
    ///   wherever it is;
    /// - a coordinate of a tool's position;
    /// - the thinning at a node ([`nodal_thinning_percent`]), even when every value of the
    ///   file is finite: NaN at a node whose elements have no area, and ±∞ where the thinning
    ///   in % is beyond f32 (a finite thickness of 1e37 mm with t0 = 1 mm is −1e39 %);
    /// - a coordinate of a tool's vertex moved by the tool's position, as the scene holds it
    ///   ([`tool_meshes`]): `vertex + position` in f32 is infinite when the sum of two finite
    ///   values overflows, and NaN or infinite when the vertex is.
    pub range: Option<(f32, f32)>,
    /// The box (min, max) around the state's [`scene`], in mm ([`bounds`]), if the state can
    /// be drawn; `None` if it cannot, as for `range`.
    pub bounds: Option<([f32; 3], [f32; 3])>,
}

/// The summary of `state`, as [`StateSummary`] defines it: its range and its box come from the
/// state's [`scene`], so that they are the values that the renderer draws.
pub fn summarise(state: &StateView<'_>) -> StateSummary {
    todo!("FS-113: the summary of the state at {} s", state.time)
}

/// The scene of `state`: [`shell_mesh`] and [`tool_meshes`].
pub fn scene(state: &StateView<'_>) -> Scene {
    todo!("FS-113: the scene of the state at {} s", state.time)
}

/// The blank of `state` for the renderer: the state's node positions, its mesh's elements as
/// the quads, and the state's thinning in % at each node ([`nodal_thinning_percent`]) as
/// [`Values::PerNode`].
pub fn shell_mesh(state: &StateView<'_>) -> ShellMesh {
    let _ = (nodal_thinning_percent, Values::PerNode);
    todo!("FS-113: the shell of the state at {} s", state.time)
}

/// The tools of `state` for the renderer, in the order of its operation's tools: each tool's
/// vertices, which are in the tool's own frame, moved into the global frame by the state's
/// position of that tool (`vertex + position`, in f32), and its triangles.
pub fn tool_meshes(state: &StateView<'_>) -> Vec<ToolMesh> {
    todo!("FS-113: the tools of the state at {} s", state.time)
}

/// The box (min, max) around every position of `shell` and of `tools`, component by
/// component; `None` if there are no positions.
pub fn bounds(shell: &ShellMesh, tools: &[ToolMesh]) -> Option<([f32; 3], [f32; 3])> {
    todo!(
        "FS-113: the box of {} nodes and {} tools",
        shell.positions.len(),
        tools.len()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "FS-113"]
    fn the_box_spans_the_blank_and_the_tools() {
        assert_eq!(bounds(&ShellMesh::default(), &[]), None);
        let shell = ShellMesh {
            positions: vec![[0.0, 0.0, 0.0], [2.0, 1.0, -0.5]],
            quads: Vec::new(),
            values: None,
        };
        assert_eq!(
            bounds(&shell, &[]),
            Some(([0.0, 0.0, -0.5], [2.0, 1.0, 0.0]))
        );
        let tool = ToolMesh {
            positions: vec![[-1.0, 0.5, 3.0]],
            triangles: Vec::new(),
        };
        assert_eq!(
            bounds(&shell, std::slice::from_ref(&tool)),
            Some(([-1.0, 0.0, -0.5], [2.0, 1.0, 3.0]))
        );
        assert_eq!(
            bounds(&ShellMesh::default(), &[ToolMesh::default(), tool]),
            Some(([-1.0, 0.5, 3.0], [-1.0, 0.5, 3.0]))
        );
    }
}
