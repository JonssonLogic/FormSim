//! Offscreen rendering into an image, on a device of its own: for tests and image export.

use std::fmt;

use crate::renderer::{check_buffer_sizes, with_memory_scope};
use crate::{Camera, RenderOptions, Renderer, ShellMesh, ToolMesh};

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

/// Why the renderer could not do what was asked: [`render_to_image`] gave no image, or a
/// [`Renderer`](crate::Renderer) could not take the scene or prepare the frame.
///
/// A scene or an image too large for the device does not panic (owner decision, 2026-12-24,
/// FS-264): a buffer above the device's limit, or an allocation that fails, is an error that
/// gives its cause and its fix. On the device, both would otherwise reach wgpu's default error
/// handler, which panics; an allocation of the computer's memory that fails would abort.
///
/// Not `#[non_exhaustive]` (owner decision, 2026-12-23): the app's match over it, which gives
/// each variant its message ID (FS-113), stays exhaustive, so a new variant cannot reach a user
/// without one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RenderError {
    /// No adapter was found: no GPU, and no fallback (software) adapter either.
    NoAdapter,
    /// The adapter could not create a device, or not one with the limits that
    /// [`render_to_image`] requests.
    NoDevice {
        /// wgpu's reason.
        reason: String,
    },
    /// The image size has a side of 0, or a side above the device's largest texture; the size
    /// given to [`Renderer::prepare`](crate::Renderer::prepare), a side above it.
    InvalidSize {
        /// The width asked for.
        width: u32,
        /// The height asked for.
        height: u32,
        /// The device's largest texture side, `max_texture_dimension_2d`.
        limit: u32,
    },
    /// A buffer would be larger than the device allows, its `max_buffer_size`: the shell or the
    /// tools have too many elements, or the image too many pixels. Checked before the buffer is
    /// created.
    TooLarge {
        /// The size of the largest buffer that does not fit, in bytes.
        bytes: u64,
        /// The device's largest buffer, `max_buffer_size`, in bytes.
        limit: u64,
    },
    /// The graphics device or the computer ran out of memory: an allocation on the device
    /// failed, or the memory for the image's pixels or a mesh's data could not be reserved.
    OutOfMemory,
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
            RenderError::TooLarge { bytes, limit } => write!(
                f,
                "the scene needs a buffer of {bytes} bytes on the graphics device, which allows \
                 at most {limit} bytes in one buffer: show a coarser mesh, or render a smaller \
                 image"
            ),
            RenderError::OutOfMemory => write!(
                f,
                "the graphics device or the computer ran out of memory: close other programs \
                 that use the graphics device, show a coarser mesh, or render a smaller image"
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
/// - It is requested with WebGPU's default limits, `wgpu::Limits::default()`, whatever more the
///   adapter offers, so that what renders does not depend on the machine: textures up to 8192
///   pixels a side (`max_texture_dimension_2d`) and buffers up to 256 MiB, 2^28 bytes
///   (`max_buffer_size`). The largest image, 8192 × 8192 pixels, needs a readback buffer of
///   exactly 2^28 bytes.
/// - The frame is drawn by a [`Renderer`](crate::Renderer) into a texture of format
///   `Rgba8UnormSrgb`, and copied into a buffer whose rows are padded to wgpu's
///   `COPY_BYTES_PER_ROW_ALIGNMENT` (256 bytes); the padding is removed from the [`Image`].
/// - It blocks until the image is read back, and while another call runs: call it off the
///   app's UI thread, which never blocks (ARCHITECTURE.md, "Threads and determinism").
/// - Calls run one at a time in a process: a lock is held from the request for the device
///   until the device is dropped, and a call that panicked does not block the next one. The
///   fallback adapter (WARP, wgpu 30) crashes the process with an access violation when several
///   of its devices draw at once, as the tests, which run in parallel, would make it do on CI.
///
/// # Errors
///
/// - [`RenderError::InvalidSize`] for a side of 0 or above `max_texture_dimension_2d`, 8192;
/// - [`RenderError::TooLarge`] for a readback buffer, the padded rows times the height, above
///   `max_buffer_size` (no size that passes the check above gives one with these limits), and
///   for the meshes as [`Renderer::set_shell`](crate::Renderer::set_shell) and
///   [`Renderer::set_tools`](crate::Renderer::set_tools) say: each checked before the buffer
///   is created;
/// - [`RenderError::OutOfMemory`] when an allocation on the device fails, caught by an
///   out-of-memory error scope around the creation of the texture and the readback buffer (the
///   renderer's own creation in `Renderer::new` is not covered) and the submission of the
///   frame, or when the image's pixels cannot be reserved (`Vec::try_reserve_exact`);
/// - [`RenderError::NoAdapter`]; [`RenderError::NoDevice`], also for an adapter that cannot
///   give the limits above; and [`RenderError::Readback`].
///
/// Each of them is returned, not left to wgpu's default error handler, which would panic.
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
    render_with(
        wgpu::Backends::PRIMARY,
        &wgpu::Limits::default(),
        shell,
        tools,
        camera,
        options,
        size,
    )
}

/// The lock that runs one [`render_to_image`] at a time.
static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// [`render_to_image`] on the given backends and with the given limits, under its lock.
/// `wgpu::Backends::empty()` finds no adapter, and a small `max_buffer_size` makes a readback
/// buffer too large: the unit tests below use both.
fn render_with(
    backends: wgpu::Backends,
    limits: &wgpu::Limits,
    shell: &ShellMesh,
    tools: &[ToolMesh],
    camera: &Camera,
    options: &RenderOptions,
    size: (u32, u32),
) -> Result<Image, RenderError> {
    // The scaffold implements the lock, which the tests need on CI. It is dropped after
    // everything below, the device included.
    let _one_at_a_time = ONE_AT_A_TIME
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
    descriptor.backends = backends;
    let instance = wgpu::Instance::new(descriptor);
    let request = |force_fallback_adapter: bool| {
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            force_fallback_adapter,
            ..Default::default()
        }))
    };
    let adapter = request(false)
        .or_else(|_| request(true))
        .map_err(|_| RenderError::NoAdapter)?;
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("formsim-render offscreen"),
        required_limits: limits.clone(),
        ..Default::default()
    }))
    .map_err(|error| RenderError::NoDevice {
        reason: error.to_string(),
    })?;
    render_on(&device, &queue, shell, tools, camera, options, size)
}

/// The offscreen frame on `device`: the texture, the renderer, the copy and the readback.
fn render_on(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    shell: &ShellMesh,
    tools: &[ToolMesh],
    camera: &Camera,
    options: &RenderOptions,
    size: (u32, u32),
) -> Result<Image, RenderError> {
    const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
    let (width, height) = size;
    let limit = device.limits().max_texture_dimension_2d;
    if width == 0 || height == 0 || width > limit || height > limit {
        return Err(RenderError::InvalidSize {
            width,
            height,
            limit,
        });
    }
    // Rows of the copy are padded to 256 bytes.
    let row = 4 * u64::from(width);
    let alignment = u64::from(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let padded_row = row.div_ceil(alignment) * alignment;
    let readback_bytes = padded_row * u64::from(height);
    check_buffer_sizes(device, &[readback_bytes])?;
    let mut pixels: Vec<u8> = Vec::new();
    pixels
        .try_reserve_exact(4 * width as usize * height as usize)
        .map_err(|_| RenderError::OutOfMemory)?;

    let mut renderer = Renderer::new(device, FORMAT);
    renderer.set_shell(device, queue, shell)?;
    renderer.set_tools(device, queue, tools)?;
    renderer.prepare(device, queue, size, camera, options)?;

    let extent = wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let (texture, readback) = with_memory_scope(device, || {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("formsim-render image"),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("formsim-render readback"),
            size: readback_bytes,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        (texture, readback)
    })?;
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    with_memory_scope(device, || {
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("formsim-render image"),
        });
        renderer.render(&mut encoder, &view);
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_row as u32),
                    rows_per_image: Some(height),
                },
            },
            extent,
        );
        queue.submit([encoder.finish()]);
    })?;

    let (sender, receiver) = std::sync::mpsc::channel();
    readback.map_async(wgpu::MapMode::Read, .., move |result| {
        // The receiver is waiting below; a send that fails changes nothing.
        let _ = sender.send(result);
    });
    let readback_error = |reason: String| RenderError::Readback { reason };
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .map_err(|error| readback_error(error.to_string()))?;
    receiver
        .recv()
        .map_err(|error| readback_error(error.to_string()))?
        .map_err(|error| readback_error(error.to_string()))?;
    {
        let mapped = readback
            .get_mapped_range(..)
            .map_err(|error| readback_error(error.to_string()))?;
        let (row, padded_row) = (row as usize, padded_row as usize);
        for y in 0..height as usize {
            pixels.extend_from_slice(&mapped[y * padded_row..y * padded_row + row]);
        }
    }
    readback.unmap();
    Ok(Image {
        width,
        height,
        pixels,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The unit tests' camera, which frames the unit cube from above, and options.
    fn view() -> (Camera, RenderOptions) {
        let camera = Camera::fit([0.0; 3], [1.0; 3], [0.0, 0.0, -1.0], 1.0);
        let options = RenderOptions {
            range: (0.0, 1.0),
            edges: false,
            background: [0.0, 0.0, 0.0, 1.0],
        };
        (camera, options)
    }

    /// AC #1: no adapter is an error, not a panic.
    #[test]
    fn no_adapter_is_an_error_not_a_panic() {
        let (camera, options) = view();
        let result = render_with(
            wgpu::Backends::empty(),
            &wgpu::Limits::default(),
            &ShellMesh::default(),
            &[],
            &camera,
            &options,
            (8, 8),
        );
        assert_eq!(result, Err(RenderError::NoAdapter));
    }

    /// A readback buffer above the device's `max_buffer_size` is `TooLarge`, checked before it
    /// is created, and one of exactly `max_buffer_size` bytes is not. At 64 pixels a row is 256
    /// bytes, so 64 × 64 pixels need 16384 bytes, and 64 × 16 pixels 4096, the limit here.
    #[test]
    fn a_readback_buffer_above_the_device_limit_is_too_large() {
        let (camera, options) = view();
        let limits = wgpu::Limits {
            max_buffer_size: 4096,
            ..wgpu::Limits::default()
        };
        let render = |size| {
            render_with(
                wgpu::Backends::PRIMARY,
                &limits,
                &ShellMesh::default(),
                &[],
                &camera,
                &options,
                size,
            )
        };
        assert_eq!(
            render((64, 64)),
            Err(RenderError::TooLarge {
                bytes: 16384,
                limit: 4096
            })
        );
        let image = render((64, 16)).unwrap_or_else(|e| panic!("64 × 16 pixels: {e}"));
        assert_eq!(
            (image.width, image.height, image.pixels.len()),
            (64, 16, 4096)
        );
        // At 17 pixels a row of 68 bytes pads to 256: 17 rows need 4352 bytes, where the
        // unpadded 4 · 17 · 17 = 1156 would pass the limit.
        assert_eq!(
            render((17, 17)),
            Err(RenderError::TooLarge {
                bytes: 4352,
                limit: 4096
            })
        );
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
        let too_large = RenderError::TooLarge {
            bytes: 300_000_000,
            limit: 268_435_456,
        }
        .to_string();
        assert!(
            too_large.contains("300000000 bytes")
                && too_large.contains("at most 268435456 bytes")
                && too_large.contains("coarser mesh")
                && too_large.contains("smaller image"),
            "{too_large}"
        );
        let memory = RenderError::OutOfMemory.to_string();
        assert!(
            memory.contains("ran out of memory") && memory.contains("close other programs"),
            "{memory}"
        );
        let readback = RenderError::Readback {
            reason: "lost".to_string(),
        }
        .to_string();
        assert!(readback.contains("(lost)"), "{readback}");
    }
}
