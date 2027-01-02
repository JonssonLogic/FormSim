//! The outcome of a run with the panic hook of FS-284, in a test binary of its own: the hook is
//! the process's, and a panic in another test running at the same time would record its own
//! location.

use std::sync::atomic::AtomicBool;

use formsim_api::strings::app;
use formsim_app::app::run_outcome;
use formsim_app::panics;

#[test]
#[ignore = "FS-284"]
fn a_panic_out_of_the_event_loop_gives_its_message_and_location() {
    panics::install_hook();
    let running = AtomicBool::new(false);
    let line = line!() + 1;
    let outcome = run_outcome(|| panic!("the event loop stopped"), &running);
    let Err(Some(dialog)) = outcome else {
        panic!("a panic gives a dialog, not {outcome:?}");
    };
    assert_eq!(dialog.id, app::INTERNAL_PANIC.id);
    let location = format!("({}:{line}:", file!());
    assert!(
        dialog
            .message
            .starts_with("FormSim stopped at an internal error: the event loop stopped ")
            && dialog.message.contains(&location),
        "{} does not name the panic's message and {location}",
        dialog.message
    );
    assert_eq!(
        panics::take_location(),
        None,
        "the outcome took the location"
    );
}
