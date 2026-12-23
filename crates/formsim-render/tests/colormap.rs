//! The colormap and the fringe colour on the CPU: the colours the task's description gives,
//! which the shader also computes per pixel, and which the app's colour bar (FS-113) draws.

use formsim_render::{colormap, fringe_colour};

const BLUE: [f32; 3] = [0.0, 0.0, 1.0];
const CYAN: [f32; 3] = [0.0, 1.0, 1.0];
const GREEN: [f32; 3] = [0.0, 1.0, 0.0];
const YELLOW: [f32; 3] = [1.0, 1.0, 0.0];
const RED: [f32; 3] = [1.0, 0.0, 0.0];

fn assert_close(found: [f32; 3], expected: [f32; 3], what: &str) {
    assert!(
        (0..3).all(|k| (found[k] - expected[k]).abs() <= 1e-6),
        "{what}: {found:?}, expected {expected:?}"
    );
}

#[test]
#[ignore = "FS-109"]
fn the_five_stops() {
    assert_close(colormap(0.0), BLUE, "t = 0");
    assert_close(colormap(0.25), CYAN, "t = 0.25");
    assert_close(colormap(0.5), GREEN, "t = 0.5");
    assert_close(colormap(0.75), YELLOW, "t = 0.75");
    assert_close(colormap(1.0), RED, "t = 1");
}

/// Between two stops the sRGB components are interpolated linearly: halfway, the component
/// that changes is 0.5.
#[test]
#[ignore = "FS-109"]
fn between_the_stops_the_components_are_interpolated() {
    assert_close(colormap(0.125), [0.0, 0.5, 1.0], "t = 0.125");
    assert_close(colormap(0.375), [0.0, 1.0, 0.5], "t = 0.375");
    assert_close(colormap(0.625), [0.5, 1.0, 0.0], "t = 0.625");
    assert_close(colormap(0.875), [1.0, 0.5, 0.0], "t = 0.875");
    assert_close(colormap(0.1), [0.0, 0.4, 1.0], "t = 0.1");
    assert_close(colormap(0.95), [1.0, 0.2, 0.0], "t = 0.95");
}

#[test]
#[ignore = "FS-109"]
fn outside_zero_to_one_the_end_colours_and_nan_is_blue() {
    assert_close(colormap(-0.5), BLUE, "t = -0.5");
    assert_close(colormap(f32::NEG_INFINITY), BLUE, "t = -inf");
    assert_close(colormap(1.5), RED, "t = 1.5");
    assert_close(colormap(f32::INFINITY), RED, "t = inf");
    assert_close(colormap(f32::NAN), BLUE, "t = NaN");
}

#[test]
#[ignore = "FS-109"]
fn fringe_colour_normalises_the_value_to_the_range() {
    let range = (2.0, 6.0);
    assert_close(fringe_colour(2.0, range), BLUE, "the minimum");
    assert_close(fringe_colour(2.5, range), [0.0, 0.5, 1.0], "t = 0.125");
    assert_close(fringe_colour(4.0, range), GREEN, "t = 0.5");
    assert_close(fringe_colour(5.5, range), [1.0, 0.5, 0.0], "t = 0.875");
    assert_close(fringe_colour(6.0, range), RED, "the maximum");
    assert_close(fringe_colour(1.0, range), BLUE, "below the range");
    assert_close(fringe_colour(7.0, range), RED, "above the range");
}

/// A range with min = max, such as state 0's thinning range (0, 0): blue at or below it, red
/// above it.
#[test]
#[ignore = "FS-109"]
fn a_range_of_zero_width_is_a_step() {
    for (value, expected) in [(-1.0, BLUE), (0.0, BLUE), (1e-6, RED), (1.0, RED)] {
        assert_close(
            fringe_colour(value, (0.0, 0.0)),
            expected,
            &format!("{value} in (0, 0)"),
        );
    }
    for (value, expected) in [(4.0, BLUE), (5.0, BLUE), (5.5, RED)] {
        assert_close(
            fringe_colour(value, (5.0, 5.0)),
            expected,
            &format!("{value} in (5, 5)"),
        );
    }
}
