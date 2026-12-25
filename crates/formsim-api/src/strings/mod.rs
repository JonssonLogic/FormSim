//! The string table: every user-facing string of FormSim, each with its message ID, in
//! sections, one file each (R-UX-04, ADR-0011).
//!
//! - [`api`]: the diagnostics and messages of this crate, `api.*`.
//! - [`cli`]: the command line's strings, `cli.*` (FS-108).
//! - [`app`]: the app's strings, `app.*` (FS-113).
//!
//! An [`Entry`] has an ID, an English text and, for a diagnostic, an English fix. Texts name
//! their values with placeholders such as `{element}`, which [`Entry::render`] fills in; `{{`
//! and `}}` stand for the braces themselves. Adding an entry is a compatible change; changing
//! or removing one is a contract change (ADR-0011). A translation can later replace the
//! table, entry by entry.

use std::fmt;

/// An entry's fix: `None` without one, `Some` with one.
macro_rules! fix {
    () => {
        None
    };
    ($fix:literal) => {
        Some($fix)
    };
}

/// A section of the table: one constant per entry, with the visibility given first, and
/// `ENTRIES`, every entry in the table's order.
macro_rules! section {
    ($vis:vis, $( $name:ident = $id:literal, $text:literal $(, fix: $fix:literal)? ; )*) => {
        $(
            #[doc = concat!("`", $id, "`")]
            $vis const $name: &$crate::strings::Entry = &$crate::strings::Entry {
                id: $id,
                text: $text,
                fix: fix!($($fix)?),
            };
        )*

        /// Every entry of the section, in the table's order.
        pub static ENTRIES: &[&$crate::strings::Entry] = &[$($name),*];
    };
}

pub mod api;
pub mod app;
pub mod cli;

/// An entry of the string table. Every section is in this crate, so only this crate builds
/// entries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Entry {
    /// The message ID: lowercase words joined by dots, starting with the section's name, such
    /// as `api.stl.not_found`.
    pub id: &'static str,
    /// The English text, with placeholders: a diagnostic's cause, a message, or a part of
    /// another entry's text.
    pub text: &'static str,
    /// The English fix of a diagnostic, with placeholders; `None` for other entries.
    pub fix: Option<&'static str>,
}

/// A placeholder's value: its name, without the braces, and what fills it in.
pub type Arg<'a> = (&'a str, &'a dyn fmt::Display);

impl Entry {
    /// The text, with each placeholder `{name}` replaced by the value of the argument of that
    /// name.
    ///
    /// # Panics
    ///
    /// In debug builds, if the text names a placeholder that `args` does not give, or has a
    /// brace that opens no placeholder. Release builds keep such text as it is.
    pub fn render(&self, args: &[Arg<'_>]) -> String {
        record(self.id);
        fill(self.text, args)
    }

    /// The fix, filled in as [`render`](Self::render) fills in the text; `None` for an entry
    /// without a fix.
    ///
    /// # Panics
    ///
    /// As [`render`](Self::render).
    pub fn render_fix(&self, args: &[Arg<'_>]) -> Option<String> {
        self.fix.map(|fix| fill(fix, args))
    }
}

/// `template` with its placeholders filled in from `args`.
fn fill(template: &str, args: &[Arg<'_>]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut rest = template;
    while let Some(i) = rest.find(['{', '}']) {
        out.push_str(&rest[..i]);
        let tail = &rest[i..];
        if tail.starts_with("{{") || tail.starts_with("}}") {
            out.push_str(&tail[..1]);
            rest = &tail[2..];
            continue;
        }
        let name_end = if tail.starts_with('{') {
            tail.find('}')
        } else {
            None
        };
        let Some(end) = name_end else {
            debug_assert!(false, "a lone brace in the string-table text {template:?}");
            out.push_str(&tail[..1]);
            rest = &tail[1..];
            continue;
        };
        let name = &tail[1..end];
        match args.iter().find(|(arg, _)| *arg == name) {
            Some((_, value)) => {
                use fmt::Write as _;
                // Writing to a String cannot fail.
                let _ = write!(out, "{value}");
            }
            None => {
                debug_assert!(false, "no value for {{{name}}} in {template:?}");
                out.push_str(&tail[..=end]);
            }
        }
        rest = &tail[end + 1..];
    }
    out.push_str(rest);
    out
}

/// A number as Rust's `{:?}` writes it: the shortest digits that read back as the same f64,
/// always with a decimal point or an exponent, such as `1.0`, `0.0025` or `7.85e-9`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Num(pub f64);

impl fmt::Display for Num {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

// The entries rendered on this thread since the last `take_used`, for the test that every
// entry of the API section is used (FS-111, criterion 2).
#[cfg(test)]
thread_local! {
    static USED: std::cell::RefCell<std::collections::BTreeSet<&'static str>> =
        const { std::cell::RefCell::new(std::collections::BTreeSet::new()) };
}

/// Notes that the entry `id` was rendered: in tests only.
fn record(id: &'static str) {
    #[cfg(test)]
    USED.with(|used| used.borrow_mut().insert(id));
    #[cfg(not(test))]
    let _ = id;
}

/// The IDs of the entries rendered on this thread since the last call.
#[cfg(test)]
pub(crate) fn take_used() -> std::collections::BTreeSet<&'static str> {
    USED.with(|used| std::mem::take(&mut *used.borrow_mut()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholders_are_filled_in_and_double_braces_kept() {
        let entry = Entry {
            id: "api.test",
            text: "element {element} at {time} s, {{not a placeholder}}",
            fix: Some("give {element} {{"),
        };
        let args: &[Arg<'_>] = &[("element", &7), ("time", &Num(0.5))];
        assert_eq!(
            entry.render(args),
            "element 7 at 0.5 s, {not a placeholder}"
        );
        assert_eq!(entry.render_fix(args).as_deref(), Some("give 7 {"));
    }

    #[test]
    fn a_value_may_hold_braces() {
        let entry = Entry {
            id: "api.test",
            text: "found {found}",
            fix: None,
        };
        assert_eq!(
            entry.render(&[("found", &"{\"a\": 1}")]),
            "found {\"a\": 1}"
        );
        assert_eq!(entry.render_fix(&[]), None);
    }

    #[test]
    #[should_panic(expected = "no value for {element}")]
    fn a_missing_value_panics_in_debug_builds() {
        let entry = Entry {
            id: "api.test",
            text: "element {element}",
            fix: None,
        };
        let _ = entry.render(&[]);
    }

    #[test]
    fn numbers_keep_every_digit_and_a_decimal_point() {
        assert_eq!(Num(1.0).to_string(), "1.0");
        assert_eq!(Num(7.85e-9).to_string(), "7.85e-9");
        assert_eq!(Num(f64::NAN).to_string(), "NaN");
    }
}
