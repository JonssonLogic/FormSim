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
    let scene = scene(state);
    let (range, bounds) = if drawable(state, &scene) {
        (
            thinning_range(&scene.shell),
            bounds(&scene.shell, &scene.tools),
        )
    } else {
        (None, None)
    };
    StateSummary {
        time: state.time,
        range,
        bounds,
    }
}

/// The scene of `state`: [`shell_mesh`] and [`tool_meshes`].
pub fn scene(state: &StateView<'_>) -> Scene {
    Scene {
        shell: shell_mesh(state),
        tools: tool_meshes(state),
    }
}

/// The blank of `state` for the renderer: the state's node positions, its mesh's elements as
/// the quads, and the state's thinning in % at each node ([`nodal_thinning_percent`]) as
/// [`Values::PerNode`].
pub fn shell_mesh(state: &StateView<'_>) -> ShellMesh {
    ShellMesh {
        positions: state.nodes.to_vec(),
        quads: state.mesh.elements.to_vec(),
        values: Some(Values::PerNode(nodal_thinning_percent(state))),
    }
}

/// The tools of `state` for the renderer, in the order of its operation's tools: each tool's
/// vertices, which are in the tool's own frame, moved into the global frame by the state's
/// position of that tool (`vertex + position`, in f32), and its triangles.
pub fn tool_meshes(state: &StateView<'_>) -> Vec<ToolMesh> {
    state
        .mesh
        .operation
        .tools()
        .zip(state.tool_positions)
        .map(|(tool, position)| ToolMesh {
            positions: tool
                .vertices
                .iter()
                .map(|vertex| std::array::from_fn(|k| vertex[k] + position[k]))
                .collect(),
            triangles: tool.triangles.to_vec(),
        })
        .collect()
}

/// The box (min, max) around every position of `shell` and of `tools`, component by
/// component; `None` if there are no positions.
pub fn bounds(shell: &ShellMesh, tools: &[ToolMesh]) -> Option<([f32; 3], [f32; 3])> {
    let points = shell
        .positions
        .iter()
        .chain(tools.iter().flat_map(|tool| &tool.positions));
    points.fold(None, |acc, point| {
        Some(match acc {
            None => (*point, *point),
            Some((min, max)) => (
                std::array::from_fn(|k| min[k].min(point[k])),
                std::array::from_fn(|k| max[k].max(point[k])),
            ),
        })
    })
}

/// Whether every value that `state` and its `scene` hold is finite, and the blank has nodes:
/// the conditions of [`StateSummary::range`].
fn drawable(state: &StateView<'_>, scene: &Scene) -> bool {
    fn finite<const N: usize>(rows: &[[f32; N]]) -> bool {
        rows.iter().flatten().all(|value| value.is_finite())
    }
    let shell = &scene.shell;
    let values_finite = match &shell.values {
        Some(Values::PerNode(values) | Values::PerElement(values)) => {
            values.iter().all(|value| value.is_finite())
        }
        None => true,
    };
    !shell.positions.is_empty()
        && state.time.is_finite()
        && finite(&shell.positions)
        && state.thickness.iter().all(|value| value.is_finite())
        && finite(state.stress)
        && state.plastic_strain.iter().all(|value| value.is_finite())
        && finite(state.transverse_shear)
        && finite(state.tool_positions)
        && values_finite
        && scene.tools.iter().all(|tool| finite(&tool.positions))
}

/// The range (min, max) of the shell's values; `None` without values.
fn thinning_range(shell: &ShellMesh) -> Option<(f32, f32)> {
    let (Some(Values::PerNode(values)) | Some(Values::PerElement(values))) = &shell.values else {
        return None;
    };
    values.iter().fold(None, |acc, &value| {
        Some(match acc {
            None => (value, value),
            Some((min, max)) => (min.min(value), max.max(value)),
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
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
