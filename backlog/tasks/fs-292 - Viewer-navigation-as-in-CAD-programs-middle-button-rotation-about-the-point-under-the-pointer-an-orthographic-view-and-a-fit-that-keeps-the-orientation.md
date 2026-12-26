---
id: FS-292
title: >-
  Viewer: navigation as in CAD programs: middle-button rotation about the point
  under the pointer, an orthographic view, and a fit that keeps the orientation
status: To Do
assignee: []
created_date: '2026-12-26T19:00:18Z'
labels:
  - tier-a
  - lane-results
milestone: m-4
dependencies:
  - FS-109
  - FS-113
ordinal: 292000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The owner's request in the M1 demo (2026-12-26): the results viewer's mouse and 3-D view should behave like SolidWorks and other CAD programs, which FormSim's users know. Today (`crates/formsim-render/src/camera.rs`, `crates/formsim-app/src/app.rs`) the camera is a turntable orbit about `target`, with Z kept upright and the pitch clamped to ±90°; the projection is always a perspective with a 45° field of view; a left drag orbits, a right or middle drag pans by moving `target`, which also moves the rotation centre; the wheel zooms toward the view's centre; and Fit the view resets the viewing direction to `FIT_DIRECTION` as well as the centre and zoom. This task changes the navigation of the viewer of FS-109 and FS-113.

**The owner's decisions (2026-12-26),** after the orchestrator's survey of CAD programs below; the orchestrator's recommendations, which the owner took:

1. **Mouse, as in SolidWorks:** a middle-button drag rotates; Ctrl + middle drag pans; the wheel zooms toward the point under the pointer. The arrow keys rotate and Ctrl + arrow keys pan, as in SolidWorks, for laptops without a middle button. The left and right buttons no longer move the view: they stay free for picking values and a context menu later.
2. **The rotation centre** is the point of the model under the pointer when the middle button is pressed: the nearest point of the drawn blank or tools that the ray through the pointer hits. Pressed over empty space, it is the part's centre: the middle of the blank's bounding box at the current state, not the coordinate origin (a car part in vehicle coordinates can lie a metre or more from the origin). The centre stays fixed for the whole drag, and a small marker shows it while the view rotates.
3. **Free rotation, as in SolidWorks:** a sideways drag turns the view about the screen's vertical axis through the centre, an up-and-down drag about the screen's horizontal axis; no axis is kept upright and there is no clamp.
4. **Pan is a pure translation** parallel to the screen: the point grabbed follows the pointer (in the orthographic view, the whole scene moves with it). Panning never moves a rotation centre.
5. **Orthographic by default:** a `Perspective` checkbox in a new `View` menu switches to a perspective; it starts off in every session (no settings file exists yet).
6. **Fit the view** (the button and the key F) centres the scene and zooms so that it fits, and keeps the orientation. Only rotation and the standard views change the orientation.
7. **Standard views** in the `View` menu, with SolidWorks's shortcuts: Front (Ctrl+1), Back (Ctrl+2), Left (Ctrl+3), Right (Ctrl+4), Top (Ctrl+5), Bottom (Ctrl+6) and Isometric (Ctrl+7). Top looks down the press direction, −Z. Isometric is the view a file opens in (today's `FIT_DIRECTION`). Since Fit keeps the orientation, they are the way back to a known view.

**The survey (2026-12-26):** no program rotates about the coordinate origin by default. SOLIDWORKS rotates with the middle button about the model's centre when the model is all in view and about a point on the visible model when zoomed in, rotates about a vertex, edge or face that was middle-clicked first, pans with Ctrl + middle drag and zooms toward the pointer ([middle button](https://help.solidworks.com/2021/English/SolidWorks/sldworks/r_Middle_Mouse_Button.htm), [zoom](https://help.solidworks.com/2022/English/SolidWorks/sldworks/t_zoom_in_out.htm), [blog](https://blogs.solidworks.com/products/solidworks/how-do-i-manipulate-my-model-view-let-me-count-the-ways/)). Onshape rotates about the point under the pointer when the drag starts, and about the model's centre over empty space ([forum](https://forum.onshape.com/discussion/14729/rotate-view-question)). Creo does the same with its spin centre off ([help](https://support.ptc.com/help/creo/creo_plus/usascii/simulate/simulate/spin_center_on_off.html)). Inventor's free orbit turns about the screen's axes, about the model's centre when all of it is in view and about the nearest geometry when part of it is ([help](https://help.autodesk.com/cloudhelp/2023/ENU/Inventor-Help/files/GUID-08AFE9FE-E8BD-4648-B52C-F25CEE881FB6.htm)). HyperView sets its spin centre on the geometry under a middle click, or at the model's centre over empty space, and zooms toward the pointer ([forum](https://community.altair.com/discussion/64051/hyperview-2025-spin-center)).

**Requirements:** none yet. The detailing proposes a SPEC.md row for the navigation, for the owner.

**Owned paths:** `crates/formsim-render/src/camera.rs` and the renderer's tests that use the camera (`tests/camera.rs`, `tests/pixels.rs`, `tests/formats.rs`, `tests/common/`); `crates/formsim-app/src/` (`app.rs`, `viewer.rs`, `scene.rs`) and `crates/formsim-app/tests/`; new entries in the app section of `crates/formsim-api/src/strings/app.rs`; a CHANGELOG line.

**Contracts:** none. formsim-render's camera is not a contract (workflow.md, "Contracts and decisions"); new string-table entries are a compatible change (ADR-0011).

**To be detailed before Ready** (a preparation session): the camera's new interface (the orientation as a rotation rather than yaw and pitch, the orthographic view's height, the rotation centre); the picking of the point under the pointer (a ray against the drawn triangles of the current state: 5376 for the full dome's 2688 quads and 14 400 for its punch, so a brute-force pass may do); the near and far planes of both projections for any zoom; the new strings; the acceptance criteria, one or more for each decision above; the tier, and whether to split the work into a renderer task and an app task (tier B each); a scaffold if the tier needs one.

**Pitfalls:** the renderer's pixel tests and the app's viewer tests build cameras: they change with the interface but keep what they check (no test weakened without an ADR). The view must stay drawable after many drags (no drift of the rotation away from a pure rotation). Keys must not move the view while a text field has the keyboard focus, once there is one. Positions in vehicle coordinates lie far from the origin: the rotation and the depth range must work there too.

**Out of scope:** roll (Alt + middle drag in SolidWorks); a view cube or an axis triad; saving the view settings between sessions; 3-D mice (SpaceMouse); picking values with the left button and a context menu with the right (later tasks).
<!-- SECTION:DESCRIPTION:END -->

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
