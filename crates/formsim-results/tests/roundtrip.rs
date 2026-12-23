//! The round-trip file (AC #1), identical bytes for identical records (AC #5), and aligned
//! arrays (AC #6).

mod common;

use std::fs;

use common::{
    CODE_F32, CODE_F64, HISTORY_CHUNKS, SharedBuffer, assert_history, assert_mesh, assert_state,
    fresh_path, parse_file, reference_file, sample, temp_dir, write_sample,
};
use formsim_results::container::{ALIGN, Container, DType};
use formsim_results::{FileEnd, Header, Results, ResultsWriter};

#[test]
fn a_mesh_5_states_and_100_history_rows_read_back_bit_for_bit_as_slices_of_the_map() {
    let sample = sample();
    let path = fresh_path("round-trip.fsres");
    let summary = write_sample(&path, &sample);
    let results = Results::open(&path).expect("the round-trip file opens");
    let map = results.container().bytes();

    assert_eq!(
        summary.bytes,
        map.len() as u64,
        "the summary counts every byte"
    );
    assert_eq!(
        summary.records, 12,
        "operation, mesh, 5 states and 5 history records"
    );
    assert_eq!(summary.states, 5);
    assert_eq!(summary.history_rows, 100);
    assert_eq!(results.end(), &FileEnd::Closed);
    assert_eq!(results.ignored_bytes(), 0);

    let mesh = results.mesh().expect("the file has a mesh");
    assert_mesh(&mesh, &sample, map);

    assert_eq!(results.n_states(), 5);
    for (k, expected) in sample.states.iter().enumerate() {
        let state = results.state(k).expect("every state written reads back");
        assert_eq!(state.mesh.index, 0);
        assert_state(&state, expected, map, &format!("state {k}"));
    }

    let history = results.history();
    assert_eq!(history.n_rows(), 100);
    assert_eq!(history.n_chunks(), HISTORY_CHUNKS.len());
    assert_eq!(history.chunks().len(), HISTORY_CHUNKS.len());
    for (k, (chunk, expected)) in history.chunks().zip(&sample.history).enumerate() {
        assert_eq!(chunk.time.len(), HISTORY_CHUNKS[k]);
        assert_eq!(chunk.operation, 0);
        assert_eq!(chunk.n_tools, 2);
        assert_history(&chunk, expected, map, &format!("history record {k}"));
    }
}

/// Windows refuses to cut a file while a map of it exists (ERROR_USER_MAPPED_FILE), so the cut
/// shows that the reader views the file itself: a reader that copied the file into memory and
/// closed it would let the cut through.
#[cfg(windows)]
#[test]
fn the_reader_holds_a_map_of_the_file_while_it_lives() {
    const ERROR_USER_MAPPED_FILE: i32 = 1224;
    let sample = sample();
    let path = fresh_path("mapped.fsres");
    write_sample(&path, &sample);
    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&path)
        .expect("the file opens for cutting");
    let openers: [(&str, &dyn Fn() -> Results); 2] = [
        ("open", &|| Results::open(&path).expect("the file opens")),
        ("from_file", &|| {
            Results::from_file(&file).expect("the file opens")
        }),
    ];
    for (how, opener) in openers {
        let results = opener();
        let error = file
            .set_len(0)
            .expect_err("a mapped file cannot be cut on Windows");
        assert_eq!(
            error.raw_os_error(),
            Some(ERROR_USER_MAPPED_FILE),
            "{how}: {error}"
        );
        let state = results.state(4).expect("state 4");
        assert_state(&state, &sample.states[4], results.container().bytes(), how);
        drop(results);
    }
    file.set_len(0)
        .expect("once no reader maps the file, it can be cut");
}

#[test]
fn the_same_records_give_the_same_bytes_and_nothing_else() {
    let sample = sample();
    let first = fresh_path("same-bytes-first.fsres");
    let folder = temp_dir().join("another folder");
    fs::create_dir_all(&folder).expect("the second folder can be created");
    let second = folder.join("same-bytes-second.fsres");
    if second.exists() {
        fs::remove_file(&second).expect("the old second file can be removed");
    }
    write_sample(&first, &sample);
    write_sample(&second, &sample);
    let first_bytes = fs::read(&first).expect("the first file reads");
    let second_bytes = fs::read(&second).expect("the second file reads");
    assert!(
        first_bytes == second_bytes,
        "two writes of the same records differ"
    );

    // Every byte is the format reference's encoding of the records written, so the file has
    // no room for a timestamp, a path or anything else that differs between runs.
    let expected = reference_file(&sample);
    assert_eq!(first_bytes.len(), expected.len(), "the file's length");
    let first_difference = first_bytes.iter().zip(&expected).position(|(a, b)| a != b);
    assert_eq!(
        first_difference, None,
        "the first byte that differs from the reference"
    );

    // And explicitly: neither path, nor the file names, in UTF-8 or UTF-16.
    for text in [
        first.to_string_lossy().into_owned(),
        second.to_string_lossy().into_owned(),
        "same-bytes".to_owned(),
        "another folder".to_owned(),
    ] {
        let utf8 = text.as_bytes().to_vec();
        let utf16: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
        for needle in [utf8, utf16] {
            let found = first_bytes
                .windows(needle.len())
                .any(|window| window == needle);
            assert!(!found, "the file contains {text:?}");
        }
    }
}

#[test]
fn a_writer_that_writes_no_record_gives_the_48_bytes_of_the_format_reference() {
    // docs/formats/results.md, "Example": the header of a results file and the END record,
    // whose checksum 0x19A13F84 comes from Python's zlib.crc32.
    let expected: [u8; 48] = [
        0x89, 0x46, 0x4F, 0x52, 0x4D, 0x53, 0x49, 0x4D, //
        0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x00, //
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, //
        0x84, 0x3F, 0xA1, 0x19, 0x01, 0x00, 0x00, 0x00, //
        0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, //
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, //
    ];
    let buffer = SharedBuffer::default();
    let writer = ResultsWriter::from_writer(buffer.clone(), Header::RESULTS, 4).expect("it starts");
    let summary = writer.finish().expect("the writer finishes");
    assert_eq!(buffer.bytes(), expected);
    assert_eq!(summary.bytes, 48);
    assert_eq!(summary.records, 0);
}

#[test]
fn every_array_of_the_round_trip_file_starts_at_an_offset_aligned_for_its_type() {
    let sample = sample();
    let path = fresh_path("aligned.fsres");
    write_sample(&path, &sample);

    // Through the reader: every array of every record, at its address in the map.
    let container = Container::open(&path).expect("the file opens");
    let map = container.bytes();
    assert!(
        (map.as_ptr() as usize).is_multiple_of(ALIGN),
        "the map itself starts at an aligned address"
    );
    let (mut f32_arrays, mut f64_arrays, mut arrays) = (0, 0, 0);
    for record in container.records() {
        for index in 0..record.n_arrays() {
            let info = record.info(index).expect("the array exists");
            let raw = record.raw(index).expect("the array's bytes exist");
            let offset = raw.as_ptr() as usize - map.as_ptr() as usize;
            assert_eq!(
                offset as u64, info.offset,
                "the array lies where its info says"
            );
            assert!(
                offset.is_multiple_of(ALIGN) && offset.is_multiple_of(info.dtype.size()),
                "array {index} of the record at {} starts at {offset}",
                record.offset()
            );
            arrays += 1;
            match info.dtype {
                DType::F32 => f32_arrays += 1,
                DType::F64 => f64_arrays += 1,
                _ => {}
            }
        }
    }
    // 7 operation, 4 mesh, 5 × 7 state and 5 × 11 history arrays: f64 times, f32 results,
    // u32 indices and offsets, u8 names.
    assert_eq!(arrays, 7 + 4 + 5 * 7 + 5 * 11);
    assert_eq!(
        f64_arrays,
        5 + 5,
        "the states' and the history records' times"
    );
    assert_eq!(f32_arrays, 1 + 2 + 5 * 6 + 5 * 10);

    // Independently of the reader, by the format reference's own offsets.
    let bytes = fs::read(&path).expect("the file reads");
    let records = parse_file(&bytes);
    let mut checked = 0;
    for record in &records {
        assert!(
            record.offset.is_multiple_of(8),
            "the record at {}",
            record.offset
        );
        for array in &record.arrays {
            let size = if array.code == CODE_F64 { 8 } else { 4 };
            assert!(
                array.offset.is_multiple_of(8) && array.offset.is_multiple_of(size),
                "an array of the record at {} starts at {}",
                record.offset,
                array.offset
            );
            checked += usize::from(array.code == CODE_F32 || array.code == CODE_F64);
        }
    }
    assert_eq!(checked, f32_arrays + f64_arrays);
}
