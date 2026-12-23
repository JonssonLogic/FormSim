//! Offscreen rendering into an image, on a device of its own: for tests and image export.

use std::fmt;

use crate::{Camera, RenderOptions, ShellMesh, ToolMesh};

/// An RGBA8 image in sRGB: `pixels` holds the rows top to bottom, each row left to right, four
/// bytes (R, G, B, A) per pixel and no padding, so `pixels.len() == 4 · width · height`. A is
/// 255 where the scene is drawn, and the background's alpha elsewhere.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    /// The width in pixels.
    pub width: u32,
    /// The height in pixels.
    pub height: u32,
    /// The pixels, row by row from the top.
    pub pixels: Vec<u8>,
}

impl Image {
    /// The pixel in column `x` (from the left) and row `y` (from the top).
    ///
    /// # Panics
    ///
    /// If `x` is not below the width or `y` not below the height.
    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        assert!(
            x < self.width && y < self.height,
            "Image::pixel: ({x}, {y}) is outside the image of {} × {} pixels",
            self.width,
            self.height
        );
        let start = 4 * (y as usize * self.width as usize + x as usize);
        [
            self.pixels[start],
            self.pixels[start + 1],
            self.pixels[start + 2],
            self.pixels[start + 3],
        ]
    }
}

/// Why [`render_to_image`] gave no image.
///
/// Not `#[non_exhaustive]` (owner decision, 2026-12-23): the app's match over it, which gives
/// each variant its message ID (FS-111), stays exhaustive, so a new variant cannot reach a user
/// without one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RenderError {
    /// No adapter was found: no GPU, and no fallback (software) adapter either.
    NoAdapter,
    /// The adapter could not create a device.
    NoDevice {
        /// wgpu's reason.
        reason: String,
    },
    /// The image size has a side of 0, or a side above the device's largest texture.
    InvalidSize {
        /// The width asked for.
        width: u32,
        /// The height asked for.
        height: u32,
        /// The device's largest texture side, `max_texture_dimension_2d`.
        limit: u32,
    },
    /// Reading the rendered image back from the device failed.
    Readback {
        /// wgpu's reason.
        reason: String,
    },
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RenderError::NoAdapter => write!(
                f,
                "no graphics adapter was found, not even a software one: install or update the \
                 graphics driver (DirectX 12 or Vulkan); on Windows the WARP adapter is the \
                 software fallback"
            ),
            RenderError::NoDevice { reason } => write!(
                f,
                "the graphics adapter could not create a device ({reason}): update the graphics \
                 driver"
            ),
            RenderError::InvalidSize {
                width,
                height,
                limit,
            } => write!(
                f,
                "an image of {width} × {height} pixels cannot be rendered: each side must be at \
                 least 1 and at most {limit} pixels"
            ),
            RenderError::Readback { reason } => write!(
                f,
                "the rendered image could not be read back from the graphics device ({reason}): \
                 try again, or update the graphics driver"
            ),
        }
    }
}

impl std::error::Error for RenderError {}

/// Renders the shell and the tools into an image of `size` (width, height) pixels, offscreen,
/// on a device of its own, and returns its sRGB pixels: green reads (0, 255, 0).
///
/// - The device comes from the primary backends (DirectX 12, Vulkan or Metal): first the
///   default adapter, and if there is none, the fallback (software) adapter, such as WARP on
///   Windows, which CI uses (it has no GPU).
/// - The frame is drawn by a [`Renderer`](crate::Renderer) into a texture of format
///   `Rgba8UnormSrgb`, and copied into a buffer whose rows are padded to wgpu's
///   `COPY_BYTES_PER_ROW_ALIGNMENT` (256 bytes); the padding is removed from the [`Image`].
/// - Calls run one at a time in a process: a lock is held from the request for the device
///   until the device is dropped, and a call that panicked does not block the next one. The
///   fallback adapter (WARP, wgpu 30) crashes the process with an access violation when several
///   of its devices draw at once, as the tests, which run in parallel, would make it do on CI.
///   The scaffold implements the lock.
///
/// # Errors
///
/// - [`RenderError::InvalidSize`] for a side of 0 or above the device's
///   `max_texture_dimension_2d`;
/// - [`RenderError::NoAdapter`], [`RenderError::NoDevice`] and [`RenderError::Readback`] as
///   they say. None of them panics.
///
/// # Panics
///
/// As [`Renderer::set_shell`](crate::Renderer::set_shell) and
/// [`Renderer::set_tools`](crate::Renderer::set_tools), for meshes that name positions they do
/// not have, or values that do not match the mesh.
pub fn render_to_image(
    shell: &ShellMesh,
    tools: &[ToolMesh],
    camera: &Camera,
    options: &RenderOptions,
    size: (u32, u32),
) -> Result<Image, RenderError> {
    // Dropped after everything render_with made, the device included.
    let _one_at_a_time = ONE_AT_A_TIME
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    render_with(wgpu::Backends::PRIMARY, shell, tools, camera, options, size)
}

/// The lock that runs one [`render_to_image`] at a time.
static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// [`render_to_image`] on the given backends, under its lock; `wgpu::Backends::empty()` finds
/// no adapter, which the unit test below uses.
fn render_with(
    backends: wgpu::Backends,
    shell: &ShellMesh,
    tools: &[ToolMesh],
    camera: &Camera,
    options: &RenderOptions,
    size: (u32, u32),
) -> Result<Image, RenderError> {
    let _ = (backends, shell, tools, camera, options);
    todo!("FS-109: render an image of {size:?}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// AC #1: no adapter is an error, not a panic.
    #[test]
    #[ignore = "FS-109"]
    fn no_adapter_is_an_error_not_a_panic() {
        let shell = ShellMesh::default();
        let camera = Camera::fit([0.0; 3], [1.0; 3], [0.0, 0.0, -1.0], 1.0);
        let options = RenderOptions {
            range: (0.0, 1.0),
            edges: false,
            background: [0.0, 0.0, 0.0, 1.0],
        };
        let result = render_with(
            wgpu::Backends::empty(),
            &shell,
            &[],
            &camera,
            &options,
            (8, 8),
        );
        assert_eq!(result, Err(RenderError::NoAdapter));
    }

    /// The messages give the cause and the fix, with the numbers.
    #[test]
    fn render_error_messages_give_the_cause_and_the_fix() {
        let size = RenderError::InvalidSize {
            width: 0,
            height: 10,
            limit: 8192,
        }
        .to_string();
        assert!(
            size.contains("0 × 10") && size.contains("at most 8192"),
            "{size}"
        );
        let device = RenderError::NoDevice {
            reason: "out of memory".to_string(),
        }
        .to_string();
        assert!(
            device.contains("(out of memory)") && device.contains("update the graphics driver"),
            "{device}"
        );
        assert!(RenderError::NoAdapter.to_string().contains("WARP"));
        let readback = RenderError::Readback {
            reason: "lost".to_string(),
        }
        .to_string();
        assert!(readback.contains("(lost)"), "{readback}");
    }
}
