//! Results: a results file, memory-mapped (FS-102), and the derived thinning for the viewer.

use std::fmt;
use std::path::{Path, PathBuf};

use formsim_results::{
    FileEnd, HistoryView, MeshView, OperationView, StateView, element_areas, nodal_mean, thinning,
};

use crate::diagnostic::Diagnostic;
use crate::map;

/// A results file (`.fsres`, ADR-0010), memory-mapped: its states, meshes, operations and
/// histories, read in place.
///
/// The views borrow the file's bytes; see formsim-results for their layout. A file that a run
/// did not finish opens too, with the states written before its end; [`note`](Self::note)
/// says how it ends.
pub struct Results {
    inner: formsim_results::Results,
    path: PathBuf,
}

impl fmt::Debug for Results {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Results")
            .field("path", &self.path)
            .field("states", &self.inner.n_states())
            .field("end", self.inner.end())
            .finish_non_exhaustive()
    }
}

impl Results {
    /// Opens the results file at `path`, such as [`Run::forming_results`](crate::Run::forming_results).
    ///
    /// # Errors
    ///
    /// A diagnostic, in the file, if it cannot be opened or mapped, or is not a FormSim
    /// results file of a version this FormSim reads.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, Diagnostic> {
        let path = path.as_ref();
        let inner = formsim_results::Results::open(path)
            .map_err(|error| map::results_error(&error, Some(path)))?;
        Ok(Self {
            inner,
            path: path.to_path_buf(),
        })
    }

    /// The file's path.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The number of states.
    pub fn n_states(&self) -> usize {
        self.inner.n_states()
    }

    /// State `index`, counted from 0 in the order written, with the mesh it fits.
    pub fn state(&self, index: usize) -> Option<StateView<'_>> {
        self.inner.state(index)
    }

    /// The first mesh epoch's mesh, which the states of that epoch fit.
    pub fn mesh(&self) -> Option<MeshView<'_>> {
        self.inner.mesh()
    }

    /// The number of mesh epochs.
    pub fn n_epochs(&self) -> usize {
        self.inner.n_epochs()
    }

    /// Mesh epoch `index`, counted from 0.
    pub fn epoch(&self, index: usize) -> Option<MeshView<'_>> {
        self.inner.epoch(index)
    }

    /// The number of operations.
    pub fn n_operations(&self) -> usize {
        self.inner.n_operations()
    }

    /// Operation `index`, counted from 0, with its tools.
    pub fn operation(&self, index: usize) -> Option<OperationView<'_>> {
        self.inner.operation(index)
    }

    /// The history rows: time, time step, energies and the tools' strokes and forces.
    pub fn history(&self) -> HistoryView<'_> {
        self.inner.history()
    }

    /// How the file ends: closed by the run that wrote it, cut, or damaged.
    pub fn end(&self) -> &FileEnd {
        self.inner.end()
    }

    /// The bytes that were not read: for a closed file, those after its end record, which
    /// FormSim never writes; for a cut or damaged file, those from the record where reading
    /// stopped to the end of the file.
    pub fn ignored_bytes(&self) -> u64 {
        self.inner.ignored_bytes()
    }

    /// What the user should know about how the file ends: a warning for a file that its run
    /// did not finish, that is damaged, or that another program appended to; `None` for a
    /// file that its run closed.
    pub fn note(&self) -> Option<Diagnostic> {
        map::file_end(self.inner.end(), self.inner.ignored_bytes(), &self.path)
    }
}

/// The thinning at each node of a state, in %: 100 times the area-weighted mean of the
/// thinning (t0 − t)/t0 of the node's elements, weighted by their areas in the state, as
/// formsim-results' derived functions compute it (R-RES-03). Positive where the sheet got
/// thinner; NaN at a node that no element with an area names.
pub fn nodal_thinning_percent(state: &StateView<'_>) -> Vec<f32> {
    let mesh = &state.mesh;
    let n = mesh.elements.len();
    let mut element_thinning = vec![0.0; n];
    thinning(
        mesh.initial_thickness,
        state.thickness,
        &mut element_thinning,
    );
    let mut areas = vec![0.0; n];
    element_areas(state.nodes, mesh.elements, &mut areas);
    let mut nodal = vec![0.0; mesh.nodes.len()];
    nodal_mean(mesh.elements, &areas, &element_thinning, &mut nodal);
    for value in &mut nodal {
        *value *= 100.0;
    }
    nodal
}
