//! The errors of `formsim-results`.

use std::fmt;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;

use crate::container::{ContentKind, HEADER_LEN, MAGIC};

/// An error of a results or state file. Each message names the cause and the fix.
///
/// The I/O errors are shared ([`Arc`]), so that the writer can return its first error from
/// every later call and from [`finish`](crate::ResultsWriter::finish) (ARCHITECTURE.md,
/// "Error handling").
#[derive(Clone, Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ResultsError {
    /// The file to write exists already. FormSim never overwrites results or states.
    #[error(
        "{} exists already, and FormSim never overwrites results or states: write to a new \
         file, or move the old one away first",
        .path.display()
    )]
    AlreadyExists {
        /// The file.
        path: PathBuf,
    },

    /// The file to write cannot be created.
    #[error(
        "cannot create {}: {source}; check that the folder exists and that FormSim may write \
         there",
        .path.display()
    )]
    Create {
        /// The file.
        path: PathBuf,
        /// The operating system's error.
        #[source]
        source: Arc<io::Error>,
    },

    /// The writer's background thread cannot be started.
    #[error(
        "cannot start the thread that writes the file: {source}; close other programs to free \
         memory, then run again"
    )]
    Thread {
        /// The operating system's error.
        #[source]
        source: Arc<io::Error>,
    },

    /// Writing failed: the first error of the writer's thread. The records written before it
    /// stay readable.
    #[error(
        "writing the file failed after {written} bytes: {source}; free space on the disk, then \
         run again (the records written before the failure stay readable)"
    )]
    Write {
        /// The bytes in the file before the failure: the file header and the records written
        /// completely.
        written: u64,
        /// The operating system's error.
        #[source]
        source: Arc<io::Error>,
    },

    /// The writer's thread panicked, which is a bug in FormSim.
    #[error(
        "the thread that writes the file stopped unexpectedly; the records written before stay \
         readable; report this as a bug in FormSim"
    )]
    WriterPanicked,

    /// A record handed to the writer does not fit the file, for example a state whose number
    /// of nodes differs from the mesh's. The writer refuses it and stays usable.
    #[error(
        "the {record} record does not fit the file: {reason}; this is a bug in the program that \
         writes the file, so report it as a bug in FormSim"
    )]
    InvalidRecord {
        /// The record's kind, for example `"state"`.
        record: &'static str,
        /// What does not fit.
        reason: String,
    },

    /// The file to read cannot be opened or mapped.
    #[error(
        "cannot open {}: {source}; check that the file exists and that FormSim may read it",
        .path.display()
    )]
    Open {
        /// The file.
        path: PathBuf,
        /// The operating system's error.
        #[source]
        source: Arc<io::Error>,
    },

    /// A file that is open already cannot be mapped into memory.
    #[error(
        "cannot map the file into memory: {source}; check that it is a file on a disk and that \
         FormSim may read it"
    )]
    Map {
        /// The operating system's error.
        #[source]
        source: Arc<io::Error>,
    },

    /// The file ends inside its header, so its writer stopped before it wrote the header.
    #[error(
        "the file is incomplete: it ends after {len} bytes, inside its {HEADER_LEN}-byte \
         header, so the run that wrote it stopped at once; run it again"
    )]
    Incomplete {
        /// The length of the file.
        len: u64,
    },

    /// The file does not start with FormSim's magic string.
    #[error(
        "not a FormSim file: it starts with \"{}\" where a FormSim file starts with \"{}\"; \
         open a .fsres or .fsstate file that FormSim wrote",
        Escaped(.found),
        Escaped(&MAGIC)
    )]
    NotFormSim {
        /// The file's first bytes, at most as many as the magic string has.
        found: Vec<u8>,
    },

    /// The file's format version is one this reader does not know.
    #[error(
        "the file has format version {found}, but this FormSim reads version {supported} only; \
         open it with the FormSim version that wrote it, or a newer one"
    )]
    UnsupportedVersion {
        /// The version in the file.
        found: u32,
        /// The version this reader reads.
        supported: u32,
    },

    /// The file holds another content kind than the one asked for, for example a blank state
    /// where results were expected.
    #[error("the file holds {found}, not {expected}; choose a file that holds {expected}")]
    WrongContent {
        /// The content kind of the file.
        found: ContentKind,
        /// The content kind asked for.
        expected: ContentKind,
    },
}

/// Bytes as an escaped string: printable ASCII as is, everything else as `\xNN`, `\r`, `\n`
/// or `\t`.
struct Escaped<'a>(&'a [u8]);

impl fmt::Display for Escaped<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for &byte in self.0 {
            write!(f, "{}", byte.escape_ascii())?;
        }
        Ok(())
    }
}
