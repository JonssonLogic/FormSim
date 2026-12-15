---
id: FS-109
title: 'Renderer v0: a shell mesh with a fringe, tools, and offscreen pixel tests'
status: To Do
assignee: []
created_date: '2026-12-13T18:08:13Z'
updated_date: '2026-12-13T18:09:35Z'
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
The first version of `formsim-render`, the wgpu renderer that is independent of eframe (ARCHITECTURE.md), so that the app (FS-113) can show it and SOLIDWORKS can embed it later: it draws a quad shell mesh with a scalar fringe through a colormap, the element edges, and rigid tools as grey triangle meshes, seen from an orbit camera. It renders into a texture the caller provides, and offscreen into an image for tests, which compare pixels on CI with a software adapter (the plan's screenshot test). It takes plain arrays, not results files, so it does not depend on FS-102. The plan's FS-109 also held the app; that part is FS-113, to keep each task to one crate. The scaffold (`FS-109: Scaffold`) is written in a Preparation session before this task becomes Ready.

**Requirements:** R-RES-01 and R-RES-03 (the display that the viewer builds on; FS-113 and FS-401 complete them).

**Owned paths:** `crates/formsim-render/` (the function bodies and the WGSL shaders that the scaffold names). Shared files (implementer.md's hard rules): one CHANGELOG line; the Cargo.toml lines and Cargo.lock for wgpu (ADR-0003), bytemuck (the vertex buffers) and pollster (waiting for wgpu's adapter and device in `render_to_image`), where the scaffold has not added them; bytemuck and pollster are named here, as ARCHITECTURE.md's dependency rule requires for this crate. If cargo-deny rejects a licence of wgpu's dependencies, stop and ask: the licence policy is ADR-0003's.

**Contracts:** none.

**Theory:** ARCHITECTURE.md: "Components" (`formsim-render` depends only on core and results, and not on eframe) and "Threads and determinism" (the app's UI thread never blocks); ADR-0003 (wgpu, and egui's breaking releases); ADR-0005 (results are f32).

**Interface:** the scaffold, merged before this task is Ready. Planned:

```rust
/// The blank as the renderer sees it: f32 positions, quads, and optional values per node
/// (interpolated across each element) or per element (constant on it).
pub struct ShellMesh { pub positions: Vec<[f32; 3]>, pub quads: Vec<[u32; 4]>, pub values: Option<Values> }
pub enum Values { PerNode(Vec<f32>), PerElement(Vec<f32>) }
pub struct ToolMesh { pub positions: Vec<[f32; 3]>, pub triangles: Vec<[u32; 3]> }
/// Orbit camera: target, distance, yaw, pitch, vertical field of view.
pub struct Camera { /* ... */ }
impl Camera {
    /// Frames an axis-aligned box, seen along `direction`, in a viewport of the given aspect
    /// ratio (width/height).
    pub fn fit(min: [f32; 3], max: [f32; 3], direction: [f32; 3], aspect: f32) -> Camera;
    pub fn orbit(&mut self, d_yaw: f32, d_pitch: f32);
    pub fn pan(&mut self, dx: f32, dy: f32);
    pub fn zoom(&mut self, factor: f32);
}
pub struct RenderOptions { pub range: (f32, f32), pub edges: bool, pub background: [f32; 4] }
pub struct Renderer { /* pipelines and buffers */ }
impl Renderer {
    /// For the app: the device and the target format that eframe's wgpu backend gives.
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Renderer;
    pub fn set_shell(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, mesh: &ShellMesh);
    pub fn set_tools(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, tools: &[ToolMesh]);
    /// Writes the uniforms (camera, range) and sizes the depth buffer; call before render().
    pub fn prepare(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, size: (u32, u32),
                   camera: &Camera, options: &RenderOptions);
    pub fn render(&self, encoder: &mut wgpu::CommandEncoder, target: &wgpu::TextureView);
}
/// Offscreen, for tests and image export: its own device (a fallback adapter is allowed),
/// RGBA8 pixels row by row.
pub fn render_to_image(shell: &ShellMesh, tools: &[ToolMesh], camera: &Camera,
                       options: &RenderOptions, size: (u32, u32)) -> Result<Image, RenderError>;
```

The colormap has five stops in sRGB, at the value normalised to the range: blue (0, 0, 255) at 0, cyan (0, 255, 255) at 0.25, green (0, 255, 0) at 0.5, yellow (255, 255, 0) at 0.75 and red (255, 0, 0) at 1, with the sRGB components interpolated linearly between the stops, so the colour at 0.5 is green. The shader interpolates the value and looks up the colour per pixel, so that a fringe between two nodes shows the colours in between, not a blend of the two end colours (at 0.5, that blend would be (128, 0, 128)). Values outside the range take the end colours. A range with min = max, such as state 0's thinning range (0, 0), gives values at or below it blue and values above it red, with no division by zero. The fringe is unlit, so a pixel shows the colormap's colour itself; the element edges are black (0, 0, 0); the tools are grey (R = G = B), and may be shaded. `render_to_image` returns sRGB-encoded pixels, so green reads (0, 255, 0).

**Pitfalls:**
- wgpu's version must be the one that eframe's wgpu backend uses, or the app cannot share the device; take it from eframe's dependency tree.
- CI has no GPU: the tests request a fallback adapter (WARP through DirectX 12 on Windows), and the same tests run on a machine with a GPU, so pixel comparisons need a small tolerance, not exact bytes.
- The image's row stride must be a multiple of 256 bytes (wgpu's `COPY_BYTES_PER_ROW_ALIGNMENT`): pad the rows when copying the texture to a buffer, and strip the padding.
- sRGB: decide where the conversion happens (an sRGB target format or the shader) and test a known colour, or every colour comes out too light or too dark.
- Depth testing for the edges: draw them with a small depth offset, or they flicker on the faces.

**Out of scope:** element and nodal fringe selection, colour bars, probing and the other viewer features (FS-401); transparency and section cuts (later); the app and its window (FS-113).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 render_to_image works on CI (windows-latest) with a fallback adapter, and fails with a RenderError, not a panic, when no adapter is found
- [ ] #2 A unit square with every node value at the range's minimum renders blue (0, 0, 255), the colormap's minimum colour, at the image centre and the background colour at the corners, each within 2/255 per channel
- [ ] #3 Two elements with per-element values at the minimum and the maximum show blue and red at their centres, each within 2/255 per channel; with the range (0, 0), per-element values 0 and 1 show blue and red
- [ ] #4 A quad with node values 0 on its left edge and 1 on its right, range (0, 1), drawn at least 200 px wide, shows green (0, 255, 0), the colormap's colour for 0.5, at its centre within 3/255 per channel; the blend of the end colours, (128, 0, 128), fails this. The width matters: around 0.5 a channel changes by 255 levels per 0.25 of the normalised value, so a centre pixel half a pixel off the middle stays within 3 levels only on a quad wider than 170 px
- [ ] #5 With edges on, a pixel on the shared edge of two elements is black (0, 0, 0), the edge colour, within 2/255 per channel; with edges off, it has the fringe colour
- [ ] #6 Camera::fit centres the box: for directions along -Z and along (1, 1, 1) and aspect ratios 1 and 2, the centre of a mesh's bounding box projects to the image centre within one pixel, and the whole box lies inside the image
- [ ] #7 A tool mesh renders in grey where it is in front of the blank, and the blank where the blank is in front (depth test)
- [ ] #8 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Public items documented; the theory chapter updated if a formula changed
- [ ] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
- [ ] #6 CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes
<!-- DOD:END -->
