//! The panic hook of FS-284, in a test binary of its own: the hook is the process's, and a
//! panic in another test running at the same time would record its own location.

use std::sync::atomic::{AtomicBool, Ordering};

use formsim_app::panics;

/// Whether the hook that was set before `install_hook` ran.
static PREVIOUS_RAN: AtomicBool = AtomicBool::new(false);

#[test]
#[ignore = "FS-284"]
fn the_hook_records_the_location_and_calls_the_hook_set_before_it() {
    // The hook set before stands for Rust's default one, which prints the panic's message.
    std::panic::set_hook(Box::new(|_| PREVIOUS_RAN.store(true, Ordering::SeqCst)));
    panics::install_hook();
    assert_eq!(panics::take_location(), None, "no panic yet");

    // A panic on another thread, as in the loader's worker, whose payload the UI thread
    // resumes later without a hook.
    let line = line!() + 1;
    let worker = std::thread::spawn(|| panic!("on the worker"));
    let payload = worker.join().expect_err("the worker panicked");
    assert_eq!(panics::message(&*payload), "on the worker");
    let location = panics::take_location().expect("the hook recorded the location");
    assert!(
        location.starts_with(&format!("{}:{line}:", file!())),
        "{location} is not in {} at line {line}",
        file!()
    );
    assert!(
        PREVIOUS_RAN.load(Ordering::SeqCst),
        "the hook calls the hook set before it"
    );
    assert_eq!(panics::take_location(), None, "the location was taken out");
}
