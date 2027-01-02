---
id: FS-295
title: >-
  Renderer: a camera for CAD navigation: free rotation about any point,
  orthographic and standard views, and picking
status: To Do
assignee: []
created_date: '2026-12-27T10:26:28Z'
updated_date: '2027-01-02T11:46:41Z'
labels:
  - tier-a
  - lane-results
milestone: m-4
dependencies:
  - FS-113
ordinal: 295000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Split from FS-292 on 2026-12-27: the viewer's navigation as in CAD programs (the owner's decisions of 2026-12-26, in FS-292) needs a new camera in formsim-render first. Today's `Camera` (`crates/formsim-render/src/camera.rs`) is a turntable orbit: public fields `target`, `distance`, `yaw`, `pitch` (clamped to ±90°) and `fov_y`, always a perspective, with the near and far planes at distance/100 and distance·100. FS-292's decisions need a camera that turns freely about any point, shows an orthographic view or a perspective, fits without turning, has the seven standard views, gives the ray through a pixel for picking, and keeps the whole scene in its depth range at any zoom and far from the origin. This task makes that camera and the picking, and moves the renderer and the app onto it without changing what the app does; FS-292 then changes the app's navigation.

**Requirements:** R-UX-05 (the navigation, whose wording the owner approved on 2026-12-27; SPEC.md in #49; FS-292 and this task).

**Owned paths:** `crates/formsim-render/src/camera.rs`; `crates/formsim-render/src/mesh.rs` (only `pick`); `crates/formsim-render/src/renderer.rs` and `offscreen.rs` (only where they build the view-projection matrix); `crates/formsim-render/src/lib.rs` (the exports); the renderer's tests that use the camera (`tests/camera.rs`, `tests/pixels.rs`, `tests/formats.rs`, `tests/common/`); `crates/formsim-app/src/viewer.rs` and `app.rs`, only to use the new camera with today's behaviour; `crates/formsim-app/tests/` where they build cameras; `CHANGELOG.md` (one line). The app's changes are what the new interface forces; the task stays within about 500 changed lines without tests.

**Contracts:** none. The camera is not a contract (workflow.md, "Contracts and decisions"), but FS-292's scaffold builds on the interface below: change a signature only with the orchestrator.

**Interface:** the camera's fields become private, so that the form of the orientation (a unit quaternion or an orthonormal matrix) is the implementer's choice.

```rust
pub enum Projection { Orthographic, Perspective } // Perspective: the vertical field of view FIT_FOV_Y
pub enum StandardView { Front, Back, Left, Right, Top, Bottom, Isometric }
pub struct Ray { pub origin: [f32; 3], pub direction: [f32; 3], pub min_t: f32 }

impl Camera {
    /// The view's orientation, then `fit` of the box from min to max.
    pub fn standard(view: StandardView, projection: Projection, min: [f32; 3], max: [f32; 3], aspect: f32) -> Camera;
    pub fn fit(&mut self, min: [f32; 3], max: [f32; 3], aspect: f32);
    pub fn projection(&self) -> Projection;
    pub fn set_projection(&mut self, projection: Projection);
    pub fn target(&self) -> [f32; 3];
    pub fn axes(&self) -> [[f32; 3]; 3]; // right r, up u, back b (from the target toward the eye)
    pub fn height(&self) -> f32;         // the view's height in the plane through the target, in mm
    pub fn rotate(&mut self, centre: [f32; 3], right: f32, down: f32);
    pub fn pan(&mut self, delta: [f32; 2], size: (u32, u32), at: [f32; 3]);
    pub fn zoom(&mut self, factor: f32, at: [f32; 3]);
    pub fn ray(&self, pixel: [f32; 2], size: (u32, u32)) -> Ray;
    pub fn project(&self, point: [f32; 3], size: (u32, u32)) -> Option<[f32; 2]>;
    pub fn view_projection(&self, aspect: f32, bounds: ([f32; 3], [f32; 3])) -> [[f32; 4]; 4];
}
impl ShellMesh { pub fn pick(&self, ray: &Ray) -> Option<f32>; }
impl ToolMesh { pub fn pick(&self, ray: &Ray) -> Option<f32>; }
```

**What each part does:**

1. **Axes:** r, u and b are orthonormal and right-handed (r × u = b). The standard views, by the direction the camera looks and its r and u: Front along +Y (r = +X, u = +Z); Back along −Y (r = −X, u = +Z); Left along +X (r = −Y, u = +Z); Right along −X (r = +Y, u = +Z); Top along −Z (r = +X, u = +Y; FS-292, decision 7); Bottom along +Z (r = +X, u = −Y); Isometric along (1, 1, −1)/√3, the app's `FIT_DIRECTION` today (r = (1, −1, 0)/√2, u = (1, 1, 2)/√6). These are SOLIDWORKS's views with its Y up turned to FormSim's Z up, apart from Isometric, which the owner set to the view a file opens in.
2. **`fit`** keeps the orientation and the projection: the target becomes the box's centre, and the height makes the box's bounding sphere, of radius ρ = |max − min|/2, touch the narrower side of the view (orthographic: height = 2ρ·max(1, 1/aspect); perspective: today's distance ρ/sin α at the field of view `FIT_FOV_Y`). A box of size 0 is a sphere of radius 1 mm, as today. The same non-finite input and aspect that panic in today's `fit` panic here, with today's messages.
3. **`rotate(centre, right, down)`** turns the scene about the screen's vertical axis through `centre` by `right` radians (positive: the scene's near side moves right on the screen), then about the screen's horizontal axis through `centre` by `down` radians (positive: the near side moves down). The eye and the target turn with the axes, so `centre`'s image stays where it is, in both projections. There is no clamp and no axis kept upright. Normalise the orientation after each turn: the axes stay orthonormal to 1e-5 after 100 000 small rotations.
4. **`pan(delta, size, at)`** moves the camera parallel to the screen so that the point `at` moves by `delta` pixels (x right, y down) in a view of `size` pixels: in the orthographic view every point moves the same; in the perspective, the points at `at`'s depth do. The orientation and the height do not change.
5. **`zoom(factor, at)`** is a homothety of the camera about `at` with the ratio 1/`factor`: the eye and the target move toward `at` to 1/`factor` of their distances from it, and the orthographic height is divided by `factor`. So `at` keeps its pixel, and the scene at `at`'s depth appears `factor` times larger, in both projections. The app passes the point under the pointer, or the target to zoom toward the view's centre. A factor that is not a finite number > 0 changes nothing, and so does a non-finite argument of `rotate`, `pan` or `zoom`.
6. **`set_projection`** keeps the target, the orientation and the height, so that the plane through the target keeps its scale.
7. **`ray(pixel, size)`:** every point of the ray at t ≥ `min_t` projects onto `pixel`. Perspective: the origin is the eye and `min_t` is 0. Orthographic: the direction is −b, the origin lies in the plane through the target, and `min_t` is −∞, since an orthographic view shows the points on both sides of that plane.
8. **`project(point, size)`:** the pixel where `point` appears, x to the right and y down from the top-left corner, with the centre of pixel (i, j) at (i + 0.5, j + 0.5), as today; `None` only for a point at or behind the eye in the perspective. It does not clip at the near and far planes, which depend on the scene.
9. **`view_projection(aspect, bounds)`**, the matrix that the renderer's uniforms and `project` share, column-major as WGSL's `mat4x4<f32>`, onto wgpu's clip space: its near and far planes come from the scene's bounds, which the renderer computes from the scene it draws. Every corner of the bounds (orthographic), or every corner in front of the eye (perspective), lies between the near and the far plane, at any zoom and with the bounds centred 2000 mm from the origin; the perspective's near plane stays above 0 when the eye is inside the bounds. The depth buffer stays `Depth32Float`.
10. **`pick(ray)`:** the smallest t ≥ `min_t` at which the ray hits a triangle that the renderer draws (a quadrilateral as the renderer's two triangles, in the state's positions); `None` without a hit. A brute-force pass is enough: the full dome's 5376 blank triangles and its punch's 14 400 take well under a frame.
11. **The renderer and the app** use the new camera: the app keeps the perspective, `FIT_DIRECTION`'s view as `StandardView::Isometric` (the constant goes), the left-drag orbit, now `rotate` about the target, the right or middle drag's pan, now `pan` at the target, and the wheel's zoom toward the view's centre, now `zoom` at the target, whose limit `ZOOM_LIMIT` now bounds `height()` against the fitted height. The one visible change: the left drag turns the view about the screen's axes, with no axis kept upright and no clamp (FS-292's decision 3), where today it turns about Z with the pitch clamped. FS-292 changes the inputs.

**Tests whose behaviour this task removes:** three tests of `crates/formsim-render/tests/camera.rs` check what goes, and go with it: `orbit_turns_the_eye_and_clamps_the_pitch` (the clamp; step 3 has none), `a_point_outside_the_near_and_far_planes_projects_to_none` (step 8: `project` no longer clips, since the planes now depend on the scene), and `fit_rejects_a_zero_direction` (`fit` has no direction). The criteria's tests take their place; the pull request names them, and DoD #3 does not apply to them. Every other camera test changes with the interface and keeps what it checks.

**Pitfalls:**
- The renderer's pixel tests and the app's viewer tests build cameras: they change with the interface and keep what they check (no test weakened without an ADR).
- f32 far from the origin: with the bounds 2000 mm away, take the depth range from the bounds relative to the eye, so that rounding does not lose the scene.
- A perspective eye inside the scene: the corners behind the eye do not count, and the near plane must stay positive.
- Orthographic picking must not stop at the target's plane: points in front of it are visible too.
- In the perspective, `pan` and `zoom` need `at` in front of the eye; the app passes a picked point or the target, which are. The doc says what happens otherwise.

**Out of scope:** the mouse, the keys, the View menu and the rotation centre's marker (FS-292); roll; a view cube; saving the view between sessions. CHANGELOG.md gets one line under Changed, for the left drag's free rotation.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Camera::standard gives each of the seven views the axes of step 1 (within 1e-6), orthonormal and right-handed, with the target at the box's centre, in both projections
- [ ] #2 fit keeps the axes and the projection, also after rotate(c, 0.3, 0.4) from Isometric, and puts the target at the box's centre and every corner of the box inside the view, for each standard view, both projections and the aspects 0.5, 1 and 2; a box of size 0 fits as a sphere of radius 1 mm; today's panics for non-finite input and aspects keep their messages
- [ ] #3 rotate keeps centre's pixel within 0.01 px in a 1000 × 800 view, in both projections, also with the scene 2000 mm from the origin; a positive right moves the near side right and a positive down moves it down; the axes stay orthonormal within 1e-5 after 100 000 rotations of 0.001 rad
- [ ] #4 The rotation is free (FS-292's decision 3), within 1e-6: from Isometric, rotate(c, a, 0) keeps u and rotate(c, 0, d) keeps r; from Front, rotate(c, π/2, 0) gives Left's axes, rotate(c, 0, π/2) gives Top's, and rotate(c, 0, π/2) twice gives r = +X, u = −Z, b = +Y
- [ ] #5 pan moves at's pixel by delta within 0.01 px and keeps the axes and height(), in both projections, with at off the view's centre and, in the perspective, off the target's plane; in the orthographic view a second point moves by delta too
- [ ] #6 zoom keeps at's pixel within 0.01 px and divides height() by factor, in both projections, with at off the view's centre and, in the perspective, off the target's plane; a factor that is not a finite number > 0, or a non-finite argument of rotate, pan or zoom, changes nothing
- [ ] #7 set_projection keeps target(), axes() and height(), and a point in the plane through the target keeps its pixel
- [ ] #8 Points of ray(pixel, size) at several t ≥ min_t project onto pixel within 0.01 px, in both projections; the perspective's origin is the eye with min_t = 0, and the orthographic direction is −b with min_t = −∞
- [ ] #9 ShellMesh::pick and ToolMesh::pick give the smallest t ≥ min_t of a hit on a drawn triangle and None for a miss, skip hits before min_t, and in the orthographic view find points on both sides of the target's plane; the pull request reports one pick's time on the full dome's blank and punch in a release build
- [ ] #10 view_projection puts every corner of the bounds (orthographic) or every corner in front of the eye (perspective) between the near and the far plane, for heights from 1/1000 to 1000 times the fitted height, with the bounds at the origin and 2000 mm from it, and gives a point nearer the eye the smaller depth, in both projections; the perspective's near plane stays > 0 with the eye inside the bounds
- [ ] #11 The renderer's pixel tests of the image against project and of the depth run in both projections
- [ ] #12 The renderer and the app use the new camera: the renderer's pixel tests and the app's viewer tests keep what they check; the app fits to Isometric in perspective, turns with the left drag about the target (freely, without the clamp), pans with the right or middle drag, and zooms toward the view's centre within ZOOM_LIMIT; CHANGELOG.md has the left drag's line under Changed
- [ ] #13 The pull request names the three retired tests of tests/camera.rs and the criteria's tests that replace them; cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Public items documented; the theory chapter updated if a formula changed
- [ ] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
- [ ] #6 CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes
- [ ] #7 Student-facing errors are dialogs with cause and fix; UI strings are in the string table
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-27 · Opus 5.5 (orchestrator) · Created in the Preparation session, split from FS-292: the camera, picking and depth range that FS-292's decisions need, with the app moved onto it without a visible change. Tier A, so no scaffold; the interface is fixed here because FS-292's scaffold builds on it. It becomes Ready when #49 (R-UX-05) has merged.

2027-01-02 · Opus 5.5 (orchestrator) · Criteria sharpened after #49's review (follow-ups 1 and 2): a criterion that the rotation is free, which today's turntable fails; fit after a rotation away from the standard views; pan and zoom at a point off the centre and the target's plane; the depth order and orthographic pixel tests; the left drag's free rotation stated as the one visible change, with a CHANGELOG line; the three retired camera tests named.
<!-- SECTION:NOTES:END -->
