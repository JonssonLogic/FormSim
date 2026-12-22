//! The writer: records go through a bounded queue to a background thread, which encodes them
//! and appends them to the file (ARCHITECTURE.md, "Threads and determinism").

use std::fmt;
use std::fs::File;
use std::io::{self, Write};
use std::mem;
use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::thread::{self, JoinHandle};

use crate::container::{Header, Record, tag};
use crate::content::{Content, HistoryRecord, Layout, MeshRecord, OperationRecord, StateRecord};
use crate::error::ResultsError;

/// The number of records that may wait in the queue of a writer made by
/// [`ResultsWriter::create`]: the time loop blocks only while this many records wait for the
/// disk.
pub const DEFAULT_QUEUE_CAPACITY: usize = 4;

/// What a writer wrote, from [`ResultsWriter::finish`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct WriteSummary {
    /// The records handed to the writer, all written; the END record is not counted.
    pub records: u64,
    /// The state records among them.
    pub states: u64,
    /// The rows of all history records.
    pub history_rows: u64,
    /// The length of the file, in bytes.
    pub bytes: u64,
}

/// Appends records to a container file on a background thread with a bounded queue.
///
/// Each `write_*` call checks the record against those accepted before (a state must fit the
/// current mesh, for example), refuses it with [`ResultsError::InvalidRecord`] if it does not
/// fit, and otherwise hands it to the writer's thread, which encodes it and appends it to the
/// file. A call blocks only while the queue holds its capacity of records, which happens when
/// the disk falls behind.
///
/// The thread keeps its first I/O error and stops: the next call returns that error, and so
/// does every later call and [`finish`](Self::finish). Records written before the error stay
/// readable.
///
/// [`finish`](Self::finish) writes the queued records and the END record, which marks the
/// file as closed. A writer dropped without `finish()` (because the run failed, returned
/// early or panicked) still writes every record it was given, but no END record, so readers
/// report that the file was not finished ([`FileEnd::Cut`](crate::FileEnd::Cut)); the drop
/// logs a warning, or the writer's error, through `tracing`, and never panics (R-EXP-03).
pub struct ResultsWriter {
    /// What the writer has accepted so far, to check the records that follow.
    layout: Layout,
    state: State,
    /// The records sent to the thread; `bytes` is filled in by `finish()`.
    summary: WriteSummary,
}

/// Whether the writer's thread runs.
enum State {
    /// The thread runs and takes records from the queue.
    Running(Worker),
    /// The thread stopped with this error, the first it met.
    Failed(ResultsError),
    /// `finish()` or the drop stopped the thread; no method call sees this state.
    Stopped,
}

/// The writer's thread and its queue.
struct Worker {
    queue: SyncSender<Content>,
    thread: JoinHandle<Result<u64, ResultsError>>,
}

impl Worker {
    /// Closes the queue and waits for the thread, which first writes the records that the
    /// queue still holds. Returns the length of the file, or the thread's first error.
    fn stop(self) -> Result<u64, ResultsError> {
        drop(self.queue);
        self.thread
            .join()
            .unwrap_or(Err(ResultsError::WriterPanicked))
    }
}

impl ResultsWriter {
    /// Creates the file at `path`, which must not exist, and starts the writer's thread, with
    /// a queue of [`DEFAULT_QUEUE_CAPACITY`] records. The thread writes the file header
    /// first.
    ///
    /// # Errors
    ///
    /// [`ResultsError::AlreadyExists`] if a file exists at `path` (it is left untouched);
    /// [`ResultsError::Create`] if the file cannot be created; [`ResultsError::Thread`] if the
    /// thread cannot be started.
    pub fn create(path: &Path, header: Header) -> Result<Self, ResultsError> {
        let file = File::create_new(path).map_err(|source| {
            if source.kind() == io::ErrorKind::AlreadyExists {
                ResultsError::AlreadyExists {
                    path: path.to_path_buf(),
                }
            } else {
                ResultsError::Create {
                    path: path.to_path_buf(),
                    source: Arc::new(source),
                }
            }
        })?;
        Self::from_writer(file, header, DEFAULT_QUEUE_CAPACITY)
    }

    /// Starts a writer whose thread writes the file into `sink`, for example a file opened
    /// some other way or a buffer in a test. At most `queue_capacity` records wait in the
    /// queue; with 0, every call waits until the thread takes its record.
    ///
    /// The thread writes each record with one `write_all` and then flushes `sink`, so a record
    /// leaves the process as soon as it is written.
    ///
    /// # Errors
    ///
    /// [`ResultsError::Thread`] if the thread cannot be started.
    pub fn from_writer<W: Write + Send + 'static>(
        sink: W,
        header: Header,
        queue_capacity: usize,
    ) -> Result<Self, ResultsError> {
        let (queue, records) = mpsc::sync_channel(queue_capacity);
        let thread = thread::Builder::new()
            .name("formsim-results-writer".into())
            .spawn(move || write_file(sink, header, &records))
            .map_err(|source| ResultsError::Thread {
                source: Arc::new(source),
            })?;
        Ok(Self {
            layout: Layout::default(),
            state: State::Running(Worker { queue, thread }),
            summary: WriteSummary::default(),
        })
    }

    /// Starts an operation: its kind and its tools' meshes. The states and history rows that
    /// follow belong to it, and its states need a mesh written after it.
    ///
    /// # Errors
    ///
    /// The writer's first error, or [`ResultsError::InvalidRecord`] if a triangle refers to a
    /// vertex that its tool does not have.
    pub fn write_operation(&mut self, operation: OperationRecord) -> Result<(), ResultsError> {
        self.check()?;
        self.layout.operation(&operation)?;
        self.send(Content::Operation(operation))
    }

    /// Starts a mesh epoch in the current operation: the mesh on which the states that follow
    /// are written.
    ///
    /// # Errors
    ///
    /// The writer's first error, or [`ResultsError::InvalidRecord`] if no operation was
    /// written before, or the mesh does not hold together (an element refers to a node that
    /// the mesh does not have, the thicknesses do not match the elements, or the number of
    /// integration points is 0).
    pub fn write_mesh(&mut self, mesh: MeshRecord) -> Result<(), ResultsError> {
        self.check()?;
        self.layout.mesh(&mesh)?;
        self.send(Content::Mesh(mesh))
    }

    /// Appends a state of the current mesh epoch.
    ///
    /// # Errors
    ///
    /// The writer's first error, or [`ResultsError::InvalidRecord`] if the current operation
    /// has no mesh yet, or an array of the state does not fit the mesh or the operation's
    /// tools.
    pub fn write_state(&mut self, state: StateRecord) -> Result<(), ResultsError> {
        self.check()?;
        self.layout.state(&state)?;
        self.send(Content::State(state))?;
        self.summary.states += 1;
        Ok(())
    }

    /// Appends rows of the current operation's histories.
    ///
    /// # Errors
    ///
    /// The writer's first error, or [`ResultsError::InvalidRecord`] if no operation was
    /// written before, or a column does not have one value per row (per row and tool for the
    /// tool columns).
    pub fn write_history(&mut self, rows: HistoryRecord) -> Result<(), ResultsError> {
        self.check()?;
        self.layout.history(&rows)?;
        let n_rows = rows.rows() as u64;
        self.send(Content::History(rows))?;
        self.summary.history_rows += n_rows;
        Ok(())
    }

    /// Appends a record of content that this crate does not define, such as the blank state
    /// of a `.fsstate` file (FS-244). A results reader skips records whose tag it does not
    /// know.
    ///
    /// # Errors
    ///
    /// The writer's first error, or [`ResultsError::InvalidRecord`] if the record takes one of
    /// the tags 0 to 5, which belong to this format's own records, or an array has 0 columns
    /// or a number of values that is not a whole number of rows.
    pub fn write_record(&mut self, record: Record) -> Result<(), ResultsError> {
        self.check()?;
        check_record(&record)?;
        self.send(Content::Other(record))
    }

    /// Writes the records that the queue still holds and the END record, which marks the file
    /// as closed, and stops the thread.
    ///
    /// # Errors
    ///
    /// The writer's first error: the records written before it stay readable, but the file
    /// has no END record.
    pub fn finish(mut self) -> Result<WriteSummary, ResultsError> {
        match mem::replace(&mut self.state, State::Stopped) {
            State::Running(worker) => {
                // The send fails only if the thread has stopped after an error, which stop()
                // then returns.
                let closed = worker.queue.send(Content::End).is_ok();
                let bytes = worker.stop()?;
                if !closed {
                    return Err(ResultsError::WriterPanicked);
                }
                Ok(WriteSummary {
                    bytes,
                    ..self.summary
                })
            }
            State::Failed(error) => Err(error),
            State::Stopped => Err(ResultsError::WriterPanicked),
        }
    }

    /// The writer's first error, if its thread has stopped with one.
    fn check(&self) -> Result<(), ResultsError> {
        match &self.state {
            State::Running(_) => Ok(()),
            State::Failed(error) => Err(error.clone()),
            State::Stopped => Err(ResultsError::WriterPanicked),
        }
    }

    /// Hands a checked record to the thread, and counts it.
    fn send(&mut self, content: Content) -> Result<(), ResultsError> {
        let State::Running(worker) = &self.state else {
            return self.check();
        };
        if worker.queue.send(content).is_ok() {
            self.summary.records += 1;
            return Ok(());
        }
        // The queue is closed: the thread has stopped, which it does only after an error.
        let error = match mem::replace(&mut self.state, State::Stopped) {
            State::Running(worker) => worker.stop().err(),
            State::Failed(error) => Some(error),
            State::Stopped => None,
        }
        .unwrap_or(ResultsError::WriterPanicked);
        self.state = State::Failed(error.clone());
        Err(error)
    }
}

impl Drop for ResultsWriter {
    /// Writes the records that the queue still holds, but no END record, stops the thread,
    /// and logs the outcome instead of returning it.
    fn drop(&mut self) {
        let State::Running(worker) = mem::replace(&mut self.state, State::Stopped) else {
            return;
        };
        match worker.stop() {
            Ok(bytes) => tracing::warn!(
                bytes,
                "the results writer was dropped without finish(): it wrote every record it was \
                 given, but not the END record, so the file reads as not finished"
            ),
            Err(error) => tracing::error!(
                %error,
                "the results writer was dropped without finish(), and writing failed"
            ),
        }
    }
}

impl fmt::Debug for ResultsWriter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let state = match &self.state {
            State::Running(_) => "running",
            State::Failed(_) => "failed",
            State::Stopped => "stopped",
        };
        f.debug_struct("ResultsWriter")
            .field("state", &state)
            .field("summary", &self.summary)
            .finish_non_exhaustive()
    }
}

/// Checks a record of other content: its tag is not one of this format's, and its arrays
/// have whole rows.
fn check_record(record: &Record) -> Result<(), ResultsError> {
    let invalid = |reason: String| ResultsError::InvalidRecord {
        record: "generic",
        reason,
    };
    if record.tag <= tag::HISTORY {
        return Err(invalid(format!(
            "tag {} belongs to this format's own records (tags 0 to {}), which have their own \
             methods; give the record a tag above {}",
            record.tag,
            tag::HISTORY,
            tag::HISTORY
        )));
    }
    for (index, array) in record.arrays.iter().enumerate() {
        let values = array.data.len();
        if array.columns == 0 {
            return Err(invalid(format!(
                "array {index} has 0 columns; an array has at least 1"
            )));
        }
        if !values.is_multiple_of(array.columns as usize) {
            return Err(invalid(format!(
                "array {index} has {values} values, which is not a whole number of rows of {} \
                 columns",
                array.columns
            )));
        }
    }
    Ok(())
}

/// The writer's thread: writes the file header, then each record as it arrives, until the
/// END record or until the queue closes. Returns the length of the file, or the first error.
fn write_file<W: Write>(
    mut sink: W,
    header: Header,
    records: &Receiver<Content>,
) -> Result<u64, ResultsError> {
    let mut written = 0;
    append(&mut sink, &header.to_bytes(), &mut written)?;
    let mut buf = Vec::new();
    for content in records {
        content.encode(&mut buf);
        append(&mut sink, &buf, &mut written)?;
        if matches!(content, Content::End) {
            break;
        }
    }
    Ok(written)
}

/// Appends `bytes` (the file header or one whole record) and flushes, and counts them once
/// all of them are written.
fn append(sink: &mut impl Write, bytes: &[u8], written: &mut u64) -> Result<(), ResultsError> {
    sink.write_all(bytes)
        .and_then(|()| sink.flush())
        .map_err(|source| ResultsError::Write {
            written: *written,
            source: Arc::new(source),
        })?;
    *written += bytes.len() as u64;
    Ok(())
}
