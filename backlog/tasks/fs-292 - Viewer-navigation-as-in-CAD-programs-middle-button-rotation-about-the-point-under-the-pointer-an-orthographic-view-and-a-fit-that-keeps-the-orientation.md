---
id: FS-292
title: >-
  Viewer: navigation as in CAD programs: middle-button rotation about the point
  under the pointer, an orthographic view, and a fit that keeps the orientation
status: To Do
assignee: []
created_date: '2026-12-26T19:00:18Z'
updated_date: '2027-01-02T11:47:03Z'
labels:
  - lane-results
  - tier-b
milestone: m-4
dependencies:
  - FS-109
  - FS-113
  - FS-295
ordinal: 292000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The owner's request in the M1 demo (2026-12-26): the results viewer's mouse and 3-D view should behave like SolidWorks and other CAD programs, which FormSim's users know. Today (`crates/formsim-render/src/camera.rs`, `crates/formsim-app/src/app.rs`) the camera is a turntable orbit about `target`, with Z kept upright and the pitch clamped to ±90°; the projection is always a perspective with a 45° field of view; a left drag orbits, a right or middle drag pans by moving `target`, which also moves the rotation centre; the wheel zooms toward the view's centre; and Fit the view resets the viewing direction to `FIT_DIRECTION` as well as the centre and zoom. This task changes the navigation of the viewer of FS-109 and FS-113, on FS-295's new camera.

**The owner's decisions (2026-12-26),** after the orchestrator's survey of CAD programs below; the orchestrator's recommendations, which the owner took:

1. **Mouse, as in SolidWorks:** a middle-button drag rotates; Ctrl + middle drag pans; the wheel zooms toward the point under the pointer. The arrow keys rotate and Ctrl + arrow keys pan, as in SolidWorks, for laptops without a middle button. The left and right buttons no longer move the view: they stay free for picking values and a context menu later.
2. **The rotation centre** is the point of the model under the pointer when the middle button is pressed: the nearest point of the drawn blank or tools that the ray through the pointer hits. Pressed over empty space, it is the part's centre: the middle of the blank's bounding box at the current state, not the coordinate origin (a car part in vehicle coordinates can lie a metre or more from the origin). The centre stays fixed for the whole drag, and a small marker shows it while the view rotates.
3. **Free rotation, as in SolidWorks:** a sideways drag turns the view about the screen's vertical axis through the centre, an up-and-down drag about the screen's horizontal axis; no axis is kept upright and there is no clamp.
4. **Pan is a pure translation** parallel to the screen: the point grabbed follows the pointer (in the orthographic view, the whole scene moves with it). Panning never moves a rotation centre.
5. **Orthographic by default:** a `Perspective` checkbox in a new `View` menu switches to a perspective; it starts off in every session (no settings file exists yet).
6. **Fit the view** (the button and the key F) centres the scene and zooms so that it fits, and keeps the orientation. Only rotation and the standard views change the orientation.
7. **Standard views** in the `View` menu, with SolidWorks's shortcuts: Front (Ctrl+1), Back (Ctrl+2), Left (Ctrl+3), Right (Ctrl+4), Top (Ctrl+5), Bottom (Ctrl+6) and Isometric (Ctrl+7). Top looks down the press direction, −Z. Isometric is the view a file opens in (today's `FIT_DIRECTION`). Since Fit keeps the orientation, they are the way back to a known view.

**The survey (2026-12-26):** no program rotates about the coordinate origin by default. SOLIDWORKS rotates with the middle button about the model's centre when the model is all in view and about a point on the visible model when zoomed in, rotates about a vertex, edge or face that was middle-clicked first, pans with Ctrl + middle drag and zooms toward the pointer ([middle button](https://help.solidworks.com/2021/English/SolidWorks/sldworks/r_Middle_Mouse_Button.htm), [zoom](https://help.solidworks.com/2022/English/SolidWorks/sldworks/t_zoom_in_out.htm), [blog](https://blogs.solidworks.com/products/solidworks/how-do-i-manipulate-my-model-view-let-me-count-the-ways/)). Onshape rotates about the point under the pointer when the drag starts, and about the model's centre over empty space ([forum](https://forum.onshape.com/discussion/14729/rotate-view-question)). Creo does the same with its spin centre off ([help](https://support.ptc.com/help/creo/creo_plus/usascii/simulate/simulate/spin_center_on_off.html)). Inventor's free orbit turns about the screen's axes, about the model's centre when all of it is in view and about the nearest geometry when part of it is ([help](https://help.autodesk.com/cloudhelp/2023/ENU/Inventor-Help/files/GUID-08AFE9FE-E8BD-4648-B52C-F25CEE881FB6.htm)). HyperView sets its spin centre on the geometry under a middle click, or at the model's centre over empty space, and zooms toward the pointer ([forum](https://community.altair.com/discussion/64051/hyperview-2025-spin-center)).

**Requirements:** R-UX-05, the owner's decisions above as a requirement (wording approved by the owner on 2026-12-27; SPEC.md in #49).

**The split (2026-12-27):** the camera, the picking and the depth range are FS-295 (tier A, formsim-render), which moves the app onto the new camera without a visible change. This task is the app's navigation on FS-295's camera (tier B). Its scaffold follows FS-295's merge, since it builds on FS-295's interface; until then the task stays To Do.

**Owned paths:** `crates/formsim-app/src/` (`app.rs`, `viewer.rs`, `scene.rs`) and `crates/formsim-app/tests/`, with `tests/sources.rs` only for `OPEN_SCAFFOLDS`; new entries in the app section of `crates/formsim-api/src/strings/app.rs`; a CHANGELOG line under Changed.

**Contracts:** none. formsim-render's camera is not a contract (workflow.md, "Contracts and decisions"); new string-table entries are a compatible change (ADR-0011).

**The work,** with FS-295's camera (the scaffold fixes the app's names and signatures):

1. **A file opens** in the orthographic Isometric view, fitted to the viewer's bounds (decisions 5 and 7). The viewer keeps the camera, the fitted height, which `ZOOM_LIMIT` keeps bounding, and the rotation centre of a drag in progress.
2. **The middle-button drag** (decisions 1 to 3): at the press, the centre is the nearest hit of the ray through the pointer (`Camera::ray`) on the blank and the tools that the current state draws (`ShellMesh::pick`, `ToolMesh::pick`), or, over empty space, the middle of the blank's bounding box at the current state. Each frame of the drag turns the view by `rotate(centre, dx · ORBIT_RATE, dy · ORBIT_RATE)`, with dx and dy in pixels. While the drag lasts, egui draws a small marker at the centre's pixel (`Camera::project`).
3. **Ctrl + middle drag** (decision 4): at the press, the grabbed point is the hit under the pointer, or the point of the pointer's ray in the plane through the target; each frame pans by `pan(delta, size, grabbed)`, so that the grabbed point follows the pointer.
4. **The wheel** (decision 1): `zoom(factor, at)` with `at` the hit under the pointer, or the point of the pointer's ray in the plane through the target; `ZOOM_PER_NOTCH` as today; the factor is limited so that the height stays within the fitted height divided and multiplied by `ZOOM_LIMIT`.
5. **The arrow keys** (decision 1): each press turns the view 15° (SOLIDWORKS's default step) about the part's centre of item 2, in the direction of a drag toward the arrow: Left and Right about the screen's vertical axis, Up and Down about its horizontal axis. Ctrl + an arrow pans the scene a tenth of the view's height toward the arrow. The keys do nothing while a widget has the keyboard focus.
6. **The left and right buttons** no longer move the view (decision 1).
7. **A `View` menu** with the `Perspective` checkbox, off when the app starts (`set_projection`, decision 5), and the seven standard views with Ctrl+1 to Ctrl+7 (`Camera::standard` with the current projection, fitted to the viewer's bounds, decision 7). The keys F and Ctrl+1 to Ctrl+7 work whenever the view has no widget with the keyboard focus.
8. **Fit the view** (the button and F) keeps the orientation and the projection (`Camera::fit`, decision 6).
9. **The strings:** the menu's title `View`, `Perspective` and the seven views' names, in the app section of the string table. How the menu shows the shortcuts (texts in the table, or egui's own formatting of a `KeyboardShortcut`) is settled in the scaffold, under R-UX-04.

**Pitfalls:** the app's viewer tests build cameras: they change with the interface but keep what they check (no test weakened without an ADR). Pick once, at the press, not on every frame of a drag. Read Ctrl from the press's modifiers, so that letting go of Ctrl during a drag does not turn a pan into a rotation. Positions in vehicle coordinates lie far from the origin: FS-295's camera handles the depth range, but the app's points (the centre, the grabbed point) come from picks and rays, never from the origin.

**Out of scope:** roll (Alt + middle drag in SolidWorks); a view cube or an axis triad; saving the view settings between sessions; 3-D mice (SpaceMouse); picking values with the left button and a context menu with the right (later tasks).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A file opens in the orthographic Isometric view, fitted to the viewer's bounds (viewer test)
- [ ] #2 A middle drag turns the view about the hit under the pointer at the press, or about the middle of the blank's bounding box at the current state over empty space; the centre keeps its pixel within 0.5 px over the drag, and the marker shows at it while the drag lasts (viewer tests)
- [ ] #3 A Ctrl + middle drag keeps the grabbed point under the pointer within 0.5 px and does not turn the view (viewer test)
- [ ] #4 A wheel notch keeps the point under the pointer at its pixel within 0.5 px, over the model and over empty space, and the height stays within the fitted height divided and multiplied by ZOOM_LIMIT (viewer tests)
- [ ] #5 An arrow key turns the view 15° about the part's centre and Ctrl + an arrow pans a tenth of the view's height, each toward the arrow; no key moves the view while a widget has the keyboard focus; left and right drags do not move the view (viewer tests)
- [ ] #6 The View menu holds Perspective, off at the start, and the seven standard views with Ctrl+1 to Ctrl+7, each giving FS-295's axes with the current projection, fitted to the viewer's bounds (viewer tests)
- [ ] #7 Fit the view, by its button and by F, keeps the axes and the projection and frames the viewer's bounds (viewer test)
- [ ] #8 The new texts are in the app section of the string table and every entry is used; CHANGELOG.md has the navigation's line under Changed
- [ ] #9 The owner checks the navigation by hand on the M1 dome before the merge: a rotation about a picked point and about the part's centre, the pan, the zoom toward the pointer, the arrow keys, the standard views and the perspective
- [ ] #10 OPEN_SCAFFOLDS no longer holds FS-292, and cargo xtask check passes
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
2026-12-27 · Opus 5.5 (orchestrator) · Detailed in the Preparation session: split into FS-295 (the camera, picking and depth range in formsim-render, tier A, no scaffold) and this task (the app's navigation, now tier B); the work in order, 10 criteria, and R-UX-05, whose wording the owner approved (SPEC.md in #49). The scaffold comes after FS-295 merges; the criteria then get the scaffold's test names.

2027-01-02 · Opus 5.5 (orchestrator) · For the scaffold, from #49's review: (a) the viewer tests feed the input as the app receives it, through a function that the tests call (the button, the press's modifiers, the pixel, the wheel's notches, the keys and the keyboard focus), since app.rs maps the input today in code that no test reaches; (b) criteria 2 to 5 and 7 must catch a wrong implementation: #2 takes the expected centre from the fixture's geometry at a state where the blank's box differs from the box with the tools, with the press off the view's centre, and the nearer hit wins where the ray hits a tool and the blank; #3 runs in the perspective too, and letting go of Ctrl during the drag keeps it a pan; #4 has the pointer off the centre and includes the notch that reaches ZOOM_LIMIT; #5 runs after a pan, and Left and Right keep u; #7 runs after a rotation away from every standard view, with Perspective on; (c) #6 tests that ticking Perspective switches the projection and back, keeping target(), axes() and height(); (d) what a file opened while Perspective is ticked shows is for the owner (asked on 2027-01-02).
<!-- SECTION:NOTES:END -->
