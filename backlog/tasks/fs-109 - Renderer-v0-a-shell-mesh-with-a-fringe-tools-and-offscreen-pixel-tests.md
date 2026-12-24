---
id: FS-109
title: 'Renderer v0: a shell mesh with a fringe, tools, and offscreen pixel tests'
status: Done
assignee:
  - '@implementer-b'
created_date: '2026-12-13T18:08:13Z'
updated_date: '2026-12-24T22:53:17Z'
labels:
  - tier-b
  - lane-results
milestone: m-1
dependencies:
  - FS-005
ordinal: 109000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The first version of `formsim-render`, the wgpu renderer that is independent of eframe (ARCHITECTURE.md), so that the app (FS-113) can show it and SOLIDWORKS can embed it later: it draws a quad shell mesh with a scalar fringe through a colormap, the element edges, and rigid tools as grey triangle meshes, seen from an orbit camera. It renders into a texture the caller provides, and offscreen into an image for tests, which compare pixels on CI with a software adapter (the plan's screenshot test). It takes plain arrays, not results files, so it does not depend on FS-102. The plan's FS-109 also held the app; that part is FS-113, to keep each task to one crate. The scaffold (#23, merged as bd42de1) holds the types, the signatures, doc comments that settle every open point, stubs of the two shaders, the lock that WARP needs, and 54 acceptance tests; the work is the function bodies and the shaders.

**Requirements:** R-RES-01 and R-RES-03 (the display that the viewer builds on; FS-113 and FS-401 complete them).

**Owned paths:** `crates/formsim-render/`: the function bodies, and the WGSL shaders `src/shaders/shell.wgsl` and `src/shaders/tool.wgsl`, stubs in the scaffold whose comments say what they must do. Shared files (implementer.md's hard rules): one CHANGELOG line; in `crates/formsim-render/Cargo.toml`, `pollster` moves from `[dev-dependencies]` to `[dependencies]` once `render_to_image` uses it, with Cargo.lock. The scaffold added wgpu 30, bytemuck and pollster, and cargo-deny accepts them; add no other dependency.

**Contracts:** none.

**Theory:** ARCHITECTURE.md: "Components" (`formsim-render` depends only on core and results, and not on eframe) and "Threads and determinism" (the app's UI thread never blocks); ADR-0003 (wgpu, and egui's breaking releases); ADR-0005 (results are f32).

**Interface:** the merged scaffold. Its doc comments settle the colours, the interpolation, the depth, the shading, the camera, the errors and the panics; follow them.

```rust
pub struct ShellMesh { pub positions: Vec<[f32; 3]>, pub quads: Vec<[u32; 4]>, pub values: Option<Values> }
pub enum Values { PerNode(Vec<f32>), PerElement(Vec<f32>) }
pub struct ToolMesh { pub positions: Vec<[f32; 3]>, pub triangles: Vec<[u32; 3]> }

/// The colormap's sRGB colour at t in [0, 1]; outside it, the end colours; NaN is blue.
pub fn colormap(t: f32) -> [f32; 3];
/// The colour of a value in a range; a range with min = max is a step.
pub fn fringe_colour(value: f32, range: (f32, f32)) -> [f32; 3];

pub const FIT_FOV_Y: f32; // 45°
pub struct Camera { pub target: [f32; 3], pub distance: f32, pub yaw: f32, pub pitch: f32, pub fov_y: f32 }
impl Camera {
    pub fn fit(min: [f32; 3], max: [f32; 3], direction: [f32; 3], aspect: f32) -> Camera;
    pub fn orbit(&mut self, d_yaw: f32, d_pitch: f32);
    pub fn pan(&mut self, dx: f32, dy: f32);
    pub fn zoom(&mut self, factor: f32);
    /// Where a point appears in an image of `size`, in pixels; None behind the eye.
    pub fn project(&self, point: [f32; 3], size: (u32, u32)) -> Option<[f32; 2]>;
}

pub struct RenderOptions { pub range: (f32, f32), pub edges: bool, pub background: [f32; 4] }
pub struct Renderer { /* private */ }
impl Renderer {
    /// For the app: the device and the target format that eframe's wgpu backend gives.
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Renderer;
    /// On an error the previous scene stays.
    pub fn set_shell(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, mesh: &ShellMesh)
        -> Result<(), RenderError>;
    pub fn set_tools(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, tools: &[ToolMesh])
        -> Result<(), RenderError>;
    /// Writes the uniforms and sizes the depth buffer; after an error, render panics until a
    /// prepare succeeds.
    pub fn prepare(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, size: (u32, u32),
                   camera: &Camera, options: &RenderOptions) -> Result<(), RenderError>;
    pub fn render(&self, encoder: &mut wgpu::CommandEncoder, target: &wgpu::TextureView);
}

pub struct Image { pub width: u32, pub height: u32, pub pixels: Vec<u8> }
impl Image { pub fn pixel(&self, x: u32, y: u32) -> [u8; 4]; }

pub enum RenderError {
    NoAdapter,
    NoDevice { reason: String },
    InvalidSize { width: u32, height: u32, limit: u32 },
    Readback { reason: String },
    /// A buffer above the device's max_buffer_size, checked before it is created.
    TooLarge { bytes: u64, limit: u64 },
    /// An allocation that failed, on the device or in the computer's memory.
    OutOfMemory,
}

/// Offscreen, for tests and image export, on a device of its own with WebGPU's default limits;
/// one call at a time in a process. Call it off the app's UI thread.
pub fn render_to_image(shell: &ShellMesh, tools: &[ToolMesh], camera: &Camera,
                       options: &RenderOptions, size: (u32, u32)) -> Result<Image, RenderError>;

pub use wgpu;
```

The colormap has five stops in sRGB, at the value normalised to the range: blue (0, 0, 255) at 0, cyan (0, 255, 255) at 0.25, green (0, 255, 0) at 0.5, yellow (255, 255, 0) at 0.75 and red (255, 0, 0) at 1, with the sRGB components interpolated linearly between the stops, so the colour at 0.5 is green. The shader interpolates the value and looks up the colour per pixel, so that a fringe between two nodes shows the colours in between, not a blend of the two end colours (at 0.5, that blend would be (128, 0, 128)). Values per node are interpolated perspective-correct (WGSL's default), and values per element reach the shader flat, bit for bit. Values outside the range take the end colours. A range with min = max, such as state 0's thinning range (0, 0), gives values at or below it blue and values above it red, with no division by zero. The fringe is unlit, so a pixel shows the colormap's colour itself; the element edges are black (0, 0, 0); the tools are grey and shaded, R = G = B = 255·(0.2 + 0.7·|cos θ|) with θ the angle between the triangle's normal and the camera's axis. `render_to_image` returns sRGB-encoded pixels, so green reads (0, 255, 0).

**Pitfalls:**
- wgpu's version must be the one that eframe's wgpu backend uses (wgpu 30 for eframe 0.38), or the app cannot share the device; Cargo.toml's comment says to move them together.
- CI has no GPU: the tests request a fallback adapter (WARP through DirectX 12 on Windows), and the same tests run on a machine with a GPU, so pixel comparisons need a small tolerance, not exact bytes.
- WARP crashes the process with an access violation when several of its devices draw at once. `render_with` holds a process-wide lock from the request for the device until the device is dropped, and `tests/formats.rs` holds one of its own; both are in the scaffold. Keep them.
- wgpu 30 panics where FormSim must return an error: its default error handler panics on any error, an empty buffer slice panics, and `create_buffer_init` panics on a buffer whose allocation failed. Check each buffer against `max_buffer_size` before creating it; create the buffers inside an `ErrorFilter::OutOfMemory` scope and write them with `queue.write_buffer` afterwards; and decide that a mesh is empty from its quad and triangle counts, not its positions. The doc comments say where.
- The image's row stride must be a multiple of 256 bytes (wgpu's `COPY_BYTES_PER_ROW_ALIGNMENT`): pad the rows when copying the texture to a buffer, and strip the padding.
- sRGB: use IEC 61966-2-1's conversion, not c^2.2, which puts the background's 0.25 at about 61.5 instead of 63.75. wgpu takes the clear colour as linear for an sRGB target.
- Depth: a `Depth32Float` buffer, cleared in each frame, and no depth bias. The edges are drawn in the face shader, from each fragment's distance to its quad's edges in pixels, so they lie at the faces' own depth: they cannot be hidden by their own faces, and a tool in front hides them as it hides the faces, in any view. The tests have a 500 mm blank with tools 0.5 mm in front of it and behind it. (Amended in review round 1 of #29: lines over faces pushed back by a depth bias failed in tilted views, where the bias's slope term put the blank behind a tool 0.5 mm behind it and let lines show through a tool 0.5 mm in front; a clamped bias fails the scaffold's angled-edge test.)

**Out of scope:** element and nodal fringe selection, colour bars, probing and the other viewer features (FS-401); transparency and section cuts (later); the app and its window (FS-113).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 render_to_image works on CI (windows-latest) with a fallback adapter, and fails with a RenderError, not a panic, when no adapter is found
- [x] #2 A unit square with every node value at the range's minimum renders blue (0, 0, 255), the colormap's minimum colour, at the image centre and the background colour at the corners, each within 2/255 per channel
- [x] #3 Two elements with per-element values at the minimum and the maximum show blue and red at their centres, each within 2/255 per channel; with the range (0, 0), per-element values 0 and 1 show blue and red
- [x] #4 A quad with node values 0 on its left edge and 1 on its right, range (0, 1), drawn at least 200 px wide, shows green (0, 255, 0), the colormap's colour for 0.5, at its centre within 3/255 per channel; the blend of the end colours, (128, 0, 128), fails this. The width matters: around 0.5 a channel changes by 255 levels per 0.25 of the normalised value, so a centre pixel half a pixel off the middle stays within 3 levels only on a quad wider than 170 px
- [x] #5 With edges on, a pixel on the shared edge of two elements is black (0, 0, 0), the edge colour, within 2/255 per channel; with edges off, it has the fringe colour
- [x] #6 Camera::fit centres the box: for five directions, among them -Z, +Z and (1, 1, 1), and aspect ratios 0.5, 1 and 2, the centre of a mesh's bounding box projects to the image centre within one pixel, and the whole box lies inside the image; along ±Z the yaw is -90°
- [x] #7 A tool mesh renders in grey where it is in front of the blank, and the blank where the blank is in front (depth test), also at forming scale: a 500 mm blank with tools 0.5 mm in front of it and behind it, seen from above and from below, with edges on and off
- [x] #8 A scene or an image too large for the device is a RenderError, not a panic (the owner's decision of 2026-12-24, FS-264): on a device with a max_buffer_size of 4096, set_shell and set_tools give TooLarge and the scene set before still draws; render_to_image gives TooLarge for a readback buffer above max_buffer_size; prepare gives InvalidSize for a side above the device's largest texture
- [x] #9 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance tests pass, with the evidence in the pull request
- [x] #2 cargo xtask check is green
- [x] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [x] #4 Public items documented; the theory chapter updated if a formula changed
- [x] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
- [x] #6 CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-24 · Opus 5.5 (orchestrator) · Scaffold merged as bd42de1 (#23), approved in round 3. The interface above is the scaffold's: colormap, fringe_colour, Camera's public fields with FIT_FOV_Y and project, Image, and RenderError's variants were added, and set_shell, set_tools and prepare return a Result, since a scene or an image too large for the device is an error (the owner's decision for FS-264). Criteria 6 to 8 now name what the scaffold's tests hold. WARP's crash and the lock: FS-265 checks again with wgpu 31.

2026-12-24 · Opus 5.5 (orchestrator) · Claimed. Branch: task/FS-109-renderer. Agent: implementer-b.

2026-12-24 · Sonnet 5.5 · Renderer v0 in `crates/formsim-render` (`colormap.rs`, `camera.rs`, `renderer.rs`, `offscreen.rs`, `shaders/shell.wgsl`, `shaders/tool.wgsl`): per-pixel colormap lookup in the shader, edges as lines over depth-biased faces, `render_to_image` with a 256-byte padded readback, RenderError for too-large buffers and textures · all 54 scaffold tests and 4 added ones pass on WARP; `cargo xtask check` green (the test step takes about 2 minutes because WARP tests run one at a time under the lock) · follow-up: FS-113 (app) uses `Renderer::new`/`set_shell`/`prepare`/`render`; FS-265 re-checks WARP without the lock on wgpu 31 · none · `cargo test -p formsim-render`

2026-12-24 · Opus 5.5 (orchestrator) · Review round 1 of #29 (changes requested, head 2a84a5c): the orchestrator chose the reviewer's fix for Must fix 1. The edges are drawn in the face shader and the depth bias is 0, replacing the lines over depth-biased faces; the Pitfalls' depth bullet is amended, and the implementer amends the Renderer doc comment (renderer.rs) to match. No public API or contract changes, and no scaffold test changes. The tilted views that the reviewer reproduced, along (0.3, 0, −1), (1, 1, −1) and (1, 1, 1) with tools 0.5 mm in front and behind, get tests of their own.

2026-12-24 · Opus 5.5 (orchestrator) · The handoff as merged, after review rounds 1 to 3 (it replaces the Review note above, which described the first head):
2026-12-24 · Sonnet 5.5 · Renderer v0 in `crates/formsim-render` (`colormap.rs`, `camera.rs`, `renderer.rs`, `offscreen.rs`, `shaders/shell.wgsl`, `shaders/tool.wgsl`): per-pixel colormap lookup in the shader; the element edges drawn by the faces' fragments from each quad's coordinates (u, v from the vertex index modulo 4), black within 1 px of an edge, at the faces' depth and with no depth bias (1 px wide at the blank's boundary, 2 px at a shared edge); `render_to_image` with a 256-byte padded readback; `RenderError` for too-large buffers, draw counts and textures; the depth view is created after the out-of-memory scope · all 54 scaffold tests and the added ones pass on WARP, 63 tests in the crate; `cargo xtask check` green; review approved in round 2 · follow-ups: (1) FS-113 (app): `queue.write_buffer` allocates a staging buffer, and in wgpu-core 30.0.2 a failure there loses the device, so an `OutOfMemory` from `set_shell`/`set_tools` keeps the old scene but the shared device no longer draws: the app should install `Device::set_device_lost_callback` and recreate the device and the renderer, and the doc of `set_shell` and `set_tools` should mention it; (2) FS-265: one segfault in 1 of 7 runs of 41 sequential `render_to_image` calls on a desktop NVIDIA GPU was seen once by a reviewing agent and not reproduced, keep it in mind when testing WARP without the lock on wgpu 31; (3) owner question: should `RenderError::NoAdapter` and `OutOfMemory` keep wgpu's cause in a `reason` field, as `NoDevice` and `Readback` do (a public API change; today the cause is dropped) · the `OutOfMemory` path for the depth texture is checked by inspection only, since no test can force an allocation failure · `cargo test -p formsim-render`
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged as fd0e5c1 (#29). The wgpu renderer with the fringe, edges drawn in the face shader (no depth bias, the orchestrator's call in round 1), tools, the orbit camera and offscreen pixel tests, after three review rounds.
<!-- SECTION:FINAL_SUMMARY:END -->
