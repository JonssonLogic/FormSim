//! The errors of `formsim-results`.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::container::{ContentKind, HEADER_LEN, MAGIC};

/// An error of a results or state file. Each message names the cause and the fix.
///
/// The I/O errors are shared ([`Arc`]), so that the writer can return its first error from
/// every later call and from [`finish`](crate::ResultsWriter::finish) (ARCHITECTURE.md,
/// "Error handling").
///
/// Not `#[non_exhaustive]` (the owner's decision of 2026-12-23): the facade's match over the
/// variants stays exhaustive, so a new variant cannot reach a user without a message ID
/// (FS-111).
#[derive(Clone, Debug, thiserror::Error)]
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
    /// stay readable. The message's advice fits the kind of the operating system's error.
    #[error(
        "writing {} failed after {written} bytes: {source}; {} (the records written before the \
         failure stay readable)",
        FileName(.path.as_deref()),
        write_advice(.source.kind())
    )]
    Write {
        /// The file, if the writer created it
        /// ([`ResultsWriter::create`](crate::ResultsWriter::create)); None for a destination of
        /// [`ResultsWriter::from_writer`](crate::ResultsWriter::from_writer).
        path: Option<PathBuf>,
        /// The bytes that the writer wrote without an error before the failure: the file
        /// header and the records whose write and flush both succeeded. It is a lower bound of
        /// the file's length: the file may also hold some or all of the bytes of the record
        /// whose write or flush failed.
        written: u64,
        /// The operating system's error.
        #[source]
        source: Arc<io::Error>,
    },

    /// Every record and the END record were written, but the sync after the END record
    /// failed: the operating system could not confirm that the file reached the disk. Only the
    /// file of [`ResultsWriter::create`](crate::ResultsWriter::create) is synced. If the bytes
    /// did reach the disk, the file reads as [`FileEnd::Closed`](crate::FileEnd::Closed), with
    /// no ignored bytes; opening it again tells.
    #[error(
        "the operating system could not confirm that {} reached the disk: {source}; every \
         record and the END record were written, so once the disk or the network drive is \
         back, open the file again to check it",
        .path.display()
    )]
    Sync {
        /// The file.
        path: PathBuf,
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

    /// The file to read cannot be opened. The message's advice fits the kind of the operating
    /// system's error.
    #[error(
        "cannot open {}: {source}; {}",
        .path.display(),
        open_advice(.source.kind())
    )]
    Open {
        /// The file.
        path: PathBuf,
        /// The operating system's error.
        #[source]
        source: Arc<io::Error>,
    },

    /// The file to read was opened, but it cannot be mapped into memory: a handle without read
    /// access, a device such as NUL, or, outside Windows, a folder.
    #[error(
        "cannot map {} into memory: {source}; check that it is a file, not a folder, and that \
         FormSim may read it",
        FileName(.path.as_deref())
    )]
    Map {
        /// The file, if the reader opened it by its path
        /// ([`Results::open`](crate::Results::open)); None for a file that was open already
        /// ([`Results::from_file`](crate::Results::from_file)).
        path: Option<PathBuf>,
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

/// A file in a message: its path where it is known, otherwise "the file".
struct FileName<'a>(Option<&'a Path>);

impl fmt::Display for FileName<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Some(path) => write!(f, "{}", path.display()),
            None => f.write_str("the file"),
        }
    }
}

/// What to do about a write that failed, by the kind of the operating system's error. An error
/// that Rust does not sort into a kind (on Windows, for example, a network drive that went
/// away) gets the general advice.
fn write_advice(kind: io::ErrorKind) -> &'static str {
    use io::ErrorKind as Kind;
    match kind {
        Kind::StorageFull | Kind::QuotaExceeded => {
            "free space on the disk, or write to another disk, then run again"
        }
        Kind::FileTooLarge => {
            "write to a disk whose file system takes files this large (FAT32 takes 4 GiB at \
             most), then run again"
        }
        Kind::PermissionDenied | Kind::ReadOnlyFilesystem => {
            "check that FormSim may write to the folder and that the disk is not read-only, then \
             run again"
        }
        Kind::NotFound
        | Kind::NetworkDown
        | Kind::NetworkUnreachable
        | Kind::HostUnreachable
        | Kind::StaleNetworkFileHandle
        | Kind::ConnectionAborted
        | Kind::ConnectionReset
        | Kind::BrokenPipe
        | Kind::TimedOut => {
            "check that the disk or the network drive is still connected, then run again"
        }
        _ => "check the disk or the network drive that holds the file, then run again",
    }
}

/// What to do about a file that cannot be opened, by the kind of the operating system's error.
fn open_advice(kind: io::ErrorKind) -> &'static str {
    match kind {
        io::ErrorKind::NotFound => "check that the file exists",
        io::ErrorKind::PermissionDenied => {
            "check that it is a file, not a folder, and that FormSim may read it"
        }
        _ => "check that the file exists and that FormSim may read it",
    }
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
