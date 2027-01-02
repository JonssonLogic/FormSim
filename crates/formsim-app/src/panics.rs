//! Panics in the app (FS-284): the hook that records where a panic happened, and the text of a
//! panic's payload. [`run`](crate::app::run) shows a panic in the system's message box with
//! [`Dialog::internal_error`](crate::dialog::Dialog::internal_error): a release build has no
//! console (`windows_subsystem = "windows"` in `main.rs`, the owner's decision of 2026-12-26),
//! so the box is the only place a panic shows, and it names the panic's location (the owner's
//! decision of 2026-12-27).

use std::any::Any;

/// Sets the process's panic hook: it records the panic's location (`file:line:column`, as
/// `std::panic::Location` displays it) for [`take_location`], then calls the hook that was set
/// before it, so that a debug build still prints Rust's own panic message to the console. A
/// panic on any thread records its location, also one whose payload the loader later resumes
/// on the UI thread (`resume_unwind` runs no hook). [`run`](crate::app::run) calls it once,
/// before eframe starts.
pub fn install_hook() {
    todo!("FS-284: the panic hook that records the location")
}

/// The location that the hook of [`install_hook`] recorded for the last panic, taken out, so
/// that a second call gives `None`; `None` too if no panic has happened since the hook was set
/// or since the last call, or if the hook was not set. The last panic is the last on any
/// thread: one on another thread between a panic and this call replaces its location (rare,
/// and accepted: the app's only other thread is the loader's worker).
pub fn take_location() -> Option<String> {
    todo!("FS-284: the last panic's location")
}

/// The text of a panic's payload: a `&str` or a `String` as it is, line breaks included; any
/// other payload gets [`INTERNAL_PANIC_NO_MESSAGE`](formsim_api::strings::app::INTERNAL_PANIC_NO_MESSAGE)'s
/// text.
pub fn message(payload: &(dyn Any + Send)) -> String {
    let _ = payload;
    todo!("FS-284: the text of a panic's payload")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "FS-284"]
    fn the_message_is_the_payloads_text_or_a_text_for_another_payload() {
        let literal = std::panic::catch_unwind(|| panic!("a literal")).expect_err("it panics");
        assert!(literal.is::<&str>(), "a literal's payload is a &str");
        assert_eq!(message(&*literal), "a literal");
        // A value known only at run time, since rustc writes literal arguments into the format
        // string, and the payload of a panic without other arguments is a &str.
        let lines = String::from("lines");
        let formatted =
            std::panic::catch_unwind(|| panic!("formatted and\n{lines}")).expect_err("it panics");
        assert!(formatted.is::<String>(), "a formatted payload is a String");
        assert_eq!(message(&*formatted), "formatted and\nlines");
        let other =
            std::panic::catch_unwind(|| std::panic::panic_any(42_u32)).expect_err("it panics");
        assert_eq!(message(&*other), "a panic without a message");
    }
}
