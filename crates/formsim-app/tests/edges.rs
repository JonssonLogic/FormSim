//! Edges that the scaffold's tests leave open (FS-113, review round 1): each test fails a wrong
//! body that passes the scaffold's tests.

mod common;

use formsim_app::dialog::Dialog;
use formsim_app::viewer::AtEnd;

use common::End;

#[test]
fn stepping_does_not_wrap_even_with_repeat() {
    let mut viewer = common::viewer(&common::good_file("edges-step-wrap"));
    viewer.set_at_end(AtEnd::Wrap);
    viewer.set_current(2);
    viewer.step(1);
    assert_eq!(viewer.current(), 2, "next at the last state stays there");
    viewer.set_current(0);
    viewer.step(-1);
    assert_eq!(
        viewer.current(),
        0,
        "previous at the first state stays there"
    );
}

#[test]
fn a_huge_frame_time_keeps_the_animation_exact_with_repeat() {
    let mut viewer = common::viewer(&common::good_file("edges-huge-dt"));
    viewer.set_at_end(AtEnd::Wrap);
    // 2^127 s is 10 · 2^127 = 5 · 2^128 states, and 5 · 2^128 mod 3 = 2: from state 0 it
    // gives state 2, from state 1 state 0. The sum current + steps must not overflow.
    let dt = 2f64.powi(127);
    viewer.play();
    viewer.advance(dt);
    assert_eq!(viewer.current(), 2);
    viewer.set_current(1);
    viewer.play();
    viewer.advance(dt);
    assert_eq!(viewer.current(), 0);
    // The largest finite time leaves the part advanced in [0, 1): the animation goes on, and
    // 1/8 s is 1.25 states, one step.
    viewer.advance(f64::MAX);
    assert!(viewer.is_playing());
    let before = viewer.current();
    viewer.advance(0.125);
    assert_eq!(viewer.current(), (before + 1) % 3);
}

#[test]
fn a_huge_frame_time_stops_at_the_last_state_without_repeat() {
    let mut viewer = common::viewer(&common::good_file("edges-huge-dt-stop"));
    // From state 1, not 0: a sum current + steps that does not saturate overflows only from a
    // state past 0.
    viewer.set_current(1);
    viewer.play();
    viewer.advance(f64::MAX);
    assert_eq!(viewer.current(), 2);
    assert!(!viewer.is_playing());
}

#[test]
fn a_cut_file_without_a_complete_state_is_refused_with_no_note() {
    let path = common::file_path("edges-cut-no-state");
    common::write(&path, common::tools(), &[], End::Cut);
    let dialog = common::load(&path).expect_err("a file without a state has nothing to show");
    assert_eq!(dialog, Dialog::no_states(&path));
    assert_eq!(dialog.id, "app.load.no_states");
}

#[test]
fn a_pan_needs_a_view_with_a_width_too() {
    let mut viewer = common::viewer(&common::good_file("edges-pan-width"));
    viewer.fit((800, 600));
    let fitted = viewer.camera().expect("the good file can be framed");
    viewer.pan(80.0, 30.0, (0, 600));
    assert_eq!(viewer.camera(), Some(fitted));
    viewer.pan(80.0, 30.0, (800, 600));
    assert_ne!(viewer.camera(), Some(fitted));
}
