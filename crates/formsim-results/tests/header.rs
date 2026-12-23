//! Files that are not FormSim results (AC #4): a wrong magic string, an unknown format
//! version, another content kind, files too short to tell, and files that cannot be opened or
//! mapped.

mod common;

use std::fs::{self, OpenOptions};

use common::{KIND_RESULTS, MAGIC, file_bytes, file_with, fresh_path, temp_dir};
use formsim_results::container::Container;
use formsim_results::{ContentKind, FileEnd, Results, ResultsError};

/// A valid, empty results file: the header and the END record.
fn empty_results() -> Vec<u8> {
    file_bytes(KIND_RESULTS, &[], true)
}

#[test]
fn a_valid_empty_results_file_opens_with_nothing_in_it() {
    let path = file_with("empty-results.fsres", &empty_results());
    let results = Results::open(&path).expect("an empty results file opens");
    assert_eq!(results.n_states(), 0);
    assert!(results.mesh().is_none());
    assert!(results.state(0).is_none());
    assert_eq!(results.history().n_rows(), 0);
    assert_eq!(results.end(), &FileEnd::Closed);
    assert_eq!(results.ignored_bytes(), 0);
}

#[test]
fn a_wrong_magic_string_is_rejected_with_what_was_found_and_what_a_file_starts_with() {
    let mut bytes = empty_results();
    bytes[..12].copy_from_slice(b"PK\x03\x04 zip....");
    let path = file_with("wrong-magic.fsres", &bytes);
    let error = Results::open(&path).expect_err("a zip file is not a results file");
    let ResultsError::NotFormSim { found } = &error else {
        panic!("expected NotFormSim, got {error:?}");
    };
    assert_eq!(found.as_slice(), b"PK\x03\x04 zip....");
    let message = error.to_string();
    assert!(
        message.contains(r"PK\x03\x04 zip...."),
        "the bytes found: {message}"
    );
    assert!(
        message.contains(r"\x89FORMSIM\r\n\x1a\n"),
        "the magic string: {message}"
    );

    // A file converted as text, with its CR LF turned into LF, is caught by the magic string.
    let mut converted = MAGIC.to_vec();
    converted.remove(8);
    converted.extend([0; 20]);
    let path = file_with("converted-magic.fsres", &converted);
    let error = Results::open(&path).expect_err("a converted file is rejected");
    assert!(
        matches!(error, ResultsError::NotFormSim { .. }),
        "{error:?}"
    );
}

#[test]
fn an_unknown_format_version_is_rejected_with_the_version_found_and_the_version_read() {
    for version in [1_u32, 7, u32::MAX] {
        let mut bytes = empty_results();
        bytes[12..16].copy_from_slice(&version.to_le_bytes());
        let path = file_with("unknown-version.fsres", &bytes);
        let error = Results::open(&path).expect_err("an unknown version is rejected");
        assert!(
            matches!(
                error,
                ResultsError::UnsupportedVersion { found, supported: 0 } if found == version
            ),
            "{error:?}"
        );
        let message = error.to_string();
        assert!(message.contains(&format!("version {version}")), "{message}");
        assert!(message.contains("version 0"), "{message}");
    }
}

#[test]
fn a_file_of_another_content_kind_is_not_read_as_results() {
    for kind in [2_u32, 99] {
        let path = file_with("other-kind.fsres", &file_bytes(kind, &[], true));
        let error = Results::open(&path).expect_err("only results files open as results");
        assert!(
            matches!(
                error,
                ResultsError::WrongContent { found, expected: ContentKind::RESULTS }
                    if found == ContentKind(kind)
            ),
            "{error:?}"
        );
        let message = error.to_string();
        assert!(message.contains("results (.fsres)"), "{message}");
        let found = if kind == 2 {
            ".fsstate".to_owned()
        } else {
            kind.to_string()
        };
        assert!(message.contains(&found), "{message}");
        // The container itself opens, and says what it holds.
        let container = Container::open(&path).expect("the container opens");
        assert_eq!(container.kind(), ContentKind(kind));
    }
}

#[test]
fn a_short_file_is_incomplete_only_if_it_starts_like_a_formsim_file() {
    let path = file_with("short-empty.fsres", b"");
    let error = Results::open(&path).expect_err("an empty file does not open");
    assert!(
        matches!(error, ResultsError::Incomplete { len: 0 }),
        "{error:?}"
    );

    let path = file_with("short-magic.fsres", &MAGIC[..5]);
    let error = Results::open(&path).expect_err("5 bytes of the magic string do not open");
    assert!(
        matches!(error, ResultsError::Incomplete { len: 5 }),
        "{error:?}"
    );

    for text in [&b"PK"[..], b"hello", b"\x89FORMSIM\n"] {
        let path = file_with("short-other.fsres", text);
        let error = Results::open(&path).expect_err("a short file of other content");
        let ResultsError::NotFormSim { found } = &error else {
            panic!("{text:?}: expected NotFormSim, got {error:?}");
        };
        assert_eq!(found.as_slice(), text);
    }
}

#[test]
fn a_file_that_cannot_be_mapped_gives_a_map_error_by_path_and_by_handle() {
    // A handle without read access cannot be mapped, on Windows as elsewhere.
    let path = file_with("write-only.fsres", &empty_results());
    let write_only = OpenOptions::new()
        .write(true)
        .open(&path)
        .expect("the file opens for writing");
    let error = Results::from_file(&write_only).expect_err("a write-only handle is not mapped");
    assert!(
        matches!(&error, ResultsError::Map { path: None, .. }),
        "{error:?}"
    );
    let message = error.to_string();
    assert!(
        message.starts_with("cannot map the file into memory: "),
        "{message}"
    );
    assert!(message.contains("not a folder"), "{message}");

    // A folder. Windows does not open a folder as a file (Open, access denied); other systems
    // open it, and the map fails (Map, with the path). Either way the message names the folder
    // and asks for a file.
    let folder = temp_dir().join("a-folder.fsres");
    fs::create_dir_all(&folder).expect("the folder can be created");
    let error = Results::open(&folder).expect_err("a folder is not a results file");
    let named = match &error {
        ResultsError::Open { path, .. } => Some(path),
        ResultsError::Map { path, .. } => path.as_ref(),
        _ => None,
    };
    assert_eq!(named, Some(&folder), "{error:?}");
    let message = error.to_string();
    assert!(message.contains("a-folder.fsres"), "{message}");
    assert!(message.contains("not a folder"), "{message}");
}

#[cfg(windows)]
#[test]
fn a_device_opens_but_cannot_be_mapped_and_the_map_error_names_it() {
    // On Windows, the device NUL opens like a file, but cannot be mapped ("Incorrect
    // function."). A folder does not open there, so this is the case that reaches the map by
    // path on Windows.
    let nul = std::path::Path::new("NUL");
    let error = Results::open(nul).expect_err("NUL cannot be mapped");
    assert!(
        matches!(&error, ResultsError::Map { path: Some(path), .. } if path == nul),
        "{error:?}"
    );
    let message = error.to_string();
    assert!(
        message.starts_with("cannot map NUL into memory: "),
        "{message}"
    );
    assert!(message.contains("not a folder"), "{message}");
}

#[test]
fn a_missing_file_gives_an_open_error_that_names_it() {
    let path = fresh_path("there-is-no-such-file.fsres");
    let error = Results::open(&path).expect_err("a missing file does not open");
    assert!(matches!(error, ResultsError::Open { .. }), "{error:?}");
    assert!(
        error.to_string().contains("there-is-no-such-file.fsres"),
        "{error}"
    );
}
