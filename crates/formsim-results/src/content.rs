//! The forming results of M1 (`docs/formats/results.md`, "Results content";
//! `docs/theory/explicit.md#output`): an operation with its tools, a mesh, states and
//! histories, and the checks the writer makes before it accepts them.
//!
//! Units are mm, s, N and MPa (ADR-0005); stresses are in the material frame, which in M1 is
//! the element frame. Arrays are f32, stored after the solver's f64 work; times are f64.

use std::slice;

use crate::container::{ArrayRef, encode_record, tag};
use crate::error::ResultsError;

/// What an operation does, by its code in the OPERATION record. Codes that this version does
/// not name are kept as they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OperationKind(pub u32);

impl OperationKind {
    /// Explicit forming (FS-106).
    pub const FORMING: Self = Self(1);
    /// Implicit springback (M3).
    pub const SPRINGBACK: Self = Self(2);
}

/// A rigid tool's surface: its name and its triangle mesh in the tool's own frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToolMesh {
    /// The tool's name, as the user knows it, for example `"punch"`.
    pub name: String,
    /// The vertices in the tool's own frame, in mm. A state's tool position moves them into
    /// the global frame.
    pub vertices: Vec<[f32; 3]>,
    /// The triangles, as indices into `vertices` counted from 0.
    pub triangles: Vec<[u32; 3]>,
}

/// Starts an operation: its kind and its tools, in the order in which states and histories
/// list them.
#[derive(Clone, Debug, PartialEq)]
pub struct OperationRecord {
    /// What the operation does.
    pub kind: OperationKind,
    /// The tools.
    pub tools: Vec<ToolMesh>,
}

/// Starts a mesh epoch: the blank's mesh, on which the states that follow are written.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshRecord {
    /// NIP, the number of integration points through the thickness of every element (at
    /// least 1).
    pub integration_points: u32,
    /// The nodes' reference coordinates, in mm: in M1, at t = 0.
    pub nodes: Vec<[f32; 3]>,
    /// The elements: four node indices each, counted from 0 and counterclockwise about the
    /// shell normal (ADR-0005).
    pub elements: Vec<[u32; 4]>,
    /// Each element's initial thickness t0, in mm.
    pub initial_thickness: Vec<f32>,
}

/// A state of the current mesh epoch: the blank and the tools at one time.
///
/// Integration-point arrays are element-major: point k of element e is entry e·NIP + k, and
/// the points of an element are in ascending ζ, the thickness coordinate that is −1 at the
/// bottom of the shell and +1 at its top (ADR-0005 defines bottom and top). The
/// Gauss–Legendre points of shell.md, "Through-thickness integration", lie strictly inside,
/// so the first and the last point are not on the surfaces.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StateRecord {
    /// The time, in s.
    pub time: f64,
    /// The nodes' coordinates, in mm, one per node of the mesh.
    pub nodes: Vec<[f32; 3]>,
    /// Each element's thickness t, in mm.
    pub thickness: Vec<f32>,
    /// The in-plane stress (σ11, σ22, σ12) at every integration point, in MPa.
    pub stress: Vec<[f32; 3]>,
    /// The equivalent plastic strain ε̄p at every integration point.
    pub plastic_strain: Vec<f32>,
    /// The transverse shear stresses (σ23, σ31) of every element, in MPa.
    pub transverse_shear: Vec<[f32; 2]>,
    /// Each tool's position, in mm: the translation that moves its mesh from its own frame
    /// into the global frame, one per tool of the operation.
    pub tool_positions: Vec<[f32; 3]>,
}

/// Rows of the current operation's histories (`docs/theory/explicit.md#energies`), one value
/// per row in each column.
///
/// The tool columns hold one entry per row and tool, row-major: tool j of row r is entry
/// r·T + j, for T tools.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HistoryRecord {
    /// The time, in s.
    pub time: Vec<f64>,
    /// The time step Δt that ends at the row's time, in s (at t = 0, the first step).
    pub time_step: Vec<f32>,
    /// Ekin, in N·mm.
    pub kinetic_energy: Vec<f32>,
    /// Eint = Wint − Ehg, elastic and plastic, in N·mm.
    pub internal_energy: Vec<f32>,
    /// Ehg, in N·mm.
    pub hourglass_energy: Vec<f32>,
    /// Ec = Wtool − Wc, in N·mm.
    pub contact_energy: Vec<f32>,
    /// Wtool, the work of all tools on the blank, in N·mm.
    pub tool_work: Vec<f32>,
    /// Wext, the work of other external loads, in N·mm.
    pub external_work: Vec<f32>,
    /// The balance error |Ebal| / max(Ekin, Eint + Ehg, Wtool), 0 while the denominator is 0.
    pub balance_error: Vec<f32>,
    /// The total force FT that each tool exerts on the blank, in N, global frame.
    pub tool_forces: Vec<[f32; 3]>,
    /// Each tool's stroke s(t), in mm (0 for a fixed tool).
    pub tool_strokes: Vec<f32>,
}

impl HistoryRecord {
    /// The number of rows: the length of the time column.
    pub fn rows(&self) -> usize {
        self.time.len()
    }

    /// The scalar columns other than time, with their names.
    fn columns(&self) -> [(&'static str, &[f32]); 8] {
        [
            ("time_step", &self.time_step),
            ("kinetic_energy", &self.kinetic_energy),
            ("internal_energy", &self.internal_energy),
            ("hourglass_energy", &self.hourglass_energy),
            ("contact_energy", &self.contact_energy),
            ("tool_work", &self.tool_work),
            ("external_work", &self.external_work),
            ("balance_error", &self.balance_error),
        ]
    }
}

/// A record handed to the writer, on its way to the writer's thread.
#[derive(Debug)]
pub(crate) enum Content {
    Operation(OperationRecord),
    Mesh(MeshRecord),
    State(StateRecord),
    History(HistoryRecord),
    Other(crate::container::Record),
    /// The END record, which closes the file: only `finish()` sends it.
    End,
}

impl Content {
    /// Makes `buf` the record's bytes.
    pub(crate) fn encode(&self, buf: &mut Vec<u8>) {
        match self {
            Self::End => encode_record(tag::END, &[], buf),
            Self::Operation(operation) => {
                let tools = &operation.tools;
                let names: Vec<u8> = tools.iter().flat_map(|t| t.name.bytes()).collect();
                let vertices: Vec<[f32; 3]> = tools
                    .iter()
                    .flat_map(|t| t.vertices.iter().copied())
                    .collect();
                let triangles: Vec<[u32; 3]> = tools
                    .iter()
                    .flat_map(|t| t.triangles.iter().copied())
                    .collect();
                let name_offsets = offsets(tools.iter().map(|t| t.name.len()));
                let vertex_offsets = offsets(tools.iter().map(|t| t.vertices.len()));
                let triangle_offsets = offsets(tools.iter().map(|t| t.triangles.len()));
                encode_record(
                    tag::OPERATION,
                    &[
                        ArrayRef::column(slice::from_ref(&operation.kind.0)),
                        ArrayRef::column(&names),
                        ArrayRef::column(&name_offsets),
                        ArrayRef::items(&vertices),
                        ArrayRef::column(&vertex_offsets),
                        ArrayRef::items(&triangles),
                        ArrayRef::column(&triangle_offsets),
                    ],
                    buf,
                );
            }
            Self::Mesh(mesh) => encode_record(
                tag::MESH,
                &[
                    ArrayRef::column(slice::from_ref(&mesh.integration_points)),
                    ArrayRef::items(&mesh.nodes),
                    ArrayRef::items(&mesh.elements),
                    ArrayRef::column(&mesh.initial_thickness),
                ],
                buf,
            ),
            Self::State(state) => encode_record(
                tag::STATE,
                &[
                    ArrayRef::column(slice::from_ref(&state.time)),
                    ArrayRef::items(&state.nodes),
                    ArrayRef::column(&state.thickness),
                    ArrayRef::items(&state.stress),
                    ArrayRef::column(&state.plastic_strain),
                    ArrayRef::items(&state.transverse_shear),
                    ArrayRef::items(&state.tool_positions),
                ],
                buf,
            ),
            Self::History(rows) => {
                let mut arrays = vec![ArrayRef::column(&rows.time)];
                arrays.extend(rows.columns().map(|(_, column)| ArrayRef::column(column)));
                arrays.push(ArrayRef::items(&rows.tool_forces));
                arrays.push(ArrayRef::column(&rows.tool_strokes));
                encode_record(tag::HISTORY, &arrays, buf);
            }
            Self::Other(record) => {
                let arrays: Vec<ArrayRef<'_>> = record.arrays.iter().map(ArrayRef::of).collect();
                encode_record(record.tag, &arrays, buf);
            }
        }
    }
}

/// The offsets 0, n0, n0 + n1, … of consecutive runs of the given lengths, whose total the
/// writer has checked to fit in u32.
fn offsets(lengths: impl Iterator<Item = usize>) -> Vec<u32> {
    let mut total = 0_usize;
    std::iter::once(0)
        .chain(lengths.map(|len| {
            total = total.saturating_add(len);
            u32::try_from(total).unwrap_or(u32::MAX)
        }))
        .collect()
}

/// The sizes of the current mesh epoch.
#[derive(Clone, Copy, Debug)]
struct MeshShape {
    nodes: usize,
    elements: usize,
    /// Elements × integration points.
    points: usize,
}

/// What the writer has accepted so far, to check the records that follow against it.
#[derive(Debug, Default)]
pub(crate) struct Layout {
    /// The number of tools of the current operation; None before the first operation.
    tools: Option<usize>,
    /// The current mesh epoch; None until the current operation has a mesh.
    mesh: Option<MeshShape>,
}

fn invalid(record: &'static str, reason: String) -> ResultsError {
    ResultsError::InvalidRecord { record, reason }
}

/// The sum of `lengths` if it fits in u32, the type of the record's offsets.
fn total_fits_u32(mut lengths: impl Iterator<Item = usize>) -> bool {
    let total = lengths.try_fold(0_usize, usize::checked_add);
    total.is_some_and(|total| u32::try_from(total).is_ok())
}

impl Layout {
    /// Checks an operation, which starts a new operation without a mesh.
    pub(crate) fn operation(&mut self, operation: &OperationRecord) -> Result<(), ResultsError> {
        let tools = &operation.tools;
        let fit = total_fits_u32(tools.iter().map(|t| t.name.len()))
            && total_fits_u32(tools.iter().map(|t| t.vertices.len()))
            && total_fits_u32(tools.iter().map(|t| t.triangles.len()));
        if !fit {
            return Err(invalid(
                "operation",
                "its tools have more than 4294967295 name bytes, vertices or triangles in all"
                    .into(),
            ));
        }
        for (index, tool) in tools.iter().enumerate() {
            let n_vertices = tool.vertices.len();
            let outside = tool.triangles.iter().enumerate().find_map(|(t, triangle)| {
                let vertex = triangle.iter().find(|&&v| v as usize >= n_vertices)?;
                Some((t, *vertex))
            });
            if let Some((triangle, vertex)) = outside {
                return Err(invalid(
                    "operation",
                    format!(
                        "triangle {triangle} of tool {index} (\"{}\") refers to vertex {vertex}, \
                         but the tool has {n_vertices} vertices",
                        tool.name
                    ),
                ));
            }
        }
        self.tools = Some(tools.len());
        self.mesh = None;
        Ok(())
    }

    /// Checks a mesh, which starts a new mesh epoch in the current operation.
    pub(crate) fn mesh(&mut self, mesh: &MeshRecord) -> Result<(), ResultsError> {
        if self.tools.is_none() {
            return Err(invalid(
                "mesh",
                "it comes before any operation; write the operation record first".into(),
            ));
        }
        if mesh.integration_points == 0 {
            return Err(invalid(
                "mesh",
                "it has 0 integration points through the thickness; a shell has at least 1".into(),
            ));
        }
        let (n_nodes, n_elements) = (mesh.nodes.len(), mesh.elements.len());
        if mesh.initial_thickness.len() != n_elements {
            return Err(invalid(
                "mesh",
                format!(
                    "it has {} initial thicknesses for {n_elements} elements",
                    mesh.initial_thickness.len()
                ),
            ));
        }
        let outside = mesh.elements.iter().enumerate().find_map(|(e, element)| {
            let node = element.iter().find(|&&n| n as usize >= n_nodes)?;
            Some((e, *node))
        });
        if let Some((element, node)) = outside {
            return Err(invalid(
                "mesh",
                format!(
                    "element {element} refers to node {node}, but the mesh has {n_nodes} nodes"
                ),
            ));
        }
        let points = n_elements
            .checked_mul(mesh.integration_points as usize)
            .ok_or_else(|| invalid("mesh", "it has too many integration points".into()))?;
        self.mesh = Some(MeshShape {
            nodes: n_nodes,
            elements: n_elements,
            points,
        });
        Ok(())
    }

    /// Checks a state against the current mesh and operation.
    pub(crate) fn state(&self, state: &StateRecord) -> Result<(), ResultsError> {
        let (Some(tools), Some(mesh)) = (self.tools, self.mesh) else {
            return Err(invalid(
                "state",
                "it comes before the operation's first mesh; write the mesh record first".into(),
            ));
        };
        let checks = [
            ("node coordinates", state.nodes.len(), mesh.nodes, "nodes"),
            (
                "thicknesses",
                state.thickness.len(),
                mesh.elements,
                "elements",
            ),
            (
                "in-plane stresses",
                state.stress.len(),
                mesh.points,
                "integration points",
            ),
            (
                "plastic strains",
                state.plastic_strain.len(),
                mesh.points,
                "integration points",
            ),
            (
                "transverse shear pairs",
                state.transverse_shear.len(),
                mesh.elements,
                "elements",
            ),
            ("tool positions", state.tool_positions.len(), tools, "tools"),
        ];
        for (what, found, expected, of) in checks {
            if found != expected {
                return Err(invalid(
                    "state",
                    format!("it has {found} {what}, but the file has {expected} {of}"),
                ));
            }
        }
        Ok(())
    }

    /// Checks history rows against the current operation.
    pub(crate) fn history(&self, rows: &HistoryRecord) -> Result<(), ResultsError> {
        let Some(tools) = self.tools else {
            return Err(invalid(
                "history",
                "it comes before any operation; write the operation record first".into(),
            ));
        };
        let n_rows = rows.rows();
        if let Some((name, column)) = rows.columns().into_iter().find(|(_, c)| c.len() != n_rows) {
            return Err(invalid(
                "history",
                format!(
                    "its column {name} has {} rows, but its time column has {n_rows}",
                    column.len()
                ),
            ));
        }
        let entries = n_rows
            .checked_mul(tools)
            .ok_or_else(|| invalid("history", "it has too many rows".into()))?;
        for (what, found) in [
            ("tool forces", rows.tool_forces.len()),
            ("tool strokes", rows.tool_strokes.len()),
        ] {
            if found != entries {
                return Err(invalid(
                    "history",
                    format!(
                        "it has {found} {what}, but {n_rows} rows of {tools} tools need {entries}"
                    ),
                ));
            }
        }
        Ok(())
    }
}
