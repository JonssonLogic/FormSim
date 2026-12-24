//! The orbit camera, in pure math: Camera::fit (AC #6), orbit, pan, zoom and project. No GPU.

mod common;

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

use common::panic_message;
use formsim_render::{Camera, FIT_FOV_Y};

/// A box away from the origin and of unequal sides, so that a fit that centres the origin, or
/// a corner, or ignores one axis, is off.
const BOX_MIN: [f32; 3] = [-3.0, 1.0, 0.5];
const BOX_MAX: [f32; 3] = [7.0, 4.0, 2.5];

fn centre() -> [f32; 3] {
    std::array::from_fn(|k| (BOX_MIN[k] + BOX_MAX[k]) / 2.0)
}

fn corners() -> Vec<[f32; 3]> {
    (0..8)
        .map(|c| {
            std::array::from_fn(|k| {
                if c & (1 << k) == 0 {
                    BOX_MIN[k]
                } else {
                    BOX_MAX[k]
                }
            })
        })
        .collect()
}

/// An image size of the given aspect ratio, 301 pixels high.
fn size_for(aspect: f32) -> (u32, u32) {
    ((301.0 * aspect).round() as u32, 301)
}

/// The directions of AC #6; +Z, from below, which `fit` treats as it does −Z; and two that are
/// not along an axis or a diagonal.
const DIRECTIONS: [[f32; 3]; 5] = [
    [0.0, 0.0, -1.0],
    [1.0, 1.0, 1.0],
    [0.0, 0.0, 2.0],
    [-1.0, 0.3, 0.2],
    [0.0, 2.0, -0.5],
];

/// AC #6's aspect ratios 1 and 2, and 0.5: a portrait viewport, where the horizontal field of
/// view is the narrower, so a fit that ignores the aspect ratio leaves the box outside.
const ASPECTS: [f32; 3] = [1.0, 2.0, 0.5];

/// Verifies AC #6: the box's centre at the image centre within one pixel, and the whole box
/// inside the image.
#[test]
fn fit_centres_the_box_and_keeps_all_of_it_in_the_image() {
    for direction in DIRECTIONS {
        for aspect in ASPECTS {
            let size = size_for(aspect);
            let camera = Camera::fit(BOX_MIN, BOX_MAX, direction, aspect);
            let what = format!("direction {direction:?}, aspect {aspect}");
            let [x, y] = camera
                .project(centre(), size)
                .unwrap_or_else(|| panic!("{what}: the centre is not in view"));
            let (cx, cy) = (size.0 as f32 / 2.0, size.1 as f32 / 2.0);
            assert!(
                (x - cx).abs() <= 1.0 && (y - cy).abs() <= 1.0,
                "{what}: the centre projects to ({x}, {y}), the image centre is ({cx}, {cy})"
            );
            for corner in corners() {
                let [x, y] = camera
                    .project(corner, size)
                    .unwrap_or_else(|| panic!("{what}: corner {corner:?} is not in view"));
                assert!(
                    (0.0..=size.0 as f32).contains(&x) && (0.0..=size.1 as f32).contains(&y),
                    "{what}: corner {corner:?} projects to ({x}, {y}), outside {size:?}"
                );
            }
        }
    }
}

/// The fields that fit sets: the target at the centre, FIT_FOV_Y, yaw and pitch from the
/// direction, with yaw = −π/2 along ±Z (where atan2(−0, −0) would give −π along +Z), and the
/// distance ρ / sin α of its doc comment.
#[test]
fn fit_sets_the_documented_fields() {
    for direction in DIRECTIONS {
        for aspect in ASPECTS {
            let camera = Camera::fit(BOX_MIN, BOX_MAX, direction, aspect);
            let what = format!("direction {direction:?}, aspect {aspect}");
            assert_eq!(camera.target, centre(), "{what}");
            assert_eq!(camera.fov_y, FIT_FOV_Y, "{what}");
            // Computed here in f64, from the doc comment.
            let d: Vec<f64> = direction.iter().map(|&c| f64::from(c)).collect();
            let length = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            let b = [-d[0] / length, -d[1] / length, -d[2] / length];
            let pitch = b[2].asin();
            assert!(
                (f64::from(camera.pitch) - pitch).abs() <= 1e-6,
                "{what}: pitch {} where asin(b_z) = {pitch}",
                camera.pitch
            );
            if b[0] != 0.0 || b[1] != 0.0 {
                let yaw = b[1].atan2(b[0]);
                assert!(
                    (f64::from(camera.yaw) - yaw).abs() <= 1e-6,
                    "{what}: yaw {} where atan2(b_y, b_x) = {yaw}",
                    camera.yaw
                );
            } else {
                assert_eq!(camera.yaw, -FRAC_PI_2, "{what}: the yaw along Z");
            }
            let sides: Vec<f64> = (0..3)
                .map(|k| f64::from(BOX_MAX[k]) - f64::from(BOX_MIN[k]))
                .collect();
            let radius =
                (sides[0] * sides[0] + sides[1] * sides[1] + sides[2] * sides[2]).sqrt() / 2.0;
            let half_y = f64::from(FIT_FOV_Y) / 2.0;
            let half_x = (f64::from(aspect) * half_y.tan()).atan();
            let distance = radius / half_y.min(half_x).sin();
            assert!(
                (f64::from(camera.distance) - distance).abs() <= 1e-5 * distance,
                "{what}: distance {} where ρ / sin α = {distance}",
                camera.distance
            );
        }
    }
}

/// Seen along −Z the camera looks straight down, with +X to the right and +Y up: the doc
/// comment's yaw = −π/2 for a direction along Z. A mirrored image, or one turned by 90°, fails.
#[test]
fn the_top_view_has_x_to_the_right_and_y_up() {
    let size = (301, 301);
    let camera = Camera::fit(BOX_MIN, BOX_MAX, [0.0, 0.0, -1.0], 1.0);
    assert_eq!(camera.yaw, -FRAC_PI_2);
    assert_eq!(camera.pitch, FRAC_PI_2);
    let c = centre();
    let at = |dx: f32, dy: f32| {
        camera
            .project([c[0] + dx, c[1] + dy, c[2]], size)
            .expect("in view")
    };
    let [x0, y0] = at(0.0, 0.0);
    let [xr, yr] = at(1.0, 0.0);
    let [xu, yu] = at(0.0, 1.0);
    assert!(
        xr > x0 + 10.0 && (yr - y0).abs() < 0.5,
        "+X: ({xr}, {yr}) from ({x0}, {y0})"
    );
    assert!(
        yu < y0 - 10.0 && (xu - x0).abs() < 0.5,
        "+Y: ({xu}, {yu}) from ({x0}, {y0})"
    );
}

/// A box of size 0, a point, is framed as a sphere of radius 1 mm.
#[test]
fn a_point_is_framed_as_a_sphere_of_one_millimetre() {
    let p = [5.0, -2.0, 3.0];
    let camera = Camera::fit(p, p, [0.0, 1.0, 0.0], 1.0);
    let expected = 1.0 / (f64::from(FIT_FOV_Y) / 2.0).sin();
    assert!(
        (f64::from(camera.distance) - expected).abs() <= 1e-5 * expected,
        "distance {}",
        camera.distance
    );
    assert_eq!(camera.target, p);
}

#[test]
#[should_panic(expected = "direction")]
fn fit_rejects_a_zero_direction() {
    let _ = Camera::fit(BOX_MIN, BOX_MAX, [0.0, 0.0, 0.0], 1.0);
}

/// A box or a direction with a component that is NaN or infinite: "finite".
#[test]
fn fit_rejects_a_box_or_a_direction_that_is_not_finite() {
    let cases = [
        (BOX_MIN, [f32::NAN, 1.0, 1.0], [0.0, 0.0, -1.0]),
        ([0.0, f32::NEG_INFINITY, 0.0], BOX_MAX, [0.0, 0.0, -1.0]),
        (BOX_MIN, BOX_MAX, [f32::NAN, 0.0, -1.0]),
        (BOX_MIN, BOX_MAX, [f32::INFINITY, 0.0, 0.0]),
    ];
    for (min, max, direction) in cases {
        let message = panic_message(|| {
            let _ = Camera::fit(min, max, direction, 1.0);
        });
        assert!(
            message.as_deref().is_some_and(|m| m.contains("finite")),
            "min {min:?}, max {max:?}, direction {direction:?}: {message:?}"
        );
    }
}

/// An aspect ratio that is not a finite number > 0: "aspect".
#[test]
fn fit_rejects_an_aspect_ratio_that_is_not_a_finite_number_above_zero() {
    for aspect in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        let message = panic_message(|| {
            let _ = Camera::fit(BOX_MIN, BOX_MAX, [0.0, 0.0, -1.0], aspect);
        });
        assert!(
            message.as_deref().is_some_and(|m| m.contains("aspect")),
            "aspect {aspect}: {message:?}"
        );
    }
}

fn camera() -> Camera {
    Camera {
        target: [1.0, 2.0, 3.0],
        distance: 10.0,
        yaw: 0.3,
        pitch: 0.2,
        fov_y: FRAC_PI_4,
    }
}

/// Orbit adds to yaw and pitch, clamps the pitch at ±π/2, and ignores deltas that are not
/// finite.
#[test]
fn orbit_turns_the_eye_and_clamps_the_pitch() {
    let mut c = camera();
    c.orbit(0.5, -0.1);
    assert!(
        (c.yaw - 0.8).abs() < 1e-6 && (c.pitch - 0.1).abs() < 1e-6,
        "{c:?}"
    );
    assert_eq!((c.target, c.distance), (camera().target, camera().distance));
    c.orbit(0.0, 3.0);
    assert_eq!(c.pitch, FRAC_PI_2);
    c.orbit(0.0, -5.0);
    assert_eq!(c.pitch, -FRAC_PI_2);
    c.orbit(7.0, 0.0);
    assert!((c.yaw - 7.8).abs() < 1e-5, "yaw is not wrapped: {}", c.yaw);
    let before = c;
    c.orbit(f32::NAN, 0.1);
    c.orbit(0.1, f32::INFINITY);
    assert_eq!(c, before);
}

/// The target stays at the image centre while the camera orbits.
#[test]
fn the_target_stays_at_the_centre_while_orbiting() {
    let size = (201, 101);
    let mut c = camera();
    for _ in 0..12 {
        c.orbit(0.7, 0.25);
        let [x, y] = c.project(c.target, size).expect("the target is in view");
        assert!(
            (x - 100.5).abs() < 0.01 && (y - 50.5).abs() < 0.01,
            "{c:?}: ({x}, {y})"
        );
    }
}

/// Pan moves the scene the other way on the screen: by a quarter of the image's height for
/// pan(0.25, 0) and pan(0, 0.25), to the left and down.
#[test]
fn pan_moves_the_scene_by_fractions_of_the_view_height() {
    let size = (301, 201);
    let old = camera();
    let mut c = old;
    c.pan(0.25, 0.0);
    let [x, y] = c.project(old.target, size).expect("in view");
    assert!(
        (x - (150.5 - 0.25 * 201.0)).abs() < 0.05 && (y - 100.5).abs() < 0.05,
        "after pan(0.25, 0): ({x}, {y})"
    );
    let mut c = old;
    c.pan(0.0, 0.25);
    let [x, y] = c.project(old.target, size).expect("in view");
    assert!(
        (x - 150.5).abs() < 0.05 && (y - (100.5 + 0.25 * 201.0)).abs() < 0.05,
        "after pan(0, 0.25): ({x}, {y})"
    );
    assert_eq!(
        (c.distance, c.yaw, c.pitch),
        (old.distance, old.yaw, old.pitch)
    );
    let mut c = old;
    c.pan(f32::NAN, 0.0);
    c.pan(0.0, f32::NEG_INFINITY);
    assert_eq!(c, old);
}

/// Zoom divides the distance by the factor, and ignores a factor that is not finite and > 0.
#[test]
fn zoom_divides_the_distance() {
    let mut c = camera();
    c.zoom(2.0);
    assert_eq!(c.distance, 5.0);
    c.zoom(0.5);
    assert_eq!(c.distance, 10.0);
    for factor in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        c.zoom(factor);
        assert_eq!(c.distance, 10.0, "factor {factor}");
    }
    assert_eq!(
        (c.target, c.yaw, c.pitch),
        (camera().target, camera().yaw, camera().pitch)
    );
}

/// A point behind the eye is not in view.
#[test]
fn a_point_behind_the_eye_projects_to_none() {
    let c = Camera {
        target: [0.0, 0.0, 0.0],
        distance: 10.0,
        yaw: 0.0,
        pitch: 0.0,
        fov_y: FRAC_PI_4,
    };
    // The eye is at (10, 0, 0), looking along −X.
    assert!(c.project([0.0, 0.0, 0.0], (100, 100)).is_some());
    assert_eq!(c.project([20.0, 0.0, 0.0], (100, 100)), None);
}

/// `project` is `None` outside the planes the renderer clips at, the near plane at
/// distance/100 and the far plane at distance·100: a point in front of the eye but nearer than
/// the near plane, or beyond the far plane, is not drawn, so it has no place in the image.
#[test]
fn a_point_outside_the_near_and_far_planes_projects_to_none() {
    let c = Camera {
        target: [0.0, 0.0, 0.0],
        distance: 10.0,
        yaw: 0.0,
        pitch: 0.0,
        fov_y: FRAC_PI_4,
    };
    // The eye is at (10, 0, 0), looking along −X: near plane at x = 9.9, far plane at
    // x = −990.
    let size = (100, 100);
    assert!(c.project([9.89, 0.0, 0.0], size).is_some());
    assert_eq!(c.project([9.95, 0.0, 0.0], size), None);
    assert!(c.project([-980.0, 0.0, 0.0], size).is_some());
    assert_eq!(c.project([-1000.0, 0.0, 0.0], size), None);
}

/// A point to the camera's right is on the right of the image, and one above it above the
/// centre, at yaw 0 and pitch 0 where right is +Y and up is +Z: the sign of each axis. Then
/// with a yaw of 90° right is −X, and with a pitch the up vector tilts: u = (0, −sin p, cos p).
#[test]
fn right_and_up_follow_the_cameras_axes() {
    let size = (200, 200);
    let c = Camera {
        target: [0.0, 0.0, 0.0],
        distance: 10.0,
        yaw: 0.0,
        pitch: 0.0,
        fov_y: FRAC_PI_4,
    };
    let [x, y] = c.project([0.0, 1.0, 0.0], size).expect("in view");
    assert!(x > 100.0 + 5.0 && (y - 100.0).abs() < 1e-3, "({x}, {y})");
    let [x, y] = c.project([0.0, 0.0, 1.0], size).expect("in view");
    assert!(y < 100.0 - 5.0 && (x - 100.0).abs() < 1e-3, "({x}, {y})");
    // Turned by 90° about Z, the eye is at +Y, and right is −X.
    let c = Camera {
        yaw: FRAC_PI_2,
        ..c
    };
    let [x, y] = c.project([-1.0, 0.0, 0.0], size).expect("in view");
    assert!(x > 100.0 + 5.0 && (y - 100.0).abs() < 1e-3, "({x}, {y})");
    // With a pitch of 0.4 the eye is above the horizon, and the up vector tilts away from it:
    // at yaw 0, u = (−sin p, 0, cos p); at yaw 90°, u = (0, −sin p, cos p). Either lands
    // straight above the centre.
    let (s, k) = 0.4_f32.sin_cos();
    for (yaw, up) in [(0.0, [-s, 0.0, k]), (FRAC_PI_2, [0.0, -s, k])] {
        let c = Camera {
            yaw,
            pitch: 0.4,
            ..c
        };
        let [x, y] = c.project(up, size).expect("in view");
        assert!(
            y < 100.0 - 5.0 && (x - 100.0).abs() < 1e-2,
            "yaw {yaw}: ({x}, {y})"
        );
    }
}
