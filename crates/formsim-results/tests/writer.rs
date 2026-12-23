//! The writer's errors, its bounded queue and its drop (AC #7), and the records it refuses.

mod common;

use std::fmt::{self, Write as _};
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use common::{
    ELEMENTS, FailingSink, Gate, GateSink, KIND_RESULTS, N_NODES, NIP, RecoveringSink, SINK_FULL,
    SharedBuffer, file_bytes, file_with, fresh_path, reference_file, sample, sample_records,
    write_records,
};
use formsim_results::container::{Array, ArrayData, Record};
use formsim_results::{
    FileEnd, Header, HistoryRecord, MeshRecord, Results, ResultsError, ResultsWriter, StateRecord,
    ToolMesh,
};

/// Hands the sample's records to `writer`, keeping every error instead of stopping.
fn write_all_keeping_errors(writer: &mut ResultsWriter) -> Vec<ResultsError> {
    let sample = sample();
    let mut errors = Vec::new();
    let mut keep = |result: Result<(), ResultsError>| {
        if let Err(error) = result {
            errors.push(error);
        }
    };
    keep(writer.write_operation(sample.operation.clone()));
    keep(writer.write_mesh(sample.mesh.clone()));
    for (state, rows) in sample.states.into_iter().zip(sample.history) {
        keep(writer.write_state(state));
        keep(writer.write_history(rows));
    }
    errors
}

/// The bytes the writer wrote before it failed, and the sink's error inside.
fn written_and_kind(error: &ResultsError) -> (u64, io::ErrorKind, String) {
    let ResultsError::Write {
        written, source, ..
    } = error
    else {
        panic!("expected a write error, got {error:?}");
    };
    (*written, source.kind(), source.to_string())
}

#[test]
fn a_write_error_gives_the_advice_that_fits_its_cause() {
    // Words that only one advice has, one for each advice: no space, a file too large for the
    // file system, no right to write, a lost connection, and the general advice.
    let advice = [
        "free space",
        "FAT32",
        "may write",
        "still connected",
        "that holds the file",
    ];
    // The cause, and the words of the advice that fits it.
    let cases = [
        (io::ErrorKind::StorageFull, "free space"),
        (io::ErrorKind::QuotaExceeded, "free space"),
        (io::ErrorKind::FileTooLarge, "FAT32"),
        (io::ErrorKind::PermissionDenied, "may write"),
        (io::ErrorKind::ReadOnlyFilesystem, "may write"),
        (io::ErrorKind::NetworkDown, "still connected"),
        (io::ErrorKind::NotFound, "still connected"),
        (io::ErrorKind::Other, "that holds the file"),
    ];
    for (kind, fits) in cases {
        let sink = FailingSink::with_kind(0, kind);
        let writer = ResultsWriter::from_writer(sink, Header::RESULTS, 1).expect("it starts");
        let error = writer.finish().expect_err("the header cannot be written");
        assert_eq!(written_and_kind(&error).1, kind);
        let message = error.to_string();
        // The message holds the advice that fits, and no other.
        for words in advice {
            assert_eq!(
                message.contains(words),
                words == fits,
                "{kind:?}, {words:?}: {message}"
            );
        }
        // A destination of from_writer() has no path: the message says "the file".
        assert!(
            message.starts_with("writing the file failed after 0 bytes"),
            "{message}"
        );
    }
}

#[test]
fn the_first_error_of_the_destination_reaches_the_caller_wherever_it_fails() {
    let full = reference_file(&sample());
    // Record boundaries, from the start of the file: where the writer's writes begin.
    let boundaries: Vec<usize> = std::iter::once(0)
        .chain(common::parse_file(&full).iter().map(|record| record.offset))
        .collect();
    for limit in 0..=full.len() {
        let sink = FailingSink::new(limit);
        let mut writer =
            ResultsWriter::from_writer(sink.clone(), Header::RESULTS, 2).expect("it starts");
        let errors = write_all_keeping_errors(&mut writer);
        let finished = writer.finish();
        assert_eq!(
            sink.buffer.bytes(),
            full[..limit],
            "the destination that fails after {limit} bytes holds the file's first bytes"
        );
        if limit == full.len() {
            assert!(errors.is_empty(), "no error with room for the whole file");
            let summary = finished.expect("the whole file fits");
            assert_eq!(summary.bytes, full.len() as u64);
            continue;
        }
        let error = finished.expect_err("finish() reports the destination's error");
        let (written, kind, text) = written_and_kind(&error);
        assert_eq!(kind, io::ErrorKind::StorageFull, "limit {limit}");
        assert_eq!(text, SINK_FULL, "limit {limit}");
        // The bytes of complete records before the failure: the last boundary within the limit.
        let complete = boundaries
            .iter()
            .rev()
            .find(|&&b| b <= limit && b < full.len());
        assert_eq!(
            written,
            *complete.expect("0 is a boundary") as u64,
            "limit {limit}"
        );
        // An error that a write call returned before is the same first error, never another.
        for earlier in &errors {
            assert_eq!(
                written_and_kind(earlier),
                (written, kind, text.clone()),
                "limit {limit}"
            );
        }
    }
}

#[test]
fn the_thread_stops_at_its_first_error_and_writes_nothing_after_it() {
    let full = reference_file(&sample());
    let records = common::parse_file(&full);
    // Inside the header, and at the start, inside the record header and inside the payload of
    // every record, the END record included.
    let mut limits = vec![0, 10];
    for record in &records {
        limits.extend([record.offset, record.offset + 7, record.offset + 20]);
    }
    for limit in limits {
        let sink = RecoveringSink::new(limit);
        let mut writer =
            ResultsWriter::from_writer(sink.clone(), Header::RESULTS, 2).expect("it starts");
        let errors = write_all_keeping_errors(&mut writer);
        let error = writer
            .finish()
            .expect_err("finish() reports the destination's error");
        assert_eq!(
            written_and_kind(&error).2,
            "failure 1",
            "limit {limit}: the first error, not a later one"
        );
        for earlier in &errors {
            assert_eq!(written_and_kind(earlier).2, "failure 1", "limit {limit}");
        }
        assert_eq!(
            sink.failures(),
            1,
            "limit {limit}: the thread wrote nothing more after its first error"
        );
        assert!(
            sink.buffer.bytes() == full[..limit],
            "limit {limit}: the destination holds the file's first {limit} bytes and nothing \
             after them"
        );
    }
}

#[test]
fn a_failed_writer_returns_its_first_error_from_every_later_call_and_from_finish() {
    // The destination fails at once, while the writer's thread writes the header; the thread
    // stops, and the next write that finds it gone returns the error.
    let mut writer =
        ResultsWriter::from_writer(FailingSink::new(0), Header::RESULTS, 1).expect("it starts");
    if let Err(error) = writer.write_operation(sample().operation) {
        assert!(
            matches!(error, ResultsError::Write { written: 0, .. }),
            "{error:?}"
        );
    }
    let deadline = Instant::now() + Duration::from_secs(10);
    let first = loop {
        match writer.write_history(HistoryRecord::default()) {
            Err(error) => break error,
            Ok(()) => assert!(
                Instant::now() < deadline,
                "the writer's error never came back"
            ),
        }
    };
    assert!(
        matches!(first, ResultsError::Write { written: 0, .. }),
        "{first:?}"
    );
    for _ in 0..3 {
        let again = writer
            .write_history(HistoryRecord::default())
            .expect_err("every later call returns the error");
        assert_eq!(again.to_string(), first.to_string());
    }
    let error = writer.finish().expect_err("finish returns the error too");
    assert_eq!(error.to_string(), first.to_string());
}

/// Waits until `count` reaches `value`, for at most 10 s.
fn wait_for(count: &AtomicUsize, value: usize) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while count.load(Ordering::SeqCst) < value {
        assert!(
            Instant::now() < deadline,
            "{} calls returned, not {value}",
            count.load(Ordering::SeqCst)
        );
        thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn the_producer_blocks_once_the_queue_holds_its_capacity() {
    const CAPACITY: usize = 3;
    let sink = GateSink::<SharedBuffer>::default();
    let mut writer =
        ResultsWriter::from_writer(sink.clone(), Header::RESULTS, CAPACITY).expect("it starts");
    let returned = Arc::new(AtomicUsize::new(0));
    let producer = {
        let returned = Arc::clone(&returned);
        thread::spawn(move || {
            let sample = sample();
            let call = |result: Result<(), ResultsError>| {
                result.expect("the records are accepted");
                returned.fetch_add(1, Ordering::SeqCst);
            };
            call(writer.write_operation(sample.operation.clone()));
            call(writer.write_mesh(sample.mesh.clone()));
            for (state, rows) in sample.states.into_iter().zip(sample.history) {
                call(writer.write_state(state));
                call(writer.write_history(rows));
            }
            writer
        })
    };
    // The writer's thread waits at the gate with the file header, so it takes no record from
    // the queue: exactly CAPACITY calls return, and the next one blocks.
    wait_for(&returned, CAPACITY);
    thread::sleep(Duration::from_millis(300));
    assert_eq!(
        returned.load(Ordering::SeqCst),
        CAPACITY,
        "the producer did not block"
    );
    assert!(!producer.is_finished());

    sink.gate.open();
    let writer = producer.join().expect("the producer does not panic");
    assert_eq!(returned.load(Ordering::SeqCst), 12);
    writer.finish().expect("the writer finishes");
    assert!(
        sink.inner.bytes() == reference_file(&sample()),
        "every record written in order"
    );
}

/// A subscriber that keeps the level and the fields of every event.
#[derive(Clone, Default)]
struct Capture(Arc<Mutex<Vec<(tracing::Level, String)>>>);

impl Capture {
    fn events(&self) -> Vec<(tracing::Level, String)> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

struct Fields(String);

impl tracing::field::Visit for Fields {
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn fmt::Debug) {
        write!(self.0, "{}={value:?} ", field.name()).expect("a String takes any text");
    }
}

impl tracing::Subscriber for Capture {
    fn enabled(&self, _: &tracing::Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, _: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        tracing::span::Id::from_u64(1)
    }

    fn record(&self, _: &tracing::span::Id, _: &tracing::span::Record<'_>) {}

    fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}

    fn event(&self, event: &tracing::Event<'_>) {
        let mut fields = Fields(String::new());
        event.record(&mut fields);
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((*event.metadata().level(), fields.0));
    }

    fn enter(&self, _: &tracing::span::Id) {}

    fn exit(&self, _: &tracing::span::Id) {}
}

#[test]
fn a_writer_dropped_without_finish_writes_every_queued_record() {
    let sink = GateSink::<SharedBuffer>::default();
    let mut writer =
        ResultsWriter::from_writer(sink.clone(), Header::RESULTS, 16).expect("it starts");
    // The thread waits at the gate with the header, so all 12 records wait in the queue.
    write_records(&mut writer, &sample());
    let capture = Capture::default();
    let dropper = {
        let capture = capture.clone();
        thread::spawn(move || tracing::subscriber::with_default(capture, || drop(writer)))
    };
    thread::sleep(Duration::from_millis(200));
    assert!(
        !dropper.is_finished(),
        "the drop waits for the queued records"
    );
    sink.gate.open();
    dropper.join().expect("dropping the writer does not panic");

    // Every record, but no END record: only finish() closes the file, so a reader sees that
    // the run did not finish, and still reads every record.
    let bytes = sink.inner.bytes();
    let unclosed = file_bytes(KIND_RESULTS, &sample_records(&sample()), false);
    assert!(
        bytes == unclosed,
        "the dropped writer wrote every record and no END record"
    );
    let path = file_with("dropped.fsres", &bytes);
    let results = Results::open(&path).expect("the file opens");
    assert_eq!(results.end(), &FileEnd::Cut);
    assert_eq!(results.ignored_bytes(), 0);
    assert_eq!(results.n_states(), 5);
    assert_eq!(results.history().n_rows(), 100);
    // A drop without finish() is worth a warning in the log, but it is no error.
    let events = capture.events();
    assert!(
        events
            .iter()
            .any(|(level, _)| *level == tracing::Level::WARN),
        "{events:?}"
    );
    assert!(
        events
            .iter()
            .all(|(level, _)| *level != tracing::Level::ERROR),
        "{events:?}"
    );
}

#[test]
fn a_dropped_writer_whose_destination_fails_logs_the_error_and_does_not_panic() {
    // The destination waits at its gate and then fails after 100 bytes, so every record is
    // queued before the thread fails, and the failure reaches only the drop.
    let sink = GateSink {
        gate: Gate::default(),
        inner: FailingSink::new(100),
    };
    let mut writer =
        ResultsWriter::from_writer(sink.clone(), Header::RESULTS, 16).expect("it starts");
    write_records(&mut writer, &sample());
    let capture = Capture::default();
    let dropper = {
        let capture = capture.clone();
        thread::spawn(move || tracing::subscriber::with_default(capture, || drop(writer)))
    };
    sink.gate.open();
    dropper
        .join()
        .expect("dropping a failed writer does not panic");
    assert_eq!(sink.inner.buffer.bytes().len(), 100);
    let events = capture.events();
    let logged = events
        .iter()
        .any(|(level, text)| *level == tracing::Level::ERROR && text.contains(SINK_FULL));
    assert!(
        logged,
        "the error of the dropped writer is logged: {events:?}"
    );
}

#[test]
fn create_refuses_a_file_that_exists() {
    let path = file_with("exists-already.fsres", b"old results");
    let error = ResultsWriter::create(&path, Header::RESULTS).expect_err("it is refused");
    assert!(
        matches!(error, ResultsError::AlreadyExists { .. }),
        "{error:?}"
    );
    assert_eq!(
        std::fs::read(&path).expect("it reads"),
        b"old results",
        "untouched"
    );

    let missing = fresh_path("no-such-folder").join("results.fsres");
    let error = ResultsWriter::create(&missing, Header::RESULTS).expect_err("no folder");
    assert!(matches!(error, ResultsError::Create { .. }), "{error:?}");
}

#[cfg(windows)]
#[test]
fn create_syncs_its_file_after_the_end_record_and_a_failed_sync_names_the_file() {
    // On Windows, the device NUL can be created as a new file and takes every write, but it
    // cannot be synced ("Incorrect function."). So finish() fails only if create() syncs the
    // file after the END record, and the error names NUL only if create() kept the path.
    let nul = std::path::Path::new("NUL");
    let writer = ResultsWriter::create(nul, Header::RESULTS).expect("NUL can be created");
    let error = writer.finish().expect_err("NUL cannot be synced");
    let ResultsError::Sync { path, .. } = &error else {
        panic!("expected a sync error, got {error:?}");
    };
    assert_eq!(path, nul);
    let message = error.to_string();
    assert!(
        message.starts_with("the operating system could not confirm that NUL reached the disk"),
        "{message}"
    );
}

/// Asserts that `result` is an InvalidRecord error for `record` whose reason contains every
/// one of `words`.
fn assert_refused(result: Result<(), ResultsError>, record: &str, words: &[&str]) {
    let error = result.expect_err("the record is refused");
    let ResultsError::InvalidRecord {
        record: found,
        reason,
    } = &error
    else {
        panic!("expected InvalidRecord, got {error:?}");
    };
    assert_eq!(*found, record, "{error}");
    for word in words {
        assert!(reason.contains(word), "{word:?} is not in: {reason}");
    }
}

#[test]
fn records_that_do_not_fit_are_refused_and_the_writer_stays_usable() {
    let sample = sample();
    let buffer = SharedBuffer::default();
    let mut writer =
        ResultsWriter::from_writer(buffer.clone(), Header::RESULTS, 4).expect("it starts");
    let state = sample.states[0].clone();
    let rows = sample.history[1].clone();

    // Order: an operation first, then a mesh, then states.
    assert_refused(
        writer.write_mesh(sample.mesh.clone()),
        "mesh",
        &["operation"],
    );
    assert_refused(writer.write_state(state.clone()), "state", &["mesh"]);
    assert_refused(
        writer.write_history(rows.clone()),
        "history",
        &["operation"],
    );

    let mut operation = sample.operation.clone();
    operation.tools[1].triangles[1] = [0, 1, 4];
    assert_refused(
        writer.write_operation(operation),
        "operation",
        &["triangle 1", "tool 1", "vertex 4", "4 vertices"],
    );
    writer
        .write_operation(sample.operation.clone())
        .expect("the operation fits");
    assert_refused(writer.write_state(state.clone()), "state", &["mesh"]);

    let mesh_with = |change: &dyn Fn(&mut MeshRecord)| {
        let mut mesh = sample.mesh.clone();
        change(&mut mesh);
        mesh
    };
    assert_refused(
        writer.write_mesh(mesh_with(&|m| m.elements[2][3] = N_NODES as u32)),
        "mesh",
        &["element 2", "node 8", "8 nodes"],
    );
    assert_refused(
        writer.write_mesh(mesh_with(&|m| m.integration_points = 0)),
        "mesh",
        &["0 integration points"],
    );
    assert_refused(
        writer.write_mesh(mesh_with(&|m| {
            m.initial_thickness.pop();
        })),
        "mesh",
        &["2 initial thicknesses", "3 elements"],
    );
    writer
        .write_mesh(sample.mesh.clone())
        .expect("the mesh fits");

    let state_with = |change: &dyn Fn(&mut StateRecord)| {
        let mut state = state.clone();
        change(&mut state);
        state
    };
    let points = ELEMENTS.len() * NIP;
    for (changed, words) in [
        (
            state_with(&|s| s.nodes.truncate(7)),
            vec!["7 node coordinates", "8 nodes"],
        ),
        (
            state_with(&|s| s.thickness.push(1.0)),
            vec!["4 thicknesses", "3 elements"],
        ),
        (
            state_with(&|s| s.stress.truncate(points - 1)),
            vec!["20 in-plane stresses", "21 integration points"],
        ),
        (
            state_with(&|s| s.plastic_strain.push(0.0)),
            vec!["22 plastic strains", "21 integration points"],
        ),
        (
            state_with(&|s| s.transverse_shear.clear()),
            vec!["0 transverse shear pairs", "3 elements"],
        ),
        (
            state_with(&|s| s.tool_positions.truncate(1)),
            vec!["1 tool positions", "2 tools"],
        ),
    ] {
        assert_refused(writer.write_state(changed), "state", &words);
    }

    let rows_with = |change: &dyn Fn(&mut HistoryRecord)| {
        let mut changed = rows.clone();
        change(&mut changed);
        changed
    };
    assert_refused(
        writer.write_history(rows_with(&|r| r.balance_error.truncate(8))),
        "history",
        &["balance_error", "8 rows", "9"],
    );
    assert_refused(
        writer.write_history(rows_with(&|r| r.tool_forces.truncate(9))),
        "history",
        &["9 tool forces", "9 rows of 2 tools", "18"],
    );
    assert_refused(
        writer.write_history(rows_with(&|r| r.tool_strokes.push(0.0))),
        "history",
        &["19 tool strokes", "18"],
    );

    // Records of other content may not take the tags of this format's records, and their
    // arrays must have whole rows.
    for taken in [0_u32, 1, 2, 3, 4, 5] {
        let record = Record {
            tag: taken,
            arrays: Vec::new(),
        };
        let text = format!("tag {taken}");
        assert_refused(writer.write_record(record), "generic", &[text.as_str()]);
    }
    for (columns, values, words) in [
        (0_u32, 3_usize, vec!["array 0", "0 columns"]),
        (3, 7, vec!["array 0", "7 values", "3 columns"]),
    ] {
        let record = Record {
            tag: 100,
            arrays: vec![Array {
                columns,
                data: ArrayData::F64(vec![0.5; values]),
            }],
        };
        assert_refused(writer.write_record(record), "generic", &words);
    }

    // After every refusal the writer goes on, and the refused records left no trace.
    writer
        .write_state(state.clone())
        .expect("a state that fits");
    writer.write_history(rows.clone()).expect("rows that fit");
    let summary = writer.finish().expect("the writer finishes");
    assert_eq!(summary.records, 4);
    let path = file_with("after-refusals.fsres", &buffer.bytes());
    let results = Results::open(&path).expect("the file opens");
    assert_eq!(results.n_states(), 1);
    assert_eq!(results.history().n_rows(), rows.rows());
    assert_eq!(results.end(), &FileEnd::Closed);
}

#[test]
fn a_mesh_starts_a_new_epoch_and_an_operation_needs_a_new_mesh() {
    let sample = sample();
    let mut writer =
        ResultsWriter::from_writer(SharedBuffer::default(), Header::RESULTS, 4).expect("it starts");
    writer
        .write_operation(sample.operation.clone())
        .expect("operation");
    writer.write_mesh(sample.mesh.clone()).expect("mesh");
    // A second epoch with one element and 4 nodes: states must now fit it.
    let small = MeshRecord {
        integration_points: 3,
        nodes: vec![[0.0; 3]; 4],
        elements: vec![[0, 1, 2, 3]],
        initial_thickness: vec![1.0],
    };
    writer.write_mesh(small).expect("a second mesh");
    assert_refused(
        writer.write_state(sample.states[0].clone()),
        "state",
        &["8 node coordinates", "4 nodes"],
    );
    let fits = StateRecord {
        time: 0.5,
        nodes: vec![[0.0; 3]; 4],
        thickness: vec![1.0],
        stress: vec![[0.0; 3]; 3],
        plastic_strain: vec![0.0; 3],
        transverse_shear: vec![[0.0; 2]],
        tool_positions: vec![[0.0; 3]; 2],
    };
    writer
        .write_state(fits.clone())
        .expect("a state of the second mesh");
    // A new operation without tools: its states need a mesh of their own, and no tools.
    let springback = formsim_results::OperationRecord {
        kind: formsim_results::OperationKind::SPRINGBACK,
        tools: Vec::<ToolMesh>::new(),
    };
    writer
        .write_operation(springback)
        .expect("a second operation");
    assert_refused(writer.write_state(fits), "state", &["mesh"]);
    writer.finish().expect("the writer finishes");
}
