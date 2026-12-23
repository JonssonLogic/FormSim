//! The writer: records go through a bounded queue to a background thread, which encodes them
//! and appends them to the file (ARCHITECTURE.md, "Threads and determinism").

use std::fmt;
use std::fs::File;
use std::io::{self, Write};
use std::mem;
use std::path::{Path, PathBuf};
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
/// The thread keeps its first I/O error and stops. A later call returns that error, and so do
/// every call after it and [`finish`](Self::finish); calls made before the thread stopped may
/// have returned Ok for records that it then did not write. Records written before the error
/// stay readable.
///
/// [`finish`](Self::finish) writes the queued records and the END record, which marks the
/// file as closed, and syncs a file that [`create`](Self::create) made. A writer dropped
/// without `finish()` (because the run failed, returned early or panicked) still writes every
/// record it was given, but no END record, so readers report that the file was not finished
/// ([`FileEnd::Cut`](crate::FileEnd::Cut)); the drop logs a warning, or the writer's error,
/// through `tracing`, and never panics (R-EXP-03).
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
    /// first. After the END record, [`finish`](Self::finish) syncs the file to the disk, once,
    /// so that an error that the operating system reports only then (a network drive, a
    /// quota) comes back from `finish()`, as [`ResultsError::Sync`], and is not lost when the
    /// file is closed.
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
        Self::start(
            Destination::file(file, path),
            header,
            DEFAULT_QUEUE_CAPACITY,
        )
    }

    /// Starts a writer whose thread writes the file into `sink`, for example a buffer in a
    /// test. At most `queue_capacity` records wait in the queue; with 0, every call waits until
    /// the thread takes its record.
    ///
    /// The thread writes each record with one `write_all` and then flushes `sink`, so a record
    /// leaves the process as soon as it is written. It does not sync `sink` after the END
    /// record, as it does for a file of [`create`](Self::create), and its errors name no path.
    ///
    /// A sink that a reader may map while the run goes on must be a new file that is only
    /// appended to, as [`create`](Self::create) makes it: the reader's memory map relies on
    /// written bytes never changing.
    ///
    /// # Errors
    ///
    /// [`ResultsError::Thread`] if the thread cannot be started.
    pub fn from_writer<W: Write + Send + 'static>(
        sink: W,
        header: Header,
        queue_capacity: usize,
    ) -> Result<Self, ResultsError> {
        Self::start(Destination::sink(sink), header, queue_capacity)
    }

    /// Starts the writer's thread, which writes into `destination`, with a queue of
    /// `queue_capacity` records.
    fn start<W: Write + Send + 'static>(
        destination: Destination<W>,
        header: Header,
        queue_capacity: usize,
    ) -> Result<Self, ResultsError> {
        let (queue, records) = mpsc::sync_channel(queue_capacity);
        let thread = thread::Builder::new()
            .name("formsim-results-writer".into())
            .spawn(move || destination.write_file(header, &records))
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
    /// as closed, syncs a file that [`create`](Self::create) made, and stops the thread.
    ///
    /// # Errors
    ///
    /// The writer's first error ([`ResultsError::Write`], or [`ResultsError::WriterPanicked`]
    /// after a bug): the records written before it stay readable, but the file has no END
    /// record. Or [`ResultsError::Sync`]: every record and the END record were written, but
    /// the operating system could not confirm that the file reached the disk.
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

/// Where the writer's thread writes: the sink and, for the file of `create()`, its path and its
/// sync.
struct Destination<W> {
    sink: W,
    /// The file that `create()` made; None for a sink of `from_writer()`, which the errors do
    /// not name and which is not synced.
    created: Option<Created<W>>,
    /// The bytes written so far: the file header and the records written completely.
    written: u64,
}

/// The file that `create()` made: its path and its sync. Only this file is synced, so the
/// error of a failed sync always has a path to name.
struct Created<W> {
    /// The path, which the errors name.
    path: PathBuf,
    /// Runs once, after the END record: `File::sync_all`, which waits until the file is on the
    /// disk, so that an error that the operating system reports only then (a network drive, a
    /// quota), and that closing the file would drop, comes back from `finish()`.
    sync: fn(&W) -> io::Result<()>,
}

impl Destination<File> {
    /// The destination of `create()`: `file`, which `create()` made at `path`. The errors name
    /// `path`, and the file is synced after the END record.
    fn file(file: File, path: &Path) -> Self {
        Self {
            sink: file,
            created: Some(Created {
                path: path.to_path_buf(),
                sync: File::sync_all,
            }),
            written: 0,
        }
    }
}

impl<W: Write> Destination<W> {
    /// The destination of `from_writer()`: `sink`, which the errors do not name and which is
    /// not synced.
    fn sink(sink: W) -> Self {
        Self {
            sink,
            created: None,
            written: 0,
        }
    }

    /// The writer's thread: writes the file header, then each record as it arrives, until the
    /// END record (after which it syncs the file of `create()`) or until the queue closes.
    /// Returns the length of the file, or the first error.
    fn write_file(
        mut self,
        header: Header,
        records: &Receiver<Content>,
    ) -> Result<u64, ResultsError> {
        self.append(&header.to_bytes())?;
        let mut buf = Vec::new();
        for content in records {
            content.encode(&mut buf);
            self.append(&buf)?;
            if matches!(content, Content::End) {
                self.sync()?;
                break;
            }
        }
        Ok(self.written)
    }

    /// Appends `bytes` (the file header or one whole record) and flushes, and counts them once
    /// all of them are written.
    fn append(&mut self, bytes: &[u8]) -> Result<(), ResultsError> {
        self.sink
            .write_all(bytes)
            .and_then(|()| self.sink.flush())
            .map_err(|source| ResultsError::Write {
                path: self.created.as_ref().map(|created| created.path.clone()),
                written: self.written,
                source: Arc::new(source),
            })?;
        self.written += bytes.len() as u64;
        Ok(())
    }

    /// Syncs the file of `create()`, after its END record; a sink of `from_writer()` is not
    /// synced.
    fn sync(&self) -> Result<(), ResultsError> {
        let Some(created) = &self.created else {
            return Ok(());
        };
        (created.sync)(&self.sink).map_err(|source| ResultsError::Sync {
            path: created.path.clone(),
            source: Arc::new(source),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::process;
    use std::sync::{Mutex, PoisonError};
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    /// A sink that keeps its bytes and the file length at each sync.
    #[derive(Clone, Default)]
    struct Recorded {
        bytes: Arc<Mutex<Vec<u8>>>,
        syncs: Arc<Mutex<Vec<usize>>>,
    }

    impl Recorded {
        fn syncs(&self) -> Vec<usize> {
            self.syncs
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone()
        }

        /// Records the length of the file at the sync.
        fn sync(&self) -> io::Result<()> {
            let len = self
                .bytes
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .len();
            self.syncs
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(len);
            Ok(())
        }
    }

    impl Write for Recorded {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            let mut bytes = self.bytes.lock().unwrap_or_else(PoisonError::into_inner);
            bytes.extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// A destination as `create()` makes one, at run.fsres, but with `sink` and `sync`.
    fn created(sink: &Recorded, sync: fn(&Recorded) -> io::Result<()>) -> Destination<Recorded> {
        Destination {
            sink: sink.clone(),
            created: Some(Created {
                path: PathBuf::from("run.fsres"),
                sync,
            }),
            written: 0,
        }
    }

    /// A destination as `create()` makes one, whose sync records the length of the file.
    fn recorded(sink: &Recorded) -> Destination<Recorded> {
        created(sink, Recorded::sync)
    }

    /// The header (24 bytes) and the END record (24 bytes) of a file without other records.
    const EMPTY_FILE: usize = 48;

    /// An empty file in the system's temporary folder, removed on drop.
    struct TempFile(PathBuf);

    impl TempFile {
        /// A new file, with a name that no other test run uses.
        fn new() -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |time| time.as_nanos());
            let name = format!("formsim-results-unit-{}-{nanos}.fsres", process::id());
            let path = std::env::temp_dir().join(name);
            File::create_new(&path).expect("the temporary file can be created");
            Self(path)
        }
    }

    impl Drop for TempFile {
        fn drop(&mut self) {
            // A file that cannot be removed stays in the temporary folder.
            drop(fs::remove_file(&self.0));
        }
    }

    #[test]
    fn the_destination_of_create_has_a_sync_and_names_the_file_in_its_errors() {
        // That the sync runs is checked through create() in tests/writer.rs, on Windows.
        let file = TempFile::new();
        let destination = Destination::file(
            File::open(&file.0).expect("the file opens for reading"),
            &file.0,
        );
        let created = destination
            .created
            .as_ref()
            .expect("the file of create() has a path and a sync");
        assert_eq!(created.path, file.0);

        // The handle is read-only, so the header cannot be written, and the error names the
        // file.
        let writer = ResultsWriter::start(destination, Header::RESULTS, 1).expect("it starts");
        let error = writer
            .finish()
            .expect_err("a read-only handle takes no header");
        assert!(
            matches!(
                &error,
                ResultsError::Write { path: Some(path), written: 0, .. } if *path == file.0
            ),
            "{error:?}"
        );
    }

    #[test]
    fn finish_syncs_the_file_once_after_the_end_record() {
        let sink = Recorded::default();
        let writer = ResultsWriter::start(recorded(&sink), Header::RESULTS, 1).expect("it starts");
        let summary = writer.finish().expect("the writer finishes");
        assert_eq!(summary.bytes, EMPTY_FILE as u64);
        assert_eq!(sink.syncs(), [EMPTY_FILE], "one sync, after the END record");
    }

    #[test]
    fn a_dropped_writer_writes_no_end_record_and_does_not_sync() {
        let sink = Recorded::default();
        let writer = ResultsWriter::start(recorded(&sink), Header::RESULTS, 1).expect("it starts");
        drop(writer);
        assert_eq!(sink.bytes.lock().map(|bytes| bytes.len()).ok(), Some(24));
        assert_eq!(sink.syncs(), [] as [usize; 0]);
    }

    #[test]
    fn a_failed_sync_comes_back_from_finish_as_a_sync_error_that_names_the_file() {
        let sink = Recorded::default();
        let destination = created(&sink, |_| {
            Err(io::Error::other("the network drive went away"))
        });
        let writer = ResultsWriter::start(destination, Header::RESULTS, 1).expect("it starts");
        let error = writer
            .finish()
            .expect_err("finish() reports the failed sync");
        assert_eq!(
            sink.bytes.lock().map(|bytes| bytes.len()).ok(),
            Some(EMPTY_FILE),
            "the header and the END record were written before the sync"
        );
        let ResultsError::Sync { path, source } = &error else {
            panic!("expected a sync error, got {error:?}");
        };
        assert_eq!(path, Path::new("run.fsres"));
        assert_eq!(source.to_string(), "the network drive went away");
        let message = error.to_string();
        assert!(
            message.starts_with(
                "the operating system could not confirm that run.fsres reached the disk: the \
                 network drive went away; every record and the END record were written"
            ),
            "{message}"
        );
        assert!(message.contains("open the file again"), "{message}");
    }
}
