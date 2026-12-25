//! formsim-results' ResultsError, and how a results file ends (FileEnd).

use std::io;
use std::path::Path;

use formsim_results::container::{HEADER_LEN, MAGIC};
use formsim_results::{ContentKind, FileEnd, ResultsError};

use crate::diagnostic::Diagnostic;
use crate::strings::{Entry, api};

/// A results file that could not be written or read. `file` is the file the caller worked
/// on: the content errors of opening a file name none, and a write may not know its path.
pub(crate) fn results_error(error: &ResultsError, file: Option<&Path>) -> Diagnostic {
    use ResultsError as R;
    // The file the error names, else the caller's.
    fn either<'a>(own: Option<&'a Path>, file: Option<&'a Path>) -> Option<&'a Path> {
        own.or(file)
    }
    let path = |own| either(own, file);
    let name = |own| match either(own, file) {
        Some(path) => path.display().to_string(),
        None => api::RESULTS_UNNAMED_FILE.render(&[]),
    };
    let error_at = Diagnostic::error;
    let (diagnostic, at) = match error {
        R::AlreadyExists { path: own } => (
            error_at(api::RESULTS_ALREADY_EXISTS, &[("file", &name(Some(own)))]),
            path(Some(own)),
        ),
        R::Create { path: own, source } => (
            error_at(
                api::RESULTS_CREATE,
                &[("file", &name(Some(own))), ("error", source)],
            ),
            path(Some(own)),
        ),
        R::Thread { source } => (error_at(api::RESULTS_THREAD, &[("error", source)]), file),
        R::Write {
            path: own,
            written,
            source,
        } => (
            error_at(
                write_entry(source.kind()),
                &[
                    ("file", &name(own.as_deref())),
                    ("written", written),
                    ("error", source),
                ],
            ),
            path(own.as_deref()),
        ),
        R::Sync { path: own, source } => (
            error_at(
                api::RESULTS_SYNC,
                &[("file", &name(Some(own))), ("error", source)],
            ),
            path(Some(own)),
        ),
        R::WriterPanicked => (error_at(api::RESULTS_WRITER_PANICKED, &[]), file),
        R::InvalidRecord { record, reason } => (
            error_at(
                api::RESULTS_INVALID_RECORD,
                &[("record", record), ("reason", reason)],
            ),
            file,
        ),
        R::Open { path: own, source } => (
            error_at(
                open_entry(source.kind()),
                &[("file", &name(Some(own))), ("error", source)],
            ),
            path(Some(own)),
        ),
        R::Map { path: own, source } => (
            error_at(
                api::RESULTS_MAP,
                &[("file", &name(own.as_deref())), ("error", source)],
            ),
            path(own.as_deref()),
        ),
        R::Incomplete { len } => (
            error_at(
                api::RESULTS_INCOMPLETE,
                &[("file", &name(None)), ("len", len), ("header", &HEADER_LEN)],
            ),
            file,
        ),
        R::NotFormSim { found } => (
            error_at(
                api::RESULTS_NOT_FORMSIM,
                &[
                    ("file", &name(None)),
                    ("found", &escaped(found)),
                    ("magic", &escaped(&MAGIC)),
                ],
            ),
            file,
        ),
        R::UnsupportedVersion { found, supported } => (
            error_at(
                api::RESULTS_UNSUPPORTED_VERSION,
                &[
                    ("file", &name(None)),
                    ("found", found),
                    ("supported", supported),
                ],
            ),
            file,
        ),
        R::WrongContent { found, expected } => (
            error_at(
                api::RESULTS_WRONG_CONTENT,
                &[
                    ("file", &name(None)),
                    ("found", &content(*found)),
                    ("expected", &content(*expected)),
                ],
            ),
            file,
        ),
    };
    match at {
        Some(at) => diagnostic.in_file(at),
        None => diagnostic,
    }
}

/// The diagnostic of a failed write, by the kind of the operating system's error. An error
/// that Rust does not sort into a kind (on Windows, for example, a network drive that went
/// away) gets the general one.
fn write_entry(kind: io::ErrorKind) -> &'static Entry {
    use io::ErrorKind as K;
    if matches!(kind, K::StorageFull | K::QuotaExceeded) {
        api::RESULTS_WRITE_STORAGE_FULL
    } else if kind == K::FileTooLarge {
        api::RESULTS_WRITE_TOO_LARGE
    } else if matches!(kind, K::PermissionDenied | K::ReadOnlyFilesystem) {
        api::RESULTS_WRITE_DENIED
    } else if matches!(
        kind,
        K::NotFound
            | K::NetworkDown
            | K::NetworkUnreachable
            | K::HostUnreachable
            | K::StaleNetworkFileHandle
            | K::ConnectionAborted
            | K::ConnectionReset
            | K::BrokenPipe
            | K::TimedOut
    ) {
        api::RESULTS_WRITE_DISCONNECTED
    } else {
        api::RESULTS_WRITE
    }
}

/// The diagnostic of a file that cannot be opened, by the kind of the operating system's
/// error.
fn open_entry(kind: io::ErrorKind) -> &'static Entry {
    if kind == io::ErrorKind::NotFound {
        api::RESULTS_OPEN_NOT_FOUND
    } else if kind == io::ErrorKind::PermissionDenied {
        api::RESULTS_OPEN_DENIED
    } else {
        api::RESULTS_OPEN
    }
}

/// What a file of this content kind holds, in words.
fn content(kind: ContentKind) -> String {
    match kind {
        ContentKind::RESULTS => api::CONTENT_RESULTS.render(&[]),
        ContentKind::BLANK_STATE => api::CONTENT_BLANK_STATE.render(&[]),
        ContentKind(code) => api::CONTENT_UNKNOWN.render(&[("code", &code)]),
    }
}

/// Bytes as text: printable ASCII as is, everything else escaped, as `\x89`, `\r` or `\n`.
fn escaped(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| byte.escape_ascii().to_string())
        .collect()
}

/// How the results file at `file` ends, when the user should know: it was not closed, it is
/// damaged, or another program appended to it. `None` for a file that FormSim closed.
pub(crate) fn file_end(end: &FileEnd, ignored_bytes: u64, file: &Path) -> Option<Diagnostic> {
    let name = file.display().to_string();
    let note = match end {
        FileEnd::Closed => {
            if ignored_bytes == 0 {
                return None;
            }
            Diagnostic::warning(
                api::RESULTS_CHANGED,
                &[("file", &name), ("bytes", &ignored_bytes)],
            )
        }
        FileEnd::Cut => Diagnostic::warning(api::RESULTS_CUT, &[("file", &name)]),
        FileEnd::Damaged { offset, cause } => Diagnostic::warning(
            api::RESULTS_DAMAGED,
            &[("file", &name), ("offset", offset), ("cause", cause)],
        ),
        // FileEnd is #[non_exhaustive], so a later formsim-results may end a file in a way
        // that this crate does not know (ADR-0011).
        _ => Diagnostic::warning(api::RESULTS_END_UNKNOWN, &[("file", &name)]),
    };
    Some(note.in_file(file))
}
