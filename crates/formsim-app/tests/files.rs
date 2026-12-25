//! Files that the viewer refuses, opens with a note, or draws in part: a missing file, a file
//! that is not a results file and a file of another format version (FS-113, criterion 4), a
//! file without states and one whose blank has no nodes, a cut file (criterion 4, R-EXP-03),
//! and states whose positions or values are not finite (criterion 7). Every file opens through
//! the loader.

mod common;

use std::path::Path;

use formsim_api::{Results, Severity};
use formsim_app::dialog::Dialog;
use formsim_app::scene::summarise;
use formsim_app::viewer::RangeMode;
use formsim_results::ToolMesh as ToolRecord;

use common::{End, RANGES};

/// The dialog of a file that does not open, which must be the facade's diagnostic with its ID,
/// shown as formsim-api renders it from the API section: its cause and its fix, naming the
/// file.
#[track_caller]
fn refused(path: &Path, id: &str) -> Dialog {
    let dialog = common::load(path).expect_err("the file does not open");
    let diagnostic = Results::open(path).expect_err("the facade refuses the file too");
    assert_eq!(diagnostic.id, id);
    assert_eq!(dialog.id, id);
    assert_eq!(dialog.severity, Severity::Error);
    assert_eq!(dialog.message, diagnostic.to_string());
    assert!(dialog.message.contains(". Fix: "), "{dialog:?}");
    assert!(
        dialog.message.contains(&path.display().to_string()),
        "the message names the file: {dialog:?}"
    );
    dialog
}

#[test]
#[ignore = "FS-113"]
fn a_missing_file_is_refused_with_the_facades_dialog() {
    let path = common::missing_file("files-missing");
    let dialog = refused(&path, "api.results.open_not_found");
    assert_eq!(dialog.title(), "Error");
    assert_eq!(dialog.id_line(), "Message ID: api.results.open_not_found");
}

#[test]
#[ignore = "FS-113"]
fn a_file_that_is_not_a_results_file_is_refused() {
    refused(&common::text_file("files-text"), "api.results.not_formsim");
}

#[test]
#[ignore = "FS-113"]
fn a_file_of_another_format_version_is_refused() {
    let dialog = refused(
        &common::other_version_file("files-version"),
        "api.results.unsupported_version",
    );
    assert!(dialog.message.contains("version 7"), "{dialog:?}");
}

#[test]
#[ignore = "FS-113"]
fn a_file_without_states_is_refused_with_the_apps_dialog() {
    let path = common::no_states_file("files-no-states");
    let dialog = common::load(&path).expect_err("there is nothing to show");
    assert_eq!(dialog.id, "app.load.no_states");
    assert_eq!(dialog.severity, Severity::Error);
    assert_eq!(
        dialog.message,
        format!(
            "{} holds no states, so there is nothing to show: the run that wrote it stopped \
             before its first state, or the file is damaged. Fix: run the project again",
            path.display()
        )
    );
}

#[test]
#[ignore = "FS-113"]
fn a_file_whose_blank_has_no_nodes_is_refused() {
    let path = common::no_nodes_file("files-no-nodes");
    let dialog = common::load(&path).expect_err("there is nothing to show");
    assert_eq!(dialog.id, "app.load.no_nodes");
    assert_eq!(dialog.severity, Severity::Error);
    assert_eq!(
        dialog.message,
        format!(
            "{} holds a blank without nodes, so there is nothing to show: the results file is \
             damaged. Fix: run the simulation again, and report it as a bug in FormSim if it \
             happens again",
            path.display()
        )
    );
    // The format allows the file, and the summary of one of its states has nothing to draw:
    // the range of no values is undefined, and the box would hold only the tools.
    let results = Results::open(&path).expect("the format allows a blank without nodes");
    let state = results.state(1).expect("the file has 2 states");
    let summary = summarise(&state);
    assert_eq!(summary.time, 0.001);
    assert_eq!(summary.range, None);
    assert_eq!(summary.bounds, None);
}

#[test]
#[ignore = "FS-113"]
fn a_cut_file_opens_with_its_complete_states_and_a_note() {
    let path = common::cut_file("files-cut");
    let viewer = common::viewer(&path);
    assert_eq!(viewer.n_states(), 2);
    assert_eq!(viewer.states()[0].range, Some(RANGES[0]));
    assert_eq!(viewer.states()[1].range, Some(RANGES[1]));
    let note = Results::open(&path)
        .expect("a cut file opens")
        .note()
        .expect("a cut file has a note");
    assert_eq!(note.id, "api.results.cut");
    assert_eq!(
        viewer.dialogs(),
        [Dialog {
            id: "api.results.cut",
            severity: Severity::Warning,
            message: note.to_string(),
        }]
    );
    let dialog = &viewer.dialogs()[0];
    assert_eq!(dialog.title(), "Warning");
    assert!(
        dialog.message.contains(&path.display().to_string()),
        "{dialog:?}"
    );
}

#[test]
#[ignore = "FS-113"]
fn states_with_values_that_are_not_finite_are_not_drawn_and_a_dialog_says_so() {
    let path = common::not_finite_file("files-not-finite");
    let mut viewer = common::viewer(&path);
    assert_eq!(viewer.n_states(), 18);
    // Only the first and the last state can be drawn (common::not_finite_records lists what
    // is not finite in each of the others).
    let drawn: Vec<bool> = viewer.states().iter().map(|s| s.range.is_some()).collect();
    let expected: Vec<bool> = (0..18).map(|k| k == 0 || k == 17).collect();
    assert_eq!(drawn, expected);
    for (k, state) in viewer.states().iter().enumerate() {
        assert_eq!(state.bounds.is_some(), drawn[k], "state {k}");
        assert_eq!(viewer.scene(k).is_some(), drawn[k], "state {k}");
    }
    assert_eq!(viewer.states()[17].range, Some(RANGES[1]));
    // The range and the box come from the states that can be drawn, 0 and 17.
    assert_eq!(viewer.global_range(), Some((0.0, 25.0)));
    assert_eq!(
        viewer.bounds(),
        Some(([0.0, -0.5, -1.125], [2.0, 1.5, 1.0]))
    );
    // One dialog with the string table's ID, cause and fix: 16 of the 18 states, the first of
    // them the second state, at t = 0.001 s.
    assert_eq!(viewer.dialogs().len(), 1, "{:?}", viewer.dialogs());
    let dialog = &viewer.dialogs()[0];
    assert_eq!(dialog.id, "app.state.not_finite");
    assert_eq!(dialog.severity, Severity::Error);
    assert_eq!(
        dialog.message,
        "a position or a value is not finite in 16 of the 18 states, first in state 2 at \
         t = 0.001 s, so those states are not drawn: the run diverged, or the results file is \
         damaged. Fix: run the simulation again, and report it as a bug in FormSim if it \
         happens again"
    );

    // The global range shows at every state; a state's own range only where it is drawn.
    viewer.set_current(2);
    assert_eq!(viewer.range(), Some((0.0, 25.0)));
    viewer.set_range_mode(RangeMode::PerState);
    assert_eq!(viewer.range(), None);
    assert_eq!(viewer.colour_bar(), None);
    viewer.set_current(17);
    assert_eq!(viewer.range(), Some(RANGES[1]));
    // The time of every state shows as the file gives it.
    viewer.set_current(7);
    assert_eq!(viewer.time_label(), "t = NaN s");
    viewer.set_current(8);
    assert_eq!(viewer.time_label(), "t = inf s");
}

#[test]
#[ignore = "FS-113"]
fn a_single_state_that_is_not_finite_has_its_own_dialog() {
    // The good file with a NaN thickness in its middle state: one state of three is not
    // drawn, and its number, 2, is not the count, 3.
    let path = common::file_path("files-one-not-finite");
    let mut states = common::records();
    states[1].thickness[0] = f32::NAN;
    common::write(&path, common::tools(), &states, End::Finished);
    let viewer = common::viewer(&path);
    let drawn: Vec<bool> = viewer.states().iter().map(|s| s.range.is_some()).collect();
    assert_eq!(drawn, [true, false, true]);
    assert_eq!(viewer.dialogs().len(), 1, "{:?}", viewer.dialogs());
    let dialog = &viewer.dialogs()[0];
    assert_eq!(dialog.id, "app.state.not_finite_one");
    assert_eq!(dialog.severity, Severity::Error);
    assert_eq!(
        dialog.message,
        "a position or a value is not finite in state 2 of 3, at t = 0.001 s, so that state is \
         not drawn: the run diverged, or the results file is damaged. Fix: run the simulation \
         again, and report it as a bug in FormSim if it happens again"
    );
}

#[test]
#[ignore = "FS-113"]
fn the_note_comes_before_the_dialog_of_the_states() {
    let path = common::file_path("files-cut-not-finite");
    common::write(
        &path,
        common::tools(),
        &common::not_finite_records(),
        End::Cut,
    );
    let viewer = common::viewer(&path);
    let ids: Vec<&str> = viewer.dialogs().iter().map(|d| d.id).collect();
    assert_eq!(ids, ["api.results.cut", "app.state.not_finite"]);
}

#[test]
#[ignore = "FS-113"]
fn a_tool_that_is_not_finite_leaves_nothing_to_draw() {
    // The die is in every state, so no state can be drawn: a vertex of +∞, one of NaN, and a
    // finite vertex whose sum with the die's finite position overflows f32 in the scene
    // (f32::MAX + f32::MAX = +∞).
    type Case = (&'static str, fn(&mut ToolRecord), f32);
    let cases: [Case; 4] = [
        ("infinite", |die| die.vertices[1][0] = f32::INFINITY, 0.0),
        ("nan", |die| die.vertices[1][0] = f32::NAN, 0.0),
        ("overflow", |die| die.vertices[1][0] = f32::MAX, f32::MAX),
        // A die without vertices draws nothing, but its position is a value of the state.
        (
            "no-vertices",
            |die| {
                die.vertices.clear();
                die.triangles.clear();
            },
            f32::NAN,
        ),
    ];
    for (case, change, die_x) in cases {
        let path = common::die_file(&format!("files-die-{case}"), change, die_x);
        let mut viewer = common::viewer(&path);
        assert_eq!(viewer.n_states(), 2, "{case}");
        for (k, state) in viewer.states().iter().enumerate() {
            assert_eq!(
                (state.range, state.bounds),
                (None, None),
                "{case}: state {k}"
            );
            assert!(viewer.scene(k).is_none(), "{case}: state {k}");
        }
        assert_eq!(viewer.global_range(), None, "{case}");
        assert_eq!(viewer.bounds(), None, "{case}");
        assert_eq!(viewer.range(), None, "{case}");
        assert_eq!(viewer.colour_bar(), None, "{case}");
        assert_eq!(viewer.dialogs().len(), 1, "{case}: {:?}", viewer.dialogs());
        let dialog = &viewer.dialogs()[0];
        assert_eq!(dialog.id, "app.state.not_finite", "{case}");
        assert!(
            dialog
                .message
                .contains("in 2 of the 2 states, first in state 1 at t = 0.0 s"),
            "{case}: {dialog:?}"
        );
        // Nothing to frame: fit leaves the camera out, where Camera::fit would panic on the
        // infinite bounds of an empty scene.
        viewer.fit((800, 600));
        assert_eq!(viewer.camera(), None, "{case}");
    }
}
