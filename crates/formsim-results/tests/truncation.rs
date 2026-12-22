//! Files cut short by a crash (AC #2, R-EXP-03) and damaged files (AC #3).

mod common;

use std::fs::{self, OpenOptions};
use std::panic::{self, AssertUnwindSafe};

use common::{
    HISTORY_CHUNKS, RawRecord, Sample, TAG_HISTORY, TAG_MESH, TAG_STATE, assert_history,
    assert_mesh, assert_state, file_with, fresh_path, parse_file, sample, write_sample,
};
use formsim_results::container::HEADER_LEN;
use formsim_results::{FileEnd, Results, ResultsError};

/// What a reader must find in a prefix of the round-trip file: the records that end within it.
struct Expected {
    has_mesh: bool,
    states: usize,
    history_records: usize,
    /// The end of the last complete record (of the header if there is none).
    read_len: usize,
}

fn expected_in(records: &[RawRecord], len: usize) -> Expected {
    let complete: Vec<&RawRecord> = records.iter().filter(|r| r.end() <= len).collect();
    let count = |tag| complete.iter().filter(|r| r.tag == tag).count();
    Expected {
        has_mesh: count(TAG_MESH) == 1,
        states: count(TAG_STATE),
        history_records: count(TAG_HISTORY),
        read_len: complete.last().map_or(HEADER_LEN, |r| r.end()),
    }
}

/// Checks what the reader made of the round-trip file `full` cut to `len` bytes: an error
/// that says the file is incomplete for a cut inside the header, and otherwise exactly the
/// records that end within the cut, with the rest of the bytes ignored.
fn assert_cut(
    outcome: std::thread::Result<Result<Results, ResultsError>>,
    len: usize,
    full: &[u8],
    records: &[RawRecord],
    sample: &Sample,
) {
    let Ok(opened) = outcome else {
        panic!("the reader panicked on the file cut at {len} bytes");
    };
    if len < HEADER_LEN {
        let error = opened.expect_err("a file cut inside its header does not open");
        assert!(
            matches!(error, ResultsError::Incomplete { len: found } if found == len as u64),
            "cut at {len}: {error:?}"
        );
        assert!(error.to_string().contains("incomplete"), "{error}");
        return;
    }
    let results = opened.unwrap_or_else(|error| panic!("cut at {len}: {error}"));
    let expected = expected_in(records, len);
    let map = results.container().bytes();
    assert_eq!(map.len(), len, "the map covers the cut file");
    assert_eq!(
        results.mesh().is_some(),
        expected.has_mesh,
        "cut at {len}: the mesh"
    );
    if let Some(mesh) = results.mesh() {
        assert_mesh(&mesh, sample, map);
    }
    assert_eq!(
        results.n_states(),
        expected.states,
        "cut at {len}: the states"
    );
    for (k, written) in sample.states.iter().enumerate().take(expected.states) {
        let state = results.state(k).expect("a complete state");
        assert_state(&state, written, map, &format!("cut at {len}: state {k}"));
    }
    assert!(results.state(expected.states).is_none());
    let history = results.history();
    assert_eq!(history.n_chunks(), expected.history_records, "cut at {len}");
    let rows: usize = HISTORY_CHUNKS[..expected.history_records].iter().sum();
    assert_eq!(history.n_rows(), rows, "cut at {len}: the history rows");
    for (k, chunk) in history.chunks().enumerate() {
        assert_history(&chunk, &sample.history[k], map, &format!("cut at {len}"));
    }
    assert_eq!(
        results.ignored_bytes(),
        (len - expected.read_len) as u64,
        "cut at {len}: the ignored bytes"
    );
    let end = if len == full.len() {
        FileEnd::Closed
    } else {
        FileEnd::Cut
    };
    assert_eq!(results.end(), &end, "cut at {len}");
}

#[test]
fn a_file_cut_at_every_byte_offset_reads_exactly_its_complete_records() {
    let sample = sample();
    let path = fresh_path("cut-everywhere.fsres");
    write_sample(&path, &sample);
    let full = fs::read(&path).expect("the file reads");
    let records = parse_file(&full);

    // Every cut, from the full length down to 0, so that one file can be cut again and again.
    // The reader maps each cut through one open handle, as Results::from_file does for a file
    // that a run still writes: on Windows, the first open of a changed file can wait several
    // milliseconds for an on-access scan, which over 12 000 cuts would take minutes. A mapped
    // file cannot be cut on Windows, so each Results is dropped before the next cut.
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&path)
        .expect("the file opens for cutting");
    for len in (0..=full.len()).rev() {
        file.set_len(len as u64).expect("the file can be cut");
        let outcome = panic::catch_unwind(AssertUnwindSafe(|| Results::from_file(&file)));
        assert_cut(outcome, len, &full, &records, &sample);
    }
    drop(file);

    // Through the path as well, at the cuts that matter most: inside the header, at its end,
    // at the end of the first record and inside the second, and in the END record.
    let first_end = records[0].end();
    for len in [
        0,
        5,
        HEADER_LEN - 1,
        HEADER_LEN,
        HEADER_LEN + 1,
        first_end,
        first_end + 9,
        full.len() - 1,
        full.len(),
    ] {
        let path = file_with("cut-by-path.fsres", &full[..len]);
        let outcome = panic::catch_unwind(AssertUnwindSafe(|| Results::open(&path)));
        assert_cut(outcome, len, &full, &records, &sample);
    }
}

/// The file with one bit flipped, and the 4th STATE record (state 3) of the original.
fn with_flipped_bit(full: &[u8], byte: usize, bit: u8) -> Vec<u8> {
    let mut bytes = full.to_vec();
    bytes[byte] ^= 1 << bit;
    bytes
}

fn state_3(records: &[RawRecord]) -> &RawRecord {
    records
        .iter()
        .filter(|r| r.tag == TAG_STATE)
        .nth(3)
        .expect("the file has 5 states")
}

/// Checks that the reader of a file damaged inside state 3, written to a file called `name`,
/// gives states 0 to 2 bit for bit and the history records before state 3, and ignores the
/// rest.
fn assert_stops_before_state_3(
    name: &str,
    bytes: &[u8],
    state_3: &RawRecord,
    what: &str,
) -> Results {
    let sample = sample();
    let path = file_with(name, bytes);
    let results = Results::open(&path).unwrap_or_else(|error| panic!("{what}: {error}"));
    let map = results.container().bytes();
    assert_eq!(results.n_states(), 3, "{what}: the states before state 3");
    for (k, written) in sample.states.iter().enumerate().take(3) {
        let state = results.state(k).expect("states 0 to 2");
        assert_state(&state, written, map, &format!("{what}: state {k}"));
    }
    assert!(results.state(3).is_none(), "{what}");
    assert_eq!(
        results.history().n_chunks(),
        3,
        "{what}: the history records before state 3"
    );
    assert_eq!(
        results.history().n_rows(),
        HISTORY_CHUNKS[..3].iter().sum::<usize>()
    );
    assert_eq!(
        results.ignored_bytes(),
        (bytes.len() - state_3.offset) as u64,
        "{what}: everything from state 3 on is ignored"
    );
    results
}

#[test]
fn a_flipped_bit_in_the_payload_of_state_3_stops_the_reader_before_state_3() {
    let sample = sample();
    let path = fresh_path("before-flip.fsres");
    write_sample(&path, &sample);
    let full = fs::read(&path).expect("the file reads");
    let records = parse_file(&full);
    let state_3 = state_3(&records);
    let payload_start = state_3.offset + 16;
    let payload_end = state_3.end();
    // The first payload byte (the array count), a byte inside the stress array, and the last
    // payload byte (zero padding, which the checksum covers too).
    let stress = &state_3.arrays[3];
    for (byte, bit) in [
        (payload_start, 0),
        (stress.offset + stress.len / 2, 5),
        (payload_end - 1, 7),
    ] {
        let damaged = with_flipped_bit(&full, byte, bit);
        let what = format!("bit {bit} of byte {byte}");
        let results = assert_stops_before_state_3("payload-flip.fsres", &damaged, state_3, &what);
        match results.end() {
            FileEnd::Damaged { offset, cause } => {
                assert_eq!(*offset, state_3.offset as u64, "{what}");
                assert!(cause.contains("checksum"), "{what}: {cause}");
            }
            other => panic!("{what}: the file ends {other:?}"),
        }
    }
}

#[test]
fn a_flipped_bit_in_the_record_header_of_state_3_stops_the_reader_before_state_3() {
    let sample = sample();
    let path = fresh_path("before-header-flip.fsres");
    write_sample(&path, &sample);
    let full = fs::read(&path).expect("the file reads");
    let records = parse_file(&full);
    let state_3 = state_3(&records);
    // Every bit of the checksum, the tag and the payload length. A length that reaches past
    // the end of the file reads as a record cut short; any other change fails a check.
    for byte in state_3.offset..state_3.offset + 16 {
        for bit in 0..8 {
            let damaged = with_flipped_bit(&full, byte, bit);
            let what = format!("bit {bit} of header byte {}", byte - state_3.offset);
            let results =
                assert_stops_before_state_3("header-flip.fsres", &damaged, state_3, &what);
            match results.end() {
                FileEnd::Damaged { offset, .. } => {
                    assert_eq!(*offset, state_3.offset as u64, "{what}");
                }
                FileEnd::Cut => assert!(byte >= state_3.offset + 8, "{what}"),
                other => panic!("{what}: the file ends {other:?}"),
            }
        }
    }
}
