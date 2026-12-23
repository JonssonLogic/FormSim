//! The M1 forming content field by field (AC #8), several operations and mesh epochs, the
//! changes a version-0 reader survives, and records that break the content rules.

mod common;

use common::{
    Arr, ELEMENTS, KIND_RESULTS, SharedBuffer, TAG_HISTORY, TAG_MESH, TAG_OPERATION, TAG_STATE,
    file_bytes, file_with, history_arrays, mesh_arrays, operation_arrays, record_bytes, sample,
    state_arrays,
};
use formsim_results::container::{Array, ArrayData, Container, Record};
use formsim_results::{
    FileEnd, Header, HistoryRecord, MeshRecord, OperationKind, OperationRecord, Results,
    ResultsWriter, StateRecord, ToolMesh,
};

const NIP: usize = 7;

/// Three quads in a strip, 10 mm wide, with the thicknesses 1, 1.25 and 1.5 mm.
fn strip_mesh() -> MeshRecord {
    let node = |i: usize| [10.0 * (i % 4) as f32, 10.0 * (i / 4) as f32, 0.0];
    MeshRecord {
        integration_points: NIP as u32,
        nodes: (0..8).map(node).collect(),
        elements: ELEMENTS.to_vec(),
        initial_thickness: vec![1.0, 1.25, 1.5],
    }
}

/// A punch of two triangles and a die of one, with a name that is not ASCII.
fn two_tools() -> OperationRecord {
    OperationRecord {
        kind: OperationKind::FORMING,
        tools: vec![
            ToolMesh {
                name: "punch".into(),
                vertices: vec![
                    [0.0, 0.0, 5.0],
                    [30.0, 0.0, 5.0],
                    [30.0, 10.0, 5.0],
                    [0.0, 10.0, 5.0],
                ],
                triangles: vec![[0, 1, 2], [0, 2, 3]],
            },
            ToolMesh {
                name: "die ø50".into(),
                vertices: vec![[0.0, 0.0, -5.0], [30.0, 0.0, -5.0], [15.0, 10.0, -5.0]],
                triangles: vec![[0, 2, 1]],
            },
        ],
    }
}

/// A state whose every value tells where it belongs: the stress of point k of element e is
/// (100e + 10k + 1, 100e + 10k + 2, 100e + 10k + 3) MPa, its ε̄p is (7e + k)/64.
fn telling_state() -> StateRecord {
    let points = ELEMENTS.len() * NIP;
    StateRecord {
        time: 0.0125,
        nodes: (0..8)
            .map(|i| {
                [
                    10.0 * (i % 4) as f32,
                    10.0 * (i / 4) as f32,
                    -0.25 * i as f32,
                ]
            })
            .collect(),
        thickness: vec![0.875, 1.125, 1.375],
        stress: (0..points)
            .map(|p| {
                let (e, k) = (p / NIP, p % NIP);
                let base = (100 * e + 10 * k) as f32;
                [base + 1.0, base + 2.0, base + 3.0]
            })
            .collect(),
        plastic_strain: (0..points).map(|p| p as f32 / 64.0).collect(),
        transverse_shear: (0..3).map(|e| [0.5 + e as f32, -0.25 - e as f32]).collect(),
        tool_positions: vec![[0.0, 0.0, -2.5], [0.0, 0.0, 0.0]],
    }
}

/// Three history rows of two tools, every column different; tool j of row r pushes with
/// (r, j, −100(r + 1) − j) N and has the stroke 2.5r mm for the punch, 0 for the die.
fn telling_history() -> HistoryRecord {
    let entries: Vec<(usize, usize)> = (0..3).flat_map(|r| (0..2).map(move |j| (r, j))).collect();
    HistoryRecord {
        time: vec![0.0, 0.005, 0.0125],
        time_step: vec![2e-7, 2.5e-7, 2.25e-7],
        kinetic_energy: vec![1.0, 2.0, 3.0],
        internal_energy: vec![10.0, 20.0, 30.0],
        hourglass_energy: vec![0.5, 0.25, 0.125],
        contact_energy: vec![-1.0, -2.0, -3.0],
        tool_work: vec![100.0, 200.0, 300.0],
        external_work: vec![7.0, 8.0, 9.0],
        balance_error: vec![0.001, 0.002, 0.003],
        tool_forces: entries
            .iter()
            .map(|&(r, j)| [r as f32, j as f32, -100.0 * (r + 1) as f32 - j as f32])
            .collect(),
        tool_strokes: entries
            .iter()
            .map(|&(r, j)| if j == 0 { 2.5 * r as f32 } else { 0.0 })
            .collect(),
    }
}

/// Writes the records with a writer into memory, then into a file called `name`.
fn written(name: &str, write: impl FnOnce(&mut ResultsWriter)) -> Results {
    let buffer = SharedBuffer::default();
    let mut writer =
        ResultsWriter::from_writer(buffer.clone(), Header::RESULTS, 4).expect("it starts");
    write(&mut writer);
    writer.finish().expect("the writer finishes");
    Results::open(&file_with(name, &buffer.bytes())).expect("the file opens")
}

#[test]
fn the_m1_forming_content_reads_back_field_by_field() {
    let (operation, mesh, state, rows) = (
        two_tools(),
        strip_mesh(),
        telling_state(),
        telling_history(),
    );
    let results = written("m1-content.fsres", |writer| {
        writer
            .write_operation(operation.clone())
            .expect("operation");
        writer.write_mesh(mesh.clone()).expect("mesh");
        writer.write_state(state.clone()).expect("state");
        writer.write_history(rows.clone()).expect("history");
    });

    // The mesh, with 3 elements and 7 integration points, and the operation's 2 tools.
    assert_eq!(results.n_operations(), 1);
    assert_eq!(results.n_epochs(), 1);
    let read = results.mesh().expect("the mesh");
    assert_eq!(read.index, 0);
    assert_eq!(read.integration_points, 7);
    assert_eq!(read.nodes, mesh.nodes.as_slice());
    assert_eq!(read.elements, mesh.elements.as_slice());
    assert_eq!(read.initial_thickness, mesh.initial_thickness.as_slice());
    assert_eq!(read.operation.index, 0);
    assert_eq!(read.operation.kind, OperationKind::FORMING);
    assert_eq!(read.operation.n_tools(), 2);
    for (k, expected) in operation.tools.iter().enumerate() {
        let tool = read.operation.tool(k).expect("both tools");
        assert_eq!(tool.name, expected.name);
        assert_eq!(tool.vertices, expected.vertices.as_slice());
        assert_eq!(tool.triangles, expected.triangles.as_slice());
    }
    assert!(read.operation.tool(2).is_none());
    assert_eq!(results.operation(0).expect("the operation").n_tools(), 2);

    // The state, field by field.
    assert_eq!(results.n_states(), 1);
    let view = results.state(0).expect("the state");
    assert_eq!(view.mesh.index, 0);
    assert_eq!(
        view.mesh.nodes,
        mesh.nodes.as_slice(),
        "the state's own mesh"
    );
    assert_eq!(view.time, 0.0125);
    assert_eq!(view.nodes, state.nodes.as_slice());
    assert_eq!(view.thickness, state.thickness.as_slice());
    assert_eq!(view.stress, state.stress.as_slice());
    assert_eq!(view.plastic_strain, state.plastic_strain.as_slice());
    assert_eq!(view.transverse_shear, state.transverse_shear.as_slice());
    assert_eq!(view.tool_positions, state.tool_positions.as_slice());
    // Point 6 of element 2 is entry 2·7 + 6, and its values say so.
    assert_eq!(view.stress[2 * NIP + 6], [261.0, 262.0, 263.0]);
    assert_eq!(view.plastic_strain[2 * NIP + 6], 20.0 / 64.0);
    assert_eq!(view.transverse_shear[2], [2.5, -2.25]);

    // The history rows, column by column.
    let history = results.history();
    assert_eq!(history.n_rows(), 3);
    assert_eq!(history.n_chunks(), 1);
    let chunk = history.chunk(0).expect("the rows");
    assert_eq!(chunk.operation, 0);
    assert_eq!(chunk.n_tools, 2);
    assert_eq!(chunk.time, rows.time.as_slice());
    assert_eq!(chunk.time_step, rows.time_step.as_slice());
    assert_eq!(chunk.kinetic_energy, rows.kinetic_energy.as_slice());
    assert_eq!(chunk.internal_energy, rows.internal_energy.as_slice());
    assert_eq!(chunk.hourglass_energy, rows.hourglass_energy.as_slice());
    assert_eq!(chunk.contact_energy, rows.contact_energy.as_slice());
    assert_eq!(chunk.tool_work, rows.tool_work.as_slice());
    assert_eq!(chunk.external_work, rows.external_work.as_slice());
    assert_eq!(chunk.balance_error, rows.balance_error.as_slice());
    assert_eq!(chunk.tool_forces, rows.tool_forces.as_slice());
    assert_eq!(chunk.tool_strokes, rows.tool_strokes.as_slice());
    // Tool 1 of row 2 is entry 2·2 + 1.
    assert_eq!(chunk.tool_forces[2 * 2 + 1], [2.0, 1.0, -301.0]);
    assert_eq!(chunk.tool_strokes[2 * 2], 5.0);

    // Past the end, every index gives None.
    assert!(results.state(1).is_none());
    assert!(results.state(usize::MAX).is_none());
    assert!(results.epoch(1).is_none());
    assert!(results.operation(1).is_none());
    assert!(history.chunk(1).is_none());
}

#[test]
fn several_operations_and_mesh_epochs_keep_their_states_and_rows_apart() {
    let tools = two_tools();
    let small = MeshRecord {
        integration_points: 3,
        nodes: vec![[0.0; 3], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
        elements: vec![[0, 1, 2, 3]],
        initial_thickness: vec![2.0],
    };
    let small_state = |time: f64, tools: usize| StateRecord {
        time,
        nodes: small.nodes.clone(),
        thickness: vec![1.75],
        stress: vec![[1.0, 2.0, 3.0]; 3],
        plastic_strain: vec![0.5; 3],
        transverse_shear: vec![[0.0; 2]],
        tool_positions: vec![[0.0; 3]; tools],
    };
    let no_tool_rows = HistoryRecord {
        time: vec![1.0],
        time_step: vec![0.5],
        kinetic_energy: vec![0.0],
        internal_energy: vec![4.0],
        hourglass_energy: vec![0.0],
        contact_energy: vec![0.0],
        tool_work: vec![0.0],
        external_work: vec![0.0],
        balance_error: vec![0.0],
        tool_forces: Vec::new(),
        tool_strokes: Vec::new(),
    };
    let results = written("operations-and-epochs.fsres", |writer| {
        writer.write_operation(tools.clone()).expect("forming");
        writer.write_mesh(strip_mesh()).expect("epoch 0");
        writer.write_state(telling_state()).expect("state 0");
        writer
            .write_history(telling_history())
            .expect("rows of forming");
        writer
            .write_mesh(small.clone())
            .expect("epoch 1, after refinement");
        writer.write_state(small_state(0.25, 2)).expect("state 1");
        writer.write_state(small_state(0.5, 2)).expect("state 2");
        writer
            .write_operation(OperationRecord {
                kind: OperationKind::SPRINGBACK,
                tools: Vec::new(),
            })
            .expect("springback");
        writer.write_mesh(small.clone()).expect("epoch 2");
        writer.write_state(small_state(1.0, 0)).expect("state 3");
        writer
            .write_history(no_tool_rows.clone())
            .expect("rows of springback");
    });

    assert_eq!(results.n_operations(), 2);
    assert_eq!(results.n_epochs(), 3);
    assert_eq!(results.n_states(), 4);
    let epochs: Vec<usize> = (0..4)
        .map(|k| results.state(k).expect("state").mesh.index)
        .collect();
    assert_eq!(epochs, [0, 1, 1, 2]);
    let times: Vec<f64> = (0..4)
        .map(|k| results.state(k).expect("state").time)
        .collect();
    assert_eq!(times, [0.0125, 0.25, 0.5, 1.0]);

    let operations: Vec<usize> = (0..3)
        .map(|e| results.epoch(e).expect("epoch").operation.index)
        .collect();
    assert_eq!(operations, [0, 0, 1]);
    assert_eq!(
        results.epoch(1).expect("epoch 1").nodes,
        small.nodes.as_slice()
    );
    assert_eq!(results.epoch(1).expect("epoch 1").integration_points, 3);
    let springback = results.epoch(2).expect("epoch 2").operation;
    assert_eq!(springback.kind, OperationKind::SPRINGBACK);
    assert_eq!(springback.n_tools(), 0);
    assert_eq!(springback.tools().len(), 0);
    assert_eq!(
        results.mesh().expect("the first mesh").nodes,
        strip_mesh().nodes.as_slice()
    );
    assert!(results.state(3).expect("state 3").tool_positions.is_empty());

    let history = results.history();
    assert_eq!(history.n_rows(), 4);
    let chunks: Vec<(usize, usize, usize)> = history
        .chunks()
        .map(|chunk| (chunk.operation, chunk.n_tools, chunk.time.len()))
        .collect();
    assert_eq!(chunks, [(0, 2, 3), (1, 0, 1)]);
    assert!(
        history
            .chunk(1)
            .expect("springback rows")
            .tool_forces
            .is_empty()
    );
}

#[test]
fn a_record_of_an_unknown_type_is_skipped_and_readable_through_the_container() {
    let custom = Record {
        tag: 99,
        arrays: vec![
            Array {
                columns: 2,
                data: ArrayData::F64(vec![1.5, 2.5, 3.5, 4.5]),
            },
            Array {
                columns: 1,
                data: ArrayData::U8(b"note".to_vec()),
            },
        ],
    };
    let results = written("unknown-record.fsres", |writer| {
        writer.write_operation(two_tools()).expect("operation");
        writer.write_mesh(strip_mesh()).expect("mesh");
        writer.write_state(telling_state()).expect("state 0");
        writer
            .write_record(custom.clone())
            .expect("a record of other content");
        writer.write_state(telling_state()).expect("state 1");
    });
    assert_eq!(results.n_states(), 2, "the unknown record is skipped");
    assert_eq!(results.end(), &FileEnd::Closed);

    let container = results.container();
    let tags: Vec<u32> = container.records().map(|record| record.tag()).collect();
    assert_eq!(tags, [TAG_OPERATION, TAG_MESH, TAG_STATE, 99, TAG_STATE]);
    let record = container.record(3).expect("the custom record");
    assert_eq!(record.n_arrays(), 2);
    assert_eq!(record.array::<f64>(0), Some(&[1.5, 2.5, 3.5, 4.5][..]));
    assert_eq!(
        record.items::<f64, 2>(0),
        Some(&[[1.5, 2.5], [3.5, 4.5]][..])
    );
    assert_eq!(
        record.info(0).map(|info| (info.columns, info.rows)),
        Some((2, 2))
    );
    assert_eq!(record.array::<u8>(1), Some(&b"note"[..]));
    assert_eq!(record.array::<f32>(0), None, "the wrong element type");
    assert_eq!(
        record.items::<f64, 3>(0),
        None,
        "the wrong number of columns"
    );
    assert_eq!(record.array::<f64>(2), None, "no such array");
    assert!(container.record(5).is_none());
}

/// The offset of record `index` in a file of `records`.
fn offset_of(records: &[Vec<u8>], index: usize) -> usize {
    24 + records[..index].iter().map(Vec::len).sum::<usize>()
}

#[test]
fn arrays_appended_to_known_records_are_ignored() {
    let extra = |mut arrays: Vec<Arr>| {
        arrays.push(Arr::U32(1, vec![7, 7]));
        arrays
    };
    let records = vec![
        record_bytes(TAG_OPERATION, &extra(operation_arrays(&two_tools()))),
        record_bytes(TAG_MESH, &extra(mesh_arrays(&strip_mesh()))),
        record_bytes(TAG_STATE, &extra(state_arrays(&telling_state()))),
        record_bytes(TAG_HISTORY, &extra(history_arrays(&telling_history()))),
    ];
    let path = file_with(
        "extra-arrays.fsres",
        &file_bytes(KIND_RESULTS, &records, true),
    );
    let results = Results::open(&path).expect("the file opens");
    assert_eq!(results.end(), &FileEnd::Closed);
    assert_eq!(results.n_states(), 1);
    assert_eq!(
        results.state(0).expect("the state").stress,
        telling_state().stress.as_slice()
    );
    assert_eq!(results.mesh().expect("the mesh").operation.n_tools(), 2);
    assert_eq!(results.history().n_rows(), 3);
}

/// Opens a file of `records` (closed by an END record) and checks that the reader stops
/// before record `bad` and that the cause names every one of `words`.
fn assert_damaged_at(name: &str, records: &[Vec<u8>], bad: usize, words: &[&str]) -> Results {
    let bytes = file_bytes(KIND_RESULTS, records, true);
    let results = Results::open(&file_with(name, &bytes)).expect("the file opens");
    let offset = offset_of(records, bad);
    match results.end() {
        FileEnd::Damaged {
            offset: found,
            cause,
        } => {
            assert_eq!(*found, offset as u64, "{name}: {cause}");
            for word in words {
                assert!(cause.contains(word), "{name}: {word:?} is not in: {cause}");
            }
        }
        other => panic!("{name}: the file ends {other:?}"),
    }
    assert_eq!(
        results.ignored_bytes(),
        (bytes.len() - offset) as u64,
        "{name}"
    );
    results
}

#[test]
fn a_record_that_breaks_the_content_rules_ends_the_readable_part() {
    let operation = record_bytes(TAG_OPERATION, &operation_arrays(&two_tools()));
    let mesh = record_bytes(TAG_MESH, &mesh_arrays(&strip_mesh()));
    let state = record_bytes(TAG_STATE, &state_arrays(&telling_state()));
    let rows = record_bytes(TAG_HISTORY, &history_arrays(&telling_history()));

    // A state of 7 nodes on a mesh of 8: states 1 and on are not read.
    let mut short = telling_state();
    short.nodes.pop();
    let bad_state = record_bytes(TAG_STATE, &state_arrays(&short));
    let records = [&operation, &mesh, &state, &bad_state, &state].map(Clone::clone);
    let results = assert_damaged_at("bad-state.fsres", &records, 3, &["array 1", "7", "8"]);
    assert_eq!(results.n_states(), 1);

    // Records out of order: a state before any mesh, rows before any operation.
    assert_damaged_at(
        "state-first.fsres",
        &[operation.clone(), state.clone()],
        1,
        &["mesh"],
    );
    let only_rows = std::slice::from_ref(&rows);
    let results = assert_damaged_at("rows-first.fsres", only_rows, 0, &["operation"]);
    assert_eq!(results.n_operations(), 0);

    // A known array of the wrong element type: the thickness as f64.
    let mut arrays = state_arrays(&telling_state());
    arrays[2] = Arr::F64(1, vec![1.0, 1.0, 1.0]);
    let records = [
        operation.clone(),
        mesh.clone(),
        record_bytes(TAG_STATE, &arrays),
    ];
    assert_damaged_at("f64-thickness.fsres", &records, 2, &["array 2"]);

    // A mesh that misses an array, or whose element names a node it does not have, or that
    // has no integration points.
    let mut arrays = mesh_arrays(&strip_mesh());
    arrays.pop();
    let records = [operation.clone(), record_bytes(TAG_MESH, &arrays)];
    let results = assert_damaged_at("mesh-3-arrays.fsres", &records, 1, &["array 3"]);
    assert!(results.mesh().is_none());
    let mut bad = strip_mesh();
    bad.elements[1][2] = 8;
    let records = [
        operation.clone(),
        record_bytes(TAG_MESH, &mesh_arrays(&bad)),
    ];
    assert_damaged_at(
        "mesh-node-8.fsres",
        &records,
        1,
        &["element 1", "node 8", "8 nodes"],
    );
    let mut bad = strip_mesh();
    bad.integration_points = 0;
    let records = [
        operation.clone(),
        record_bytes(TAG_MESH, &mesh_arrays(&bad)),
    ];
    assert_damaged_at("mesh-no-points.fsres", &records, 1, &["integration points"]);

    // An operation whose name is not UTF-8, whose offsets run backwards, or whose triangle
    // names a vertex its tool does not have.
    let mut arrays = operation_arrays(&two_tools());
    arrays[1] = Arr::U8(vec![0xFF; 5 + "die ø50".len()]);
    let results = assert_damaged_at(
        "name-not-utf8.fsres",
        &[record_bytes(TAG_OPERATION, &arrays)],
        0,
        &["tool 0", "UTF-8"],
    );
    assert_eq!(results.n_operations(), 0);
    let mut arrays = operation_arrays(&two_tools());
    arrays[4] = Arr::U32(1, vec![0, 5, 4]);
    assert_damaged_at(
        "offsets-backwards.fsres",
        &[record_bytes(TAG_OPERATION, &arrays)],
        0,
        &["vertex offsets"],
    );
    let mut bad = two_tools();
    bad.tools[1].triangles[0] = [0, 3, 1];
    assert_damaged_at(
        "triangle-vertex-3.fsres",
        &[record_bytes(TAG_OPERATION, &operation_arrays(&bad))],
        0,
        &["triangle 0", "tool 1", "vertex 3", "3 vertices"],
    );

    // Rows whose tool columns do not fit the operation's two tools.
    let mut arrays = history_arrays(&telling_history());
    arrays[10] = Arr::F32(1, vec![0.0; 5]);
    let records = [operation.clone(), record_bytes(TAG_HISTORY, &arrays)];
    assert_damaged_at("rows-5-strokes.fsres", &records, 1, &["array 10", "5", "6"]);

    // The same records in a good order read to the end.
    let records = [operation, mesh, state, rows];
    let path = file_with(
        "good-order.fsres",
        &file_bytes(KIND_RESULTS, &records, true),
    );
    let results = Results::open(&path).expect("the file opens");
    assert_eq!(results.end(), &FileEnd::Closed);
    assert_eq!(results.n_states(), 1);
}

/// What is wrong with the reader of a file of `records` (closed by an END record), if it does
/// not stop before record `bad` with a cause that names every one of `words` and with the rest
/// of the file ignored; None if it does.
fn damage_missed(name: &str, records: &[Vec<u8>], bad: usize, words: &[String]) -> Option<String> {
    let bytes = file_bytes(KIND_RESULTS, records, true);
    let results = match Results::open(&file_with(name, &bytes)) {
        Ok(results) => results,
        Err(error) => return Some(format!("{name}: {error}")),
    };
    let offset = offset_of(records, bad) as u64;
    match results.end() {
        FileEnd::Damaged {
            offset: found,
            cause,
        } if *found == offset => {
            let absent: Vec<&String> = words.iter().filter(|w| !cause.contains(*w)).collect();
            if !absent.is_empty() {
                return Some(format!("{name}: {absent:?} not in: {cause}"));
            }
        }
        other => return Some(format!("{name}: the file ends {other:?}")),
    }
    let ignored = bytes.len() as u64 - offset;
    (results.ignored_bytes() != ignored).then(|| {
        format!(
            "{name}: {} bytes ignored, not {ignored}",
            results.ignored_bytes()
        )
    })
}

#[test]
fn every_row_rule_and_offsets_rule_ends_the_readable_part() {
    // The operation has T = 2 tools: "punch" (4 vertices, 2 triangles) and "die ø50" (3
    // vertices, 1 triangle), 13 name bytes in all. The mesh has N = 8, E = 3 and NIP = 7, so
    // E·NIP = 21. The history record has R = 3 rows, so R·T = 6.
    let operation = record_bytes(TAG_OPERATION, &operation_arrays(&two_tools()));
    let mesh = record_bytes(TAG_MESH, &mesh_arrays(&strip_mesh()));
    let words = |words: &[&str]| words.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>();
    // The record's tag, the array that is replaced, the array put in its place, and words of
    // the cause.
    let mut cases: Vec<(u32, usize, Arr, Vec<String>)> = vec![
        // OPERATION: one kind; T + 1 rows in each offsets array; offsets that start at 0,
        // never fall and end at the rows of the array they index.
        (
            TAG_OPERATION,
            0,
            Arr::U32(1, vec![1, 1]),
            words(&["array 0 (kind)", "2 rows"]),
        ),
        (
            TAG_OPERATION,
            2,
            Arr::U32(1, vec![]),
            words(&["array 2 (name offsets)", "0 rows"]),
        ),
        (
            TAG_OPERATION,
            4,
            Arr::U32(1, vec![0, 7]),
            words(&["array 4 (vertex offsets)", "2 rows", "has 3"]),
        ),
        (
            TAG_OPERATION,
            6,
            Arr::U32(1, vec![0, 3]),
            words(&["array 6 (triangle offsets)", "2 rows", "has 3"]),
        ),
        (
            TAG_OPERATION,
            2,
            Arr::U32(1, vec![1, 5, 13]),
            words(&["name offsets", "from 0 to 13"]),
        ),
        (
            TAG_OPERATION,
            2,
            Arr::U32(1, vec![0, 5, 12]),
            words(&["name offsets", "from 0 to 13"]),
        ),
        (
            TAG_OPERATION,
            4,
            Arr::U32(1, vec![0, 8, 7]),
            words(&["vertex offsets", "from 0 to 7"]),
        ),
        (
            TAG_OPERATION,
            6,
            Arr::U32(1, vec![0, 2, 4]),
            words(&["triangle offsets", "from 0 to 3"]),
        ),
        // MESH: one NIP; E initial thicknesses.
        (
            TAG_MESH,
            0,
            Arr::U32(1, vec![7, 7]),
            words(&["array 0 (integration points)", "2 rows"]),
        ),
        (
            TAG_MESH,
            3,
            Arr::F32(1, vec![1.0, 1.25]),
            words(&["array 3 (initial thickness)", "2 rows", "3 elements"]),
        ),
        // STATE: 1 time, N nodes, E thicknesses, E·NIP stresses and plastic strains, E shear
        // pairs, T tool positions.
        (
            TAG_STATE,
            0,
            Arr::F64(1, vec![0.0, 0.0125]),
            words(&["array 0 (time)", "2 rows"]),
        ),
        (
            TAG_STATE,
            1,
            Arr::F32(3, vec![0.0; 21]),
            words(&["array 1 (node coordinates)", "7 rows", "8 nodes"]),
        ),
        (
            TAG_STATE,
            2,
            Arr::F32(1, vec![1.0; 4]),
            words(&["array 2 (thickness)", "4 rows", "3 elements"]),
        ),
        (
            TAG_STATE,
            3,
            Arr::F32(3, vec![0.0; 60]),
            words(&[
                "array 3 (in-plane stress)",
                "20 rows",
                "21 integration points",
            ]),
        ),
        (
            TAG_STATE,
            4,
            Arr::F32(1, vec![0.0; 22]),
            words(&[
                "array 4 (plastic strain)",
                "22 rows",
                "21 integration points",
            ]),
        ),
        (
            TAG_STATE,
            5,
            Arr::F32(2, vec![0.0; 4]),
            words(&["array 5 (transverse shear)", "2 rows", "3 elements"]),
        ),
        (
            TAG_STATE,
            6,
            Arr::F32(3, vec![0.0; 3]),
            words(&["array 6 (tool positions)", "2 tools"]),
        ),
        // HISTORY: R·T rows in the tool columns.
        (
            TAG_HISTORY,
            9,
            Arr::F32(3, vec![0.0; 15]),
            words(&["array 9 (tool forces)", "5 rows", "need 6"]),
        ),
        (
            TAG_HISTORY,
            10,
            Arr::F32(1, vec![0.0; 5]),
            words(&["array 10 (tool strokes)", "5 rows", "need 6"]),
        ),
    ];
    // HISTORY: R rows in every other column.
    for index in 1..=8 {
        let array = format!("array {index} (");
        let rule = vec![
            array,
            "2 rows".to_owned(),
            "array 0 (time) has 3".to_owned(),
        ];
        cases.push((TAG_HISTORY, index, Arr::F32(1, vec![0.0; 2]), rule));
    }

    let mut missed = Vec::new();
    for (case, (tag, index, array, words)) in cases.into_iter().enumerate() {
        let (mut arrays, before) = match tag {
            TAG_OPERATION => (operation_arrays(&two_tools()), vec![]),
            TAG_MESH => (mesh_arrays(&strip_mesh()), vec![operation.clone()]),
            TAG_STATE => (
                state_arrays(&telling_state()),
                vec![operation.clone(), mesh.clone()],
            ),
            _ => (history_arrays(&telling_history()), vec![operation.clone()]),
        };
        arrays[index] = array;
        let bad = before.len();
        let mut records = before;
        records.push(record_bytes(tag, &arrays));
        let name = format!("rule-{case}.fsres");
        missed.extend(damage_missed(&name, &records, bad, &words));
    }
    assert!(
        missed.is_empty(),
        "rules that the reader did not enforce:\n{}",
        missed.join("\n")
    );
}

#[test]
fn bytes_after_the_end_record_are_not_read_and_count_as_ignored() {
    let records = [
        record_bytes(TAG_OPERATION, &operation_arrays(&two_tools())),
        record_bytes(TAG_MESH, &mesh_arrays(&strip_mesh())),
        record_bytes(TAG_STATE, &state_arrays(&telling_state())),
    ];
    let mut bytes = file_bytes(KIND_RESULTS, &records, true);
    let closed = bytes.len();
    // A complete, valid state after the END record, and 5 bytes more. FormSim writes nothing
    // after the END record, so another program appended them.
    bytes.extend(record_bytes(TAG_STATE, &state_arrays(&telling_state())));
    bytes.extend(b"tail.");
    let after = (bytes.len() - closed) as u64;
    let path = file_with("after-end.fsres", &bytes);

    let results = Results::open(&path).expect("the file opens");
    assert_eq!(results.end(), &FileEnd::Closed);
    assert_eq!(
        results.n_states(),
        1,
        "nothing after the END record is read"
    );
    assert_eq!(results.ignored_bytes(), after);
    let container = Container::open(&path).expect("the container opens");
    assert_eq!(container.end(), &FileEnd::Closed);
    assert_eq!(container.n_records(), records.len());
    assert_eq!(container.ignored_bytes(), after);
}

#[test]
fn the_container_opens_any_kind_and_lists_its_records() {
    let sample = sample();
    let records = common::sample_records(&sample);
    let path = file_with(
        "container.fsres",
        &file_bytes(KIND_RESULTS, &records, false),
    );
    let container = Container::open(&path).expect("the container opens");
    assert_eq!(container.n_records(), records.len());
    assert_eq!(
        container.end(),
        &FileEnd::Cut,
        "no END record: the writer did not close it"
    );
    assert_eq!(container.ignored_bytes(), 0);
    for (k, record) in container.records().enumerate() {
        assert_eq!(record.offset() as usize, offset_of(&records, k));
    }
}
