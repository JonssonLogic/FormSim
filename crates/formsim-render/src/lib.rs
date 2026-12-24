//! GPU renderer (wgpu) with no GUI-framework dependency, so it can be embedded elsewhere.
//!
//! Part of FormSim. M1 (FS-109) draws a formed blank and its tools:
//!
//! - [`ShellMesh`]: the blank's quads, with an optional scalar per node or per element that is
//!   shown as a fringe through the colormap of [`colormap()`];
//! - [`ToolMesh`]: a rigid tool's triangles, drawn in grey;
//! - [`Camera`]: an orbit camera, with [`Camera::fit`] to frame a box and
//!   [`Camera::project`] to find where a point appears in an image;
//! - [`Renderer`]: draws into a texture that the caller provides, on the caller's device, so
//!   that the app (FS-113) can show it with eframe's device;
//! - [`render_to_image`]: renders offscreen into an [`Image`] on a device of its own, for tests
//!   and image export; it accepts a fallback (software) adapter, so it runs on CI without a GPU.
//!
//! The renderer takes plain arrays, not results files: the app turns a results state into a
//! [`ShellMesh`]. It depends on no GUI framework (ARCHITECTURE.md, "Components"), and positions
//! and values are f32, as stored results are (ADR-0005).
//!
//! **Colours** are sRGB throughout: the colormap's stops, the background and the pixels of an
//! [`Image`] are sRGB values, whatever the format of the target texture
//! ([`Renderer::new`]).
//!
//! **Errors:** a scene or an image too large for the device does not panic. A buffer above the
//! device's limits, or an allocation that fails, is a [`RenderError`] that gives its cause and
//! its fix (FS-264). A mistake in the caller's data, such as a quad that names a node that does
//! not exist, panics with a message that names it.
//!
//! wgpu is re-exported, so that a client uses the version this crate was built with: the app
//! must hand the renderer a device of the same wgpu version as eframe's (FS-113).

mod camera;
mod colormap;
mod mesh;
mod offscreen;
mod renderer;

pub use camera::{Camera, FIT_FOV_Y};
pub use colormap::{colormap, fringe_colour};
pub use mesh::{ShellMesh, ToolMesh, Values};
pub use offscreen::{Image, RenderError, render_to_image};
pub use renderer::{RenderOptions, Renderer};
pub use wgpu;
