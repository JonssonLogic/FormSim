//! The view model on the good file: what it reports of each state (FS-113, criterion 1),
//! stepping and the animation (criterion 2), the fringe's range and the colour bar (criterion
//! 3), the labels, and the camera. Every file opens through the loader, on its worker thread.

mod common;

use formsim_app::viewer::{
    AtEnd, ColourBar, FIT_DIRECTION, ORBIT_RATE, PLAY_RATE, RangeMode, ZOOM_LIMIT, percent_label,
};
use formsim_render::{Camera, Values};

use common::{
    BOUNDS, DIE_TRIANGLES, DIE_VERTICES, ELEMENTS, GLOBAL_RANGE, NODAL, PUNCH_TRIANGLES,
    PUNCH_VERTICES, RANGES, STATE_BOUNDS, STATES, UNEVEN_BOUNDS, UNEVEN_ELEMENTS,
    UNEVEN_GLOBAL_RANGE, UNEVEN_NODAL, UNEVEN_RANGES, UNEVEN_STATE_BOUNDS, UNEVEN_TIMES,
    UNEVEN_TOOLS, moved, nodes_at, uneven_nodes_at,
};

#[test]
#[ignore = "FS-113"]
fn the_viewer_reports_each_state_its_range_and_its_tools() {
    let file = common::good_file("viewer-states");
    let viewer = common::viewer(&file);
    assert_eq!(viewer.path(), file);
    assert_eq!(viewer.n_states(), 3);
    assert!(viewer.dialogs().is_empty(), "{:?}", viewer.dialogs());
    let states = viewer.states();
    assert_eq!(states.len(), 3);
    for (k, state) in STATES.iter().enumerate() {
        assert_eq!(states[k].time, state.time, "state {k}");
        assert_eq!(states[k].range, Some(RANGES[k]), "state {k}");
        assert_eq!(states[k].bounds, Some(STATE_BOUNDS[k]), "state {k}");
        let scene = viewer
            .scene(k)
            .unwrap_or_else(|| panic!("state {k} of the good file can be drawn"));
        assert_eq!(scene.shell.positions, nodes_at(state), "state {k}");
        assert_eq!(scene.shell.quads, ELEMENTS.to_vec());
        assert_eq!(
            scene.shell.values,
            Some(Values::PerNode(NODAL[k].to_vec())),
            "state {k}"
        );
        // Each tool's mesh at the state's position of that tool, in the operation's order.
        assert_eq!(scene.tools.len(), 2);
        assert_eq!(
            scene.tools[0].positions,
            moved(&PUNCH_VERTICES, state.punch),
            "state {k}"
        );
        assert_eq!(scene.tools[0].triangles, PUNCH_TRIANGLES.to_vec());
        assert_eq!(
            scene.tools[1].positions,
            moved(&DIE_VERTICES, state.die),
            "state {k}"
        );
        assert_eq!(scene.tools[1].triangles, DIE_TRIANGLES.to_vec());
    }
    assert!(viewer.scene(3).is_none(), "there is no state 3");
    assert_eq!(viewer.global_range(), Some(GLOBAL_RANGE));
    assert_eq!(viewer.bounds(), Some(BOUNDS));
}

#[test]
#[ignore = "FS-113"]
fn the_range_is_over_the_nodes_weighted_by_area_and_over_every_state() {
    // The uneven file: three elements in a row, the middle one stretched in state 1, elements
    // that get thicker (in state 0 all of them, so that its range is below 0), both ends of
    // the range and the box's x maximum and z minimum in the middle state, its z maximum in
    // state 0, and no box that holds the origin: z above 0 and y below. common::UNEVEN_NODAL
    // has the thinning's working.
    let mut viewer = common::viewer(&common::uneven_file("viewer-uneven"));
    assert_eq!(viewer.n_states(), 3);
    assert!(viewer.dialogs().is_empty(), "{:?}", viewer.dialogs());
    for k in 0..3 {
        let state = &viewer.states()[k];
        assert_eq!(state.time, UNEVEN_TIMES[k], "state {k}");
        assert_eq!(state.range, Some(UNEVEN_RANGES[k]), "state {k}");
        assert_eq!(state.bounds, Some(UNEVEN_STATE_BOUNDS[k]), "state {k}");
        let scene = viewer
            .scene(k)
            .unwrap_or_else(|| panic!("state {k} of the uneven file can be drawn"));
        assert_eq!(scene.shell.positions, uneven_nodes_at(k), "state {k}");
        assert_eq!(scene.shell.quads, UNEVEN_ELEMENTS.to_vec());
        assert_eq!(
            scene.shell.values,
            Some(Values::PerNode(UNEVEN_NODAL[k].to_vec())),
            "state {k}"
        );
        assert_eq!(
            scene.tools[1].positions,
            moved(&DIE_VERTICES, UNEVEN_TOOLS[k][1]),
            "state {k}"
        );
    }
    assert_eq!(viewer.global_range(), Some(UNEVEN_GLOBAL_RANGE));
    assert_eq!(viewer.bounds(), Some(UNEVEN_BOUNDS));
    // The colour bar of the range over the states, at the last state, and of the last state's
    // own range: a thickening shows as a negative thinning.
    viewer.set_current(2);
    assert_eq!(
        viewer.colour_bar().map(|bar| (bar.min, bar.max)),
        Some(("-25.00 %".to_owned(), "37.50 %".to_owned()))
    );
    viewer.set_range_mode(RangeMode::PerState);
    assert_eq!(
        viewer.colour_bar().map(|bar| (bar.min, bar.max)),
        Some(("0.00 %".to_owned(), "18.75 %".to_owned()))
    );
}

#[test]
#[ignore = "FS-113"]
fn stepping_keeps_the_current_state_within_the_file_and_pauses() {
    let mut viewer = common::viewer(&common::good_file("viewer-step"));
    assert_eq!(viewer.current(), 0);
    assert!(!viewer.is_playing());
    assert_eq!(viewer.at_end(), AtEnd::Stop);
    viewer.step(1);
    assert_eq!(viewer.current(), 1);
    viewer.step(5);
    assert_eq!(viewer.current(), 2);
    viewer.step(-1);
    assert_eq!(viewer.current(), 1);
    viewer.step(-7);
    assert_eq!(viewer.current(), 0);
    viewer.step(isize::MAX);
    assert_eq!(viewer.current(), 2);
    viewer.step(isize::MIN);
    assert_eq!(viewer.current(), 0);
    // From a state past the first, the largest steps must not overflow either: current + delta
    // in isize overflows for isize::MAX once current is past 0, and delta.abs() overflows for
    // isize::MIN (debug builds panic on both).
    viewer.step(1);
    viewer.step(isize::MAX);
    assert_eq!(viewer.current(), 2);
    viewer.step(isize::MIN);
    assert_eq!(viewer.current(), 0);
    viewer.set_current(2);
    assert_eq!(viewer.current(), 2);
    viewer.set_current(usize::MAX);
    assert_eq!(viewer.current(), 2);
    viewer.set_current(0);
    assert_eq!(viewer.current(), 0);

    // The buttons and the slider pause the animation.
    viewer.play();
    assert!(viewer.is_playing());
    viewer.step(1);
    assert!(!viewer.is_playing());
    assert_eq!(viewer.current(), 1);
    viewer.play();
    viewer.set_current(0);
    assert!(!viewer.is_playing());
    assert_eq!(viewer.current(), 0);
}

#[test]
#[ignore = "FS-113"]
fn the_animation_moves_at_its_rate_and_stops_at_the_last_state() {
    // 10 states per second: 1/16 s is 0.625 states. The times are powers of 2, so the sums of
    // states are exact.
    assert_eq!(PLAY_RATE, 10.0);
    let mut viewer = common::viewer(&common::good_file("viewer-play"));
    viewer.advance(1.0);
    assert_eq!(viewer.current(), 0, "a paused animation does not move");
    viewer.play();
    viewer.advance(0.0625);
    assert_eq!(viewer.current(), 0);
    // Times that are not a finite number > 0 change nothing, not even the part advanced:
    // -1/32 s would take 0.3125 state from the 0.625 kept, and the next step would not come.
    for dt in [
        0.0,
        -1.0,
        -0.031_25,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        viewer.advance(dt);
    }
    assert_eq!(viewer.current(), 0);
    assert!(viewer.is_playing());
    viewer.advance(0.0625); // 1.25 states: one step, 0.25 kept
    assert_eq!(viewer.current(), 1);
    viewer.advance(0.125); // 0.25 + 1.25: one step, to the last state
    assert_eq!(viewer.current(), 2);
    assert!(
        !viewer.is_playing(),
        "the animation stops at the last state"
    );
    viewer.advance(1.0);
    assert_eq!(viewer.current(), 2);

    // Play at the last state starts again from state 0, and resets the part advanced: with the
    // 0.5 state kept from before, 0.625 more would make a step.
    viewer.play();
    assert_eq!(viewer.current(), 0);
    assert!(viewer.is_playing());
    viewer.advance(0.0625);
    assert_eq!(viewer.current(), 0);
    // A long frame stops at the last state too.
    viewer.advance(10.0);
    assert_eq!(viewer.current(), 2);
    assert!(!viewer.is_playing());

    // Pause keeps the state.
    viewer.set_current(0);
    viewer.play();
    viewer.advance(0.125);
    assert_eq!(viewer.current(), 1);
    viewer.pause();
    assert!(!viewer.is_playing());
    viewer.advance(1.0);
    assert_eq!(viewer.current(), 1);

    // Play after a pause resets the part advanced too (0.25 state was kept above), so the first
    // step comes 1/PLAY_RATE s after play.
    viewer.play();
    viewer.advance(0.093_75); // 0.9375 state: no step, though 0.25 + 0.9375 would make one
    assert_eq!(viewer.current(), 1);
    viewer.advance(0.007_812_5); // 0.078125 more: 1.015625, one step
    assert_eq!(viewer.current(), 2);
}

#[test]
#[ignore = "FS-113"]
fn with_repeat_the_animation_goes_on_from_the_first_state() {
    let mut viewer = common::viewer(&common::good_file("viewer-wrap"));
    viewer.set_at_end(AtEnd::Wrap);
    assert_eq!(viewer.at_end(), AtEnd::Wrap);
    viewer.play();
    viewer.advance(0.25); // 2.5 states: state 2, 0.5 kept
    assert_eq!(viewer.current(), 2);
    assert!(
        viewer.is_playing(),
        "with Wrap, the last state does not pause"
    );
    viewer.advance(0.0625); // 0.5 + 0.625: one step, past the last state to state 0
    assert_eq!(viewer.current(), 0);
    assert!(viewer.is_playing());
    viewer.advance(1.0); // 0.125 + 10: 10 steps, (0 + 10) mod 3 = 1
    assert_eq!(viewer.current(), 1);
    viewer.advance(1e6); // 0.125 + 10⁷: (1 + 10⁷) mod 3 = 2
    assert_eq!(viewer.current(), 2);
    assert!(viewer.is_playing());
    // Play at the last state starts from state 0 here too.
    viewer.pause();
    viewer.play();
    assert_eq!(viewer.current(), 0);
}

#[test]
#[ignore = "FS-113"]
fn a_file_of_one_state_stays_at_it() {
    let mut viewer = common::viewer(&common::one_state_file("viewer-one-state"));
    assert_eq!(viewer.n_states(), 1);
    // The range over all states is the one state's, (12.5, 25), which does not hold 0.
    assert_eq!(viewer.global_range(), Some(RANGES[1]));
    viewer.step(1);
    viewer.step(-1);
    assert_eq!(viewer.current(), 0);
    viewer.play();
    viewer.advance(1.0);
    assert_eq!(viewer.current(), 0);
    assert!(
        !viewer.is_playing(),
        "the only state is the last, where Stop pauses"
    );
    viewer.set_at_end(AtEnd::Wrap);
    viewer.play();
    viewer.advance(1.0);
    assert_eq!(viewer.current(), 0);
}

#[test]
#[ignore = "FS-113"]
fn the_colour_bar_shows_the_range_in_percent_per_state_or_over_all_states() {
    let mut viewer = common::viewer(&common::good_file("viewer-range"));
    let bar = |min: &str, max: &str, range: (f32, f32)| ColourBar {
        title: "Thinning".to_owned(),
        min: min.to_owned(),
        max: max.to_owned(),
        range,
    };
    assert_eq!(viewer.range_mode(), RangeMode::Global);
    for k in 0..3 {
        viewer.set_current(k);
        assert_eq!(viewer.range(), Some(GLOBAL_RANGE), "state {k}");
        assert_eq!(
            viewer.colour_bar(),
            Some(bar("0.00 %", "37.50 %", GLOBAL_RANGE)),
            "state {k}"
        );
    }
    viewer.set_range_mode(RangeMode::PerState);
    assert_eq!(viewer.range_mode(), RangeMode::PerState);
    let labels = [
        ("0.00 %", "0.00 %"),
        ("12.50 %", "25.00 %"),
        ("6.25 %", "37.50 %"),
    ];
    for k in 0..3 {
        viewer.set_current(k);
        assert_eq!(viewer.range(), Some(RANGES[k]), "state {k}");
        let (min, max) = labels[k];
        assert_eq!(
            viewer.colour_bar(),
            Some(bar(min, max, RANGES[k])),
            "state {k}"
        );
    }
    viewer.set_range_mode(RangeMode::Global);
    assert_eq!(viewer.range(), Some(GLOBAL_RANGE));
}

#[test]
#[ignore = "FS-113"]
fn thinning_labels_have_2_decimals_and_the_unit() {
    for (value, label) in [
        (12.5, "12.50 %"),
        (37.5, "37.50 %"),
        (0.0, "0.00 %"),
        (-0.0, "0.00 %"),
        (-0.004, "0.00 %"),
        (-1.25, "-1.25 %"),
        (6.254, "6.25 %"),
        (0.126, "0.13 %"),
        (100.0, "100.00 %"),
    ] {
        assert_eq!(percent_label(value), label, "{value:?}");
    }
    assert_eq!(
        ColourBar::new((-1.25, 6.254)),
        ColourBar {
            title: "Thinning".to_owned(),
            min: "-1.25 %".to_owned(),
            max: "6.25 %".to_owned(),
            range: (-1.25, 6.254),
        }
    );
}

#[test]
#[ignore = "FS-113"]
fn the_state_and_its_time_are_labelled_with_the_unit() {
    let mut viewer = common::viewer(&common::good_file("viewer-labels"));
    assert_eq!(viewer.state_label(), "State 1 of 3");
    assert_eq!(viewer.time_label(), "t = 0.0 s");
    viewer.set_current(1);
    assert_eq!(viewer.state_label(), "State 2 of 3");
    assert_eq!(viewer.time_label(), "t = 0.001 s");
}

#[test]
#[ignore = "FS-113"]
fn fit_frames_every_state_once_the_view_has_a_size() {
    let mut viewer = common::viewer(&common::good_file("viewer-fit"));
    assert_eq!(viewer.camera(), None);
    // Without a camera, orbit, pan and zoom do nothing.
    viewer.orbit(10.0, 10.0);
    viewer.pan(10.0, 10.0, (800, 600));
    viewer.zoom(2.0);
    assert_eq!(viewer.camera(), None);
    // A view with a side of 0, as a minimised window has, is not fitted: Camera::fit would
    // panic on its aspect.
    viewer.fit((0, 600));
    viewer.fit((800, 0));
    viewer.fit((0, 0));
    assert_eq!(viewer.camera(), None);
    viewer.fit((800, 600));
    let (min, max) = BOUNDS;
    assert_eq!(
        viewer.camera(),
        Some(Camera::fit(min, max, FIT_DIRECTION, 800.0 / 600.0))
    );
}

#[test]
#[ignore = "FS-113"]
fn the_mouse_orbits_pans_and_zooms_within_limits() {
    let mut viewer = common::viewer(&common::good_file("viewer-mouse"));
    viewer.fit((800, 600));
    let fitted = viewer.camera().expect("the good file can be framed");

    // A drag to the right turns the scene to the right: the eye moves to the left, so the yaw
    // decreases; a drag down raises the eye.
    let mut expected = fitted;
    expected.orbit(-12.0 * ORBIT_RATE, 5.0 * ORBIT_RATE);
    viewer.orbit(12.0, 5.0);
    assert_eq!(viewer.camera(), Some(expected));

    // The scene follows the mouse: the target moves the other way, in heights of the view.
    expected.pan(-80.0 / 600.0, 30.0 / 600.0);
    viewer.pan(80.0, 30.0, (800, 600));
    assert_eq!(viewer.camera(), Some(expected));
    viewer.pan(80.0, 30.0, (800, 0));
    assert_eq!(
        viewer.camera(),
        Some(expected),
        "a view with a side of 0 does not pan"
    );

    expected.zoom(2.0);
    viewer.zoom(2.0);
    assert_eq!(viewer.camera(), Some(expected));
    for factor in [0.0, -2.0, f32::NAN, f32::INFINITY] {
        viewer.zoom(factor);
    }
    assert_eq!(viewer.camera(), Some(expected));

    // The zoom stops at the fitted distance divided and multiplied by ZOOM_LIMIT.
    let distance =
        |viewer: &formsim_app::viewer::Viewer| viewer.camera().expect("the camera stays").distance;
    let close = |value: f32, expected: f32| (value / expected - 1.0).abs() < 1e-6;
    for _ in 0..100 {
        viewer.zoom(2.0);
    }
    assert!(
        close(distance(&viewer), fitted.distance / ZOOM_LIMIT),
        "{} is not the fitted distance {} / {ZOOM_LIMIT}",
        distance(&viewer),
        fitted.distance
    );
    for _ in 0..200 {
        viewer.zoom(0.5);
    }
    assert!(
        close(distance(&viewer), fitted.distance * ZOOM_LIMIT),
        "{} is not the fitted distance {} · {ZOOM_LIMIT}",
        distance(&viewer),
        fitted.distance
    );

    // A new fit starts again from the fitted view.
    viewer.fit((800, 600));
    assert_eq!(viewer.camera(), Some(fitted));

    // A fit in a view of another shape has its own distance, larger in a narrow view, and the
    // zoom's limits follow the last fit's distance.
    viewer.fit((400, 600));
    let narrow = viewer.camera().expect("the good file can be framed");
    let (min, max) = BOUNDS;
    assert_eq!(narrow, Camera::fit(min, max, FIT_DIRECTION, 400.0 / 600.0));
    assert!(narrow.distance > fitted.distance * 1.1, "{narrow:?}");
    for _ in 0..200 {
        viewer.zoom(0.5);
    }
    assert!(
        close(distance(&viewer), narrow.distance * ZOOM_LIMIT),
        "{} is not the last fitted distance {} · {ZOOM_LIMIT}",
        distance(&viewer),
        narrow.distance
    );
    for _ in 0..200 {
        viewer.zoom(2.0);
    }
    assert!(
        close(distance(&viewer), narrow.distance / ZOOM_LIMIT),
        "{} is not the last fitted distance {} / {ZOOM_LIMIT}",
        distance(&viewer),
        narrow.distance
    );
}
