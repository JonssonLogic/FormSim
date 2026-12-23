//! The reader of results files: M1's forming content (`docs/formats/results.md`, "Results
//! content"), indexed over a memory-mapped [`Container`].

use std::fmt;
use std::fs::File;
use std::ops::Range;
use std::path::Path;

use crate::container::{Container, ContentKind, DType, FileEnd, RecordView, tag};
use crate::content::OperationKind;
use crate::error::ResultsError;

/// A results file (`.fsres`), memory-mapped: the views it returns borrow their arrays from the
/// map, without copying.
///
/// [`open`](Self::open) checks every record's length, checksum and directory (in
/// [`Container`]) and the content rules of the format reference (`docs/formats/results.md`,
/// "Record order": the order of the records, every array where it belongs with the element
/// type, columns and rows that the mesh and the operation call for, and the value rules), and
/// indexes the operations, mesh epochs, states and history records. It stops at the first
/// record that fails a check, as at the end of a file that a crash cut short (R-EXP-03): the
/// records before it read as usual, [`end`](Self::end) says why the reader stopped, and
/// [`ignored_bytes`](Self::ignored_bytes) how much it left unread. Indices past the end give
/// None and never panic.
pub struct Results {
    container: Container,
    index: Index,
    end: FileEnd,
    ignored_bytes: u64,
}

/// An operation: what it does, and its tools.
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct OperationView<'a> {
    /// The operation's index among the file's operations, counted from 0.
    pub index: usize,
    /// What the operation does.
    pub kind: OperationKind,
    names: &'a [u8],
    name_offsets: &'a [u32],
    vertices: &'a [[f32; 3]],
    vertex_offsets: &'a [u32],
    triangles: &'a [[u32; 3]],
    triangle_offsets: &'a [u32],
}

/// A rigid tool of an operation: its name and its triangle mesh in its own frame.
#[derive(Clone, Copy, Debug, Default)]
#[non_exhaustive]
pub struct ToolView<'a> {
    /// The tool's name, for example `"punch"`.
    pub name: &'a str,
    /// The vertices in the tool's own frame, in mm. A state's
    /// [`tool_positions`](StateView::tool_positions) move them into the global frame.
    pub vertices: &'a [[f32; 3]],
    /// The triangles, as indices into `vertices` counted from 0.
    pub triangles: &'a [[u32; 3]],
}

/// The mesh of a mesh epoch, with the operation that the epoch belongs to.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct MeshView<'a> {
    /// The epoch's index among the file's mesh epochs, counted from 0.
    pub index: usize,
    /// The operation that the epoch belongs to, with its tools.
    pub operation: OperationView<'a>,
    /// NIP, the number of integration points through the thickness of every element.
    pub integration_points: usize,
    /// The nodes' reference coordinates, in mm: in M1, at t = 0.
    pub nodes: &'a [[f32; 3]],
    /// The elements: four node indices each, counted from 0 and counterclockwise about the
    /// shell normal.
    pub elements: &'a [[u32; 4]],
    /// Each element's initial thickness t0, in mm.
    pub initial_thickness: &'a [f32],
}

/// A state: the blank and the tools at one time, on the mesh of its epoch.
///
/// Integration-point arrays are element-major: point k of element e is entry e·NIP + k, and
/// the points of an element are in ascending ζ, the thickness coordinate that is −1 at the
/// bottom of the shell and +1 at its top.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct StateView<'a> {
    /// The mesh of the state's epoch, with its operation: the mesh that the state's arrays
    /// fit, and the one to pass to the [`derived`](crate::derived) functions with them.
    /// `mesh.index` is the epoch.
    pub mesh: MeshView<'a>,
    /// The time, in s.
    pub time: f64,
    /// The nodes' coordinates, in mm, one per node of the mesh.
    pub nodes: &'a [[f32; 3]],
    /// Each element's thickness t, in mm.
    pub thickness: &'a [f32],
    /// The in-plane stress (σ11, σ22, σ12) at every integration point, in MPa, in the
    /// material frame (in M1, the element frame).
    pub stress: &'a [[f32; 3]],
    /// The equivalent plastic strain ε̄p at every integration point.
    pub plastic_strain: &'a [f32],
    /// The transverse shear stresses (σ23, σ31) of every element, in MPa.
    pub transverse_shear: &'a [[f32; 2]],
    /// Each tool's position, in mm: the translation from the tool's own frame into the global
    /// frame, one per tool of the operation.
    pub tool_positions: &'a [[f32; 3]],
}

/// The history rows of a results file, in the chunks in which the writer wrote them: one
/// chunk per history record.
#[derive(Clone, Copy, Debug)]
pub struct HistoryView<'a> {
    results: &'a Results,
}

/// The rows of one history record (`docs/theory/explicit.md#energies`): one value per row in
/// each column, and one entry per row and tool in the tool columns, row-major: tool j of row r
/// is entry r·T + j, for T tools.
#[derive(Clone, Copy, Debug, Default)]
#[non_exhaustive]
pub struct HistoryChunk<'a> {
    /// The index of the operation that the rows belong to.
    pub operation: usize,
    /// T, the number of tools of that operation.
    pub n_tools: usize,
    /// The time, in s.
    pub time: &'a [f64],
    /// The time step Δt that ends at the row's time, in s (at t = 0, the first step).
    pub time_step: &'a [f32],
    /// Ekin, in N·mm.
    pub kinetic_energy: &'a [f32],
    /// Eint, in N·mm.
    pub internal_energy: &'a [f32],
    /// Ehg, in N·mm.
    pub hourglass_energy: &'a [f32],
    /// Ec, in N·mm.
    pub contact_energy: &'a [f32],
    /// Wtool, in N·mm.
    pub tool_work: &'a [f32],
    /// Wext, in N·mm.
    pub external_work: &'a [f32],
    /// The energy balance error, relative.
    pub balance_error: &'a [f32],
    /// The total force FT that each tool exerts on the blank, in N, global frame.
    pub tool_forces: &'a [[f32; 3]],
    /// Each tool's stroke s(t), in mm.
    pub tool_strokes: &'a [f32],
}

impl Results {
    /// Maps the results file at `path`, checks it and indexes its content.
    ///
    /// # Errors
    ///
    /// Those of [`Container::open`], and [`ResultsError::WrongContent`] if the file holds
    /// another content kind, such as a blank state.
    pub fn open(path: &Path) -> Result<Self, ResultsError> {
        Self::from_container(Container::open(path)?)
    }

    /// Maps a results file that is open already, checks it and indexes its content: for
    /// example a file that a run still writes, to read it again as it grows.
    ///
    /// # Errors
    ///
    /// Those of [`Container::from_file`], and [`ResultsError::WrongContent`] if the file holds
    /// another content kind, such as a blank state.
    pub fn from_file(file: &File) -> Result<Self, ResultsError> {
        Self::from_container(Container::from_file(file)?)
    }

    fn from_container(container: Container) -> Result<Self, ResultsError> {
        if container.kind() != ContentKind::RESULTS {
            return Err(ResultsError::WrongContent {
                found: container.kind(),
                expected: ContentKind::RESULTS,
            });
        }
        let (index, damage) = Index::build(&container);
        let (end, ignored_bytes) = match damage {
            Some((offset, cause)) => {
                let ignored = container.bytes().len() as u64 - offset;
                (FileEnd::Damaged { offset, cause }, ignored)
            }
            None => (container.end().clone(), container.ignored_bytes()),
        };
        Ok(Self {
            container,
            index,
            end,
            ignored_bytes,
        })
    }

    /// The container below: the mapped bytes and every record, those of other content too.
    pub fn container(&self) -> &Container {
        &self.container
    }

    /// The number of states.
    pub fn n_states(&self) -> usize {
        self.index.states.len()
    }

    /// State `index`, counted from 0 over all epochs and operations; None past the last.
    pub fn state(&self, index: usize) -> Option<StateView<'_>> {
        let entry = self.index.states.get(index)?;
        let record = self.container.record(entry.record)?;
        Some(StateView {
            mesh: self.epoch(entry.epoch)?,
            time: *record.array::<f64>(0)?.first()?,
            nodes: record.items(1)?,
            thickness: record.array(2)?,
            stress: record.items(3)?,
            plastic_strain: record.array(4)?,
            transverse_shear: record.items(5)?,
            tool_positions: record.items(6)?,
        })
    }

    /// The mesh of the first epoch, with its operation's tools; None if the file has no mesh
    /// (a run that stopped before it wrote one). It fits the states of the first epoch only:
    /// in a file of several epochs, a state's own mesh is [`StateView::mesh`].
    pub fn mesh(&self) -> Option<MeshView<'_>> {
        self.epoch(0)
    }

    /// The number of mesh epochs. Version 1 of FormSim writes one per file.
    pub fn n_epochs(&self) -> usize {
        self.index.epochs.len()
    }

    /// The mesh of epoch `index`, with its operation; None past the last epoch.
    pub fn epoch(&self, index: usize) -> Option<MeshView<'_>> {
        let entry = self.index.epochs.get(index)?;
        let record = self.container.record(entry.record)?;
        Some(MeshView {
            index,
            operation: self.operation(entry.operation)?,
            integration_points: *record.array::<u32>(0)?.first()? as usize,
            nodes: record.items(1)?,
            elements: record.items(2)?,
            initial_thickness: record.array(3)?,
        })
    }

    /// The number of operations. Version 1 of FormSim writes one per file.
    pub fn n_operations(&self) -> usize {
        self.index.operations.len()
    }

    /// Operation `index`; None past the last operation.
    pub fn operation(&self, index: usize) -> Option<OperationView<'_>> {
        let entry = self.index.operations.get(index)?;
        OperationView::of(index, &self.container.record(entry.record)?)
    }

    /// The history rows of every operation.
    pub fn history(&self) -> HistoryView<'_> {
        HistoryView { results: self }
    }

    /// The bytes that the reader did not read: from the first byte of the record at which it
    /// stopped (cut short, damaged, or breaking the content rules) to the end of the file, or,
    /// for a closed file, the bytes after the END record, which FormSim never writes. 0 for a
    /// file that FormSim closed and nothing changed afterwards; a viewer notes a closed file
    /// with ignored bytes as changed after FormSim closed it.
    pub fn ignored_bytes(&self) -> u64 {
        self.ignored_bytes
    }

    /// How the file ends: closed by its writer, cut short, or damaged at a record that fails
    /// its checksum or does not follow the format. A viewer notes [`FileEnd::Cut`] as a run
    /// that did not finish, and [`FileEnd::Damaged`] as a damaged file, whose run may have
    /// finished.
    pub fn end(&self) -> &FileEnd {
        &self.end
    }
}

impl fmt::Debug for Results {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Results")
            .field("container", &self.container)
            .field("operations", &self.index.operations.len())
            .field("epochs", &self.index.epochs.len())
            .field("states", &self.index.states.len())
            .field("history_rows", &self.index.rows)
            .field("end", &self.end)
            .field("ignored_bytes", &self.ignored_bytes)
            .finish()
    }
}

/// The range of entries of item `index` in CSR offsets; None past the last item or for
/// offsets that do not rise.
fn run(offsets: &[u32], index: usize) -> Option<Range<usize>> {
    let start = *offsets.get(index)? as usize;
    let end = *offsets.get(index.checked_add(1)?)? as usize;
    (start <= end).then_some(start..end)
}

impl<'a> OperationView<'a> {
    /// The view of an OPERATION record whose arrays have their element types and columns.
    fn of(index: usize, record: &RecordView<'a>) -> Option<Self> {
        Some(Self {
            index,
            kind: OperationKind(*record.array::<u32>(0)?.first()?),
            names: record.array(1)?,
            name_offsets: record.array(2)?,
            vertices: record.items(3)?,
            vertex_offsets: record.array(4)?,
            triangles: record.items(5)?,
            triangle_offsets: record.array(6)?,
        })
    }

    /// The number of tools.
    pub fn n_tools(&self) -> usize {
        self.name_offsets.len().saturating_sub(1)
    }

    /// Tool `index`, counted from 0 in the order in which states and histories list the
    /// tools; None past the last tool.
    pub fn tool(&self, index: usize) -> Option<ToolView<'a>> {
        let name = self.names.get(run(self.name_offsets, index)?)?;
        Some(ToolView {
            name: std::str::from_utf8(name).ok()?,
            vertices: self.vertices.get(run(self.vertex_offsets, index)?)?,
            triangles: self.triangles.get(run(self.triangle_offsets, index)?)?,
        })
    }

    /// Every tool, in order.
    pub fn tools(&self) -> impl ExactSizeIterator<Item = ToolView<'a>> + use<'a> {
        let operation = *self;
        // The reader checked every tool when it opened the file, so the default never shows.
        (0..self.n_tools()).map(move |index| operation.tool(index).unwrap_or_default())
    }
}

impl fmt::Debug for OperationView<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names: Vec<&str> = self.tools().map(|tool| tool.name).collect();
        f.debug_struct("OperationView")
            .field("index", &self.index)
            .field("kind", &self.kind)
            .field("tools", &names)
            .finish_non_exhaustive()
    }
}

impl<'a> HistoryView<'a> {
    /// The number of rows of all chunks.
    pub fn n_rows(&self) -> usize {
        self.results.index.rows
    }

    /// The number of chunks: the history records.
    pub fn n_chunks(&self) -> usize {
        self.results.index.histories.len()
    }

    /// Chunk `index`, counted from 0 in file order; None past the last chunk.
    pub fn chunk(&self, index: usize) -> Option<HistoryChunk<'a>> {
        let entry = self.results.index.histories.get(index)?;
        let record = self.results.container.record(entry.record)?;
        Some(HistoryChunk {
            operation: entry.operation,
            n_tools: entry.tools,
            time: record.array(0)?,
            time_step: record.array(1)?,
            kinetic_energy: record.array(2)?,
            internal_energy: record.array(3)?,
            hourglass_energy: record.array(4)?,
            contact_energy: record.array(5)?,
            tool_work: record.array(6)?,
            external_work: record.array(7)?,
            balance_error: record.array(8)?,
            tool_forces: record.items(9)?,
            tool_strokes: record.array(10)?,
        })
    }

    /// Every chunk, in file order.
    pub fn chunks(&self) -> impl ExactSizeIterator<Item = HistoryChunk<'a>> + use<'a> {
        let history = *self;
        // The reader checked every chunk when it opened the file, so the default never shows.
        (0..self.n_chunks()).map(move |index| history.chunk(index).unwrap_or_default())
    }
}

// ------------------------------------------------------------------------------------------
// The index, and the content rules it checks

/// What a known array of a record must be: its name, its element type and its columns.
struct Spec {
    name: &'static str,
    dtype: DType,
    columns: u32,
}

const fn spec(name: &'static str, dtype: DType, columns: u32) -> Spec {
    Spec {
        name,
        dtype,
        columns,
    }
}

const OPERATION_ARRAYS: [Spec; 7] = [
    spec("kind", DType::U32, 1),
    spec("name bytes", DType::U8, 1),
    spec("name offsets", DType::U32, 1),
    spec("vertices", DType::F32, 3),
    spec("vertex offsets", DType::U32, 1),
    spec("triangles", DType::U32, 3),
    spec("triangle offsets", DType::U32, 1),
];

const MESH_ARRAYS: [Spec; 4] = [
    spec("integration points", DType::U32, 1),
    spec("node coordinates", DType::F32, 3),
    spec("elements", DType::U32, 4),
    spec("initial thickness", DType::F32, 1),
];

const STATE_ARRAYS: [Spec; 7] = [
    spec("time", DType::F64, 1),
    spec("node coordinates", DType::F32, 3),
    spec("thickness", DType::F32, 1),
    spec("in-plane stress", DType::F32, 3),
    spec("plastic strain", DType::F32, 1),
    spec("transverse shear", DType::F32, 2),
    spec("tool positions", DType::F32, 3),
];

const HISTORY_ARRAYS: [Spec; 11] = [
    spec("time", DType::F64, 1),
    spec("time step", DType::F32, 1),
    spec("kinetic energy", DType::F32, 1),
    spec("internal energy", DType::F32, 1),
    spec("hourglass energy", DType::F32, 1),
    spec("contact energy", DType::F32, 1),
    spec("tool work", DType::F32, 1),
    spec("external work", DType::F32, 1),
    spec("balance error", DType::F32, 1),
    spec("tool forces", DType::F32, 3),
    spec("tool strokes", DType::F32, 1),
];

/// Checks that a record of `kind` has its known arrays, each with its element type and
/// columns, and returns their numbers of rows. Arrays after them are left alone: a later
/// writer may append arrays to a record (`docs/formats/results.md`, "Changes").
fn shapes<const N: usize>(
    record: &RecordView<'_>,
    kind: &str,
    arrays: &[Spec; N],
) -> Result<[usize; N], String> {
    let mut rows = [0; N];
    for (index, spec) in arrays.iter().enumerate() {
        let Some(info) = record.info(index) else {
            return Err(format!(
                "it has {} arrays, where a {kind} record has {N}: array {index} ({}) is missing",
                record.n_arrays(),
                spec.name
            ));
        };
        if info.dtype != spec.dtype || info.columns != spec.columns {
            return Err(format!(
                "array {index} ({}) holds {} values, {} per row, where a {kind} record holds {} \
                 values, {} per row",
                spec.name, info.dtype, info.columns, spec.dtype, spec.columns
            ));
        }
        rows[index] = usize::try_from(info.rows)
            .map_err(|_| format!("array {index} ({}) is too large", spec.name))?;
    }
    Ok(rows)
}

/// Checks that CSR offsets start at 0, never fall, and end at `total`.
fn check_offsets(offsets: &[u32], total: usize, what: &str, of: &str) -> Result<(), String> {
    let rise = offsets.first() == Some(&0)
        && offsets.windows(2).all(|pair| pair[0] <= pair[1])
        && offsets.last().map(|&last| last as usize) == Some(total);
    if rise {
        Ok(())
    } else {
        Err(format!(
            "its {what} offsets do not rise from 0 to {total}, its number of {of}"
        ))
    }
}

/// Where each operation, mesh epoch, state and history record is among the container's
/// records, with the sizes that the checks of the records after it need.
#[derive(Debug, Default)]
struct Index {
    operations: Vec<OperationEntry>,
    epochs: Vec<EpochEntry>,
    states: Vec<StateEntry>,
    histories: Vec<HistoryEntry>,
    /// The rows of all history records.
    rows: usize,
    /// The current operation's latest epoch; None until the operation has a mesh.
    current_epoch: Option<usize>,
}

#[derive(Clone, Copy, Debug)]
struct OperationEntry {
    record: usize,
    tools: usize,
}

#[derive(Clone, Copy, Debug)]
struct EpochEntry {
    record: usize,
    operation: usize,
    nodes: usize,
    elements: usize,
    /// Elements × integration points.
    points: usize,
}

#[derive(Clone, Copy, Debug)]
struct StateEntry {
    record: usize,
    epoch: usize,
}

#[derive(Clone, Copy, Debug)]
struct HistoryEntry {
    record: usize,
    operation: usize,
    tools: usize,
}

impl Index {
    /// Indexes the container's records in file order, and stops at the first record that
    /// breaks the content rules: returns its offset and what is wrong with it.
    fn build(container: &Container) -> (Self, Option<(u64, String)>) {
        let mut index = Self::default();
        for (position, record) in container.records().enumerate() {
            let (kind, checked) = match record.tag() {
                tag::OPERATION => ("operation", index.add_operation(position, &record)),
                tag::MESH => ("mesh", index.add_mesh(position, &record)),
                tag::STATE => ("state", index.add_state(position, &record)),
                tag::HISTORY => ("history", index.add_history(position, &record)),
                // A record of other content: a results reader skips it
                // (`docs/formats/results.md`, "Changes").
                _ => continue,
            };
            if let Err(detail) = checked {
                let cause = format!("the {kind} record does not fit the file: {detail}");
                return (index, Some((record.offset(), cause)));
            }
        }
        (index, None)
    }

    fn add_operation(&mut self, record: usize, view: &RecordView<'_>) -> Result<(), String> {
        let arrays = &OPERATION_ARRAYS;
        let rows = shapes(view, "operation", arrays)?;
        if rows[0] != 1 {
            return Err(format!(
                "array 0 (kind) has {} rows, but an operation has 1 kind",
                rows[0]
            ));
        }
        let Some(tools) = rows[2].checked_sub(1) else {
            return Err(
                "array 2 (name offsets) has 0 rows, but it has one row more than there are tools"
                    .into(),
            );
        };
        for index in [4, 6] {
            if rows[index] != rows[2] {
                return Err(format!(
                    "array {index} ({}) has {} rows, but array 2 (name offsets) has {}",
                    arrays[index].name, rows[index], rows[2]
                ));
            }
        }
        let operation = OperationView::of(self.operations.len(), view)
            .ok_or_else(|| "its arrays cannot be viewed in place".to_owned())?;
        check_offsets(
            operation.name_offsets,
            operation.names.len(),
            "name",
            "name bytes",
        )?;
        check_offsets(
            operation.vertex_offsets,
            operation.vertices.len(),
            "vertex",
            "vertices",
        )?;
        check_offsets(
            operation.triangle_offsets,
            operation.triangles.len(),
            "triangle",
            "triangles",
        )?;
        for k in 0..tools {
            let tool = || format!("tool {k} cannot be read");
            let name = run(operation.name_offsets, k)
                .and_then(|range| operation.names.get(range))
                .ok_or_else(tool)?;
            let name = std::str::from_utf8(name)
                .map_err(|_| format!("the name of tool {k} is not valid UTF-8"))?;
            let n_vertices = run(operation.vertex_offsets, k).ok_or_else(tool)?.len();
            let triangles = run(operation.triangle_offsets, k)
                .and_then(|range| operation.triangles.get(range))
                .ok_or_else(tool)?;
            for (t, triangle) in triangles.iter().enumerate() {
                if let Some(vertex) = triangle.iter().find(|&&v| v as usize >= n_vertices) {
                    return Err(format!(
                        "triangle {t} of tool {k} (\"{name}\") refers to vertex {vertex}, but \
                         the tool has {n_vertices} vertices"
                    ));
                }
            }
        }
        self.operations.push(OperationEntry { record, tools });
        self.current_epoch = None;
        Ok(())
    }

    fn add_mesh(&mut self, record: usize, view: &RecordView<'_>) -> Result<(), String> {
        let Some(operation) = self.operations.len().checked_sub(1) else {
            return Err("it comes before any operation".into());
        };
        let rows = shapes(view, "mesh", &MESH_ARRAYS)?;
        if rows[0] != 1 {
            return Err(format!(
                "array 0 (integration points) has {} rows, but a mesh has 1 number of \
                 integration points",
                rows[0]
            ));
        }
        let unviewable = || "its arrays cannot be viewed in place".to_owned();
        let points_per_element = *view
            .array::<u32>(0)
            .and_then(<[u32]>::first)
            .ok_or_else(unviewable)?;
        if points_per_element == 0 {
            return Err(
                "it has 0 integration points through the thickness; a shell has at least 1".into(),
            );
        }
        let (nodes, elements) = (rows[1], rows[2]);
        if rows[3] != elements {
            return Err(format!(
                "array 3 (initial thickness) has {} rows, but the mesh has {elements} elements",
                rows[3]
            ));
        }
        let element_nodes = view.items::<u32, 4>(2).ok_or_else(unviewable)?;
        let outside = element_nodes.iter().enumerate().find_map(|(e, element)| {
            let node = element.iter().find(|&&n| n as usize >= nodes)?;
            Some((e, *node))
        });
        if let Some((element, node)) = outside {
            return Err(format!(
                "element {element} refers to node {node}, but the mesh has {nodes} nodes"
            ));
        }
        let points = elements
            .checked_mul(points_per_element as usize)
            .ok_or_else(|| "it has too many integration points".to_owned())?;
        self.epochs.push(EpochEntry {
            record,
            operation,
            nodes,
            elements,
            points,
        });
        self.current_epoch = Some(self.epochs.len() - 1);
        Ok(())
    }

    fn add_state(&mut self, record: usize, view: &RecordView<'_>) -> Result<(), String> {
        let Some((epoch, mesh)) = self
            .current_epoch
            .and_then(|epoch| Some((epoch, *self.epochs.get(epoch)?)))
        else {
            return Err("it comes before the operation's first mesh".into());
        };
        let tools = self
            .operations
            .get(mesh.operation)
            .map_or(0, |operation| operation.tools);
        let arrays = &STATE_ARRAYS;
        let rows = shapes(view, "state", arrays)?;
        let expected = [
            (1, "a state has", "time"),
            (mesh.nodes, "the mesh has", "nodes"),
            (mesh.elements, "the mesh has", "elements"),
            (mesh.points, "the mesh has", "integration points"),
            (mesh.points, "the mesh has", "integration points"),
            (mesh.elements, "the mesh has", "elements"),
            (tools, "the operation has", "tools"),
        ];
        for (index, (n, owner, of)) in expected.into_iter().enumerate() {
            if rows[index] != n {
                return Err(format!(
                    "array {index} ({}) has {} rows, but {owner} {n} {of}",
                    arrays[index].name, rows[index]
                ));
            }
        }
        self.states.push(StateEntry { record, epoch });
        Ok(())
    }

    fn add_history(&mut self, record: usize, view: &RecordView<'_>) -> Result<(), String> {
        let Some((operation, tools)) = self
            .operations
            .last()
            .map(|entry| (self.operations.len() - 1, entry.tools))
        else {
            return Err("it comes before any operation".into());
        };
        let arrays = &HISTORY_ARRAYS;
        let rows = shapes(view, "history", arrays)?;
        let n = rows[0];
        for index in 1..=8 {
            if rows[index] != n {
                return Err(format!(
                    "array {index} ({}) has {} rows, but array 0 (time) has {n}",
                    arrays[index].name, rows[index]
                ));
            }
        }
        let entries = n
            .checked_mul(tools)
            .ok_or_else(|| "it has too many rows".to_owned())?;
        for index in [9, 10] {
            if rows[index] != entries {
                return Err(format!(
                    "array {index} ({}) has {} rows, but {n} rows of {tools} tools need {entries}",
                    arrays[index].name, rows[index]
                ));
            }
        }
        self.histories.push(HistoryEntry {
            record,
            operation,
            tools,
        });
        self.rows += n;
        Ok(())
    }
}
