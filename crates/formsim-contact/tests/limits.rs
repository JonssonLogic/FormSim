//! The reach of the initial check and the panics for an invalid thickness (FS-112, review
//! round 1).

mod common;

use common::{MASS, at_rest, plate, sphere};
use formsim_contact::{ContactForces, contact_pass, initial_penetrations};
use formsim_core::math::Vec3;

/// Criterion 8: the radius is infinite, not a few thicknesses. A node 50 mm below an open
/// plate (t0 = 1 mm), near its interior, is listed with the gap −50 − 0.5 = −50.5 mm, exactly
/// (the verifier's section 8 has the same node).
#[test]
fn a_node_far_behind_a_tool_is_listed() {
    let flat = plate(-10.0, -10.0, 20.0, 2, 0.0, true);
    let list = initial_penetrations(&[Vec3::new(-2.0, -3.0, -50.0)], 1.0, &[at_rest(&flat)]);
    assert_eq!(list.len(), 1, "{list:?}");
    assert_eq!(list[0].gap.to_bits(), (-50.5_f64).to_bits());
}

/// The same for the centre of a closed sphere of radius 1000 mm: the node is 1000 mm from the
/// surface, and the gap is −1000.5 mm to within the facets (cos of half a segment).
#[test]
fn the_centre_of_a_large_closed_tool_is_listed() {
    let ball = sphere(Vec3::zeros(), 1000.0, 12, 24);
    let list = initial_penetrations(&[Vec3::zeros()], 1.0, &[at_rest(&ball)]);
    assert_eq!(list.len(), 1, "{list:?}");
    assert!(list[0].gap < -900.0, "{list:?}");
}

fn pass_with(t0: f64) {
    let flat = plate(-10.0, -10.0, 20.0, 2, 0.0, true);
    let tools = [at_rest(&flat)];
    let mut forces = ContactForces::new(1, 1);
    let _ = contact_pass(
        &[Vec3::new(1.0, 2.0, 0.3)],
        &[MASS],
        t0,
        3e-7,
        &tools,
        &mut forces,
    );
}

fn initial_with(t0: f64) {
    let flat = plate(-10.0, -10.0, 20.0, 2, 0.0, true);
    let _ = initial_penetrations(&[Vec3::new(1.0, 2.0, 0.3)], t0, &[at_rest(&flat)]);
}

#[test]
#[should_panic(expected = "contact_pass:")]
fn a_negative_thickness_panics_in_the_pass() {
    pass_with(-1.0);
}

#[test]
#[should_panic(expected = "contact_pass:")]
fn an_infinite_thickness_panics_in_the_pass() {
    pass_with(f64::INFINITY);
}

#[test]
#[should_panic(expected = "contact_pass:")]
fn a_thickness_that_is_nan_panics_in_the_pass() {
    pass_with(f64::NAN);
}

#[test]
#[should_panic(expected = "initial_penetrations:")]
fn a_thickness_of_zero_panics_in_the_check() {
    initial_with(0.0);
}

#[test]
#[should_panic(expected = "initial_penetrations:")]
fn a_negative_thickness_panics_in_the_check() {
    initial_with(-1.0);
}

#[test]
#[should_panic(expected = "initial_penetrations:")]
fn a_thickness_that_is_nan_panics_in_the_check() {
    initial_with(f64::NAN);
}

/// The panic for a translation that is not finite names the first such tool.
#[test]
#[should_panic(expected = "contact_pass: the translation of tool 1 must be finite")]
fn the_translation_panic_names_the_tool() {
    use formsim_contact::ContactTool;
    let flat = plate(-10.0, -10.0, 20.0, 2, 0.0, true);
    let tools = [
        at_rest(&flat),
        ContactTool {
            surface: &flat,
            translation: Vec3::new(0.0, f64::NAN, 0.0),
        },
    ];
    let mut forces = ContactForces::new(1, 2);
    let _ = contact_pass(
        &[Vec3::new(1.0, 2.0, 0.3)],
        &[MASS],
        1.0,
        3e-7,
        &tools,
        &mut forces,
    );
}
