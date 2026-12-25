//! The records that a run hands to the results writer (docs/formats/results.md; explicit.md,
//! "Output"): owned copies in f32, from the solver's f64.

use std::mem;

use formsim_core::math::Vec3;
use formsim_results::{
    HistoryRecord, MeshRecord, OperationKind, OperationRecord, ResultsError, ResultsWriter,
    StateRecord, ToolMesh,
};

use crate::{FormingSetup, Solver};

/// A vector in f32.
fn f32x3(v: &Vec3) -> [f32; 3] {
    [v.x as f32, v.y as f32, v.z as f32]
}

/// The forming operation with its tools' meshes, in tool order.
pub(crate) fn operation(setup: &FormingSetup) -> OperationRecord {
    OperationRecord {
        kind: OperationKind::FORMING,
        tools: setup
            .tools
            .iter()
            .map(|tool| ToolMesh {
                name: tool.name.clone(),
                vertices: tool.mesh.vertices().iter().map(f32x3).collect(),
                triangles: tool
                    .mesh
                    .triangles()
                    .iter()
                    .map(|triangle| triangle.map(|vertex| vertex.0))
                    .collect(),
            })
            .collect(),
    }
}

/// The blank's mesh at t = 0.
pub(crate) fn mesh(setup: &FormingSetup) -> MeshRecord {
    let elements = &setup.mesh.elements;
    MeshRecord {
        integration_points: setup.shell.nip() as u32,
        nodes: setup.mesh.nodes.iter().map(f32x3).collect(),
        elements: elements
            .iter()
            .map(|element| element.map(|node| node.0))
            .collect(),
        initial_thickness: vec![setup.thickness as f32; elements.len()],
    }
}

/// The state at the solver's current time: the integration points of each element in
/// ascending ζ, as the element keeps them.
pub(crate) fn state(solver: &Solver) -> StateRecord {
    let states = solver.element_states();
    StateRecord {
        time: solver.time(),
        nodes: solver.positions().iter().map(f32x3).collect(),
        thickness: states.thickness().iter().map(|&t| t as f32).collect(),
        stress: states
            .points()
            .iter()
            .map(|p| {
                [
                    p.stress.s11 as f32,
                    p.stress.s22 as f32,
                    p.stress.s12 as f32,
                ]
            })
            .collect(),
        plastic_strain: states.points().iter().map(|p| p.eps_p as f32).collect(),
        transverse_shear: states
            .transverse_shear()
            .iter()
            .map(|&[s23, s31]| [s23 as f32, s31 as f32])
            .collect(),
        tool_positions: solver.tool_positions().iter().map(f32x3).collect(),
    }
}

/// The history rows that are not written yet.
#[derive(Default)]
pub(crate) struct HistoryRows {
    rows: HistoryRecord,
}

impl HistoryRows {
    /// Adds the row of the solver's current time.
    pub fn push(&mut self, solver: &Solver) {
        let rows = &mut self.rows;
        let e = solver.energies();
        rows.time.push(solver.time());
        rows.time_step.push(solver.time_step() as f32);
        rows.kinetic_energy.push(e.kinetic as f32);
        rows.internal_energy.push(e.internal as f32);
        rows.hourglass_energy.push(e.hourglass as f32);
        rows.contact_energy.push(e.contact as f32);
        rows.tool_work.push(e.tool_work as f32);
        rows.external_work.push(e.external_work as f32);
        rows.balance_error.push(solver.balance_error() as f32);
        rows.tool_forces
            .extend(solver.tool_forces().iter().map(f32x3));
        rows.tool_strokes
            .extend(solver.tool_strokes().iter().map(|&s| s as f32));
    }

    /// Writes the rows as one HISTORY record, if there are any.
    pub fn flush(&mut self, writer: &mut ResultsWriter) -> Result<(), ResultsError> {
        if self.rows.rows() == 0 {
            return Ok(());
        }
        writer.write_history(mem::take(&mut self.rows))
    }
}
