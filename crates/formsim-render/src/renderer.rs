//! The renderer: pipelines and buffers on the caller's device, drawn into the caller's texture.

use crate::{Camera, RenderError, ShellMesh, ToolMesh};

/// How a frame is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderOptions {
    /// The fringe's range (min, max), with min <= max: [`fringe_colour`](crate::fringe_colour)
    /// gives each value's colour, and values outside the range take the end colours.
    pub range: (f32, f32),
    /// Whether the element edges are drawn, black (0, 0, 0), over the faces.
    pub edges: bool,
    /// The background in sRGB, each component from 0 to 1, alpha last: the image shows the
    /// component c as round(255·c).
    pub background: [f32; 4],
}

/// Draws a [`ShellMesh`] and [`ToolMesh`]es into a texture, on the caller's device.
///
/// [`set_shell`](Self::set_shell) and [`set_tools`](Self::set_tools) upload the scene when it
/// changes. Then, in each frame, [`prepare`](Self::prepare) writes the uniforms and sizes the
/// depth buffer, and [`render`](Self::render) records one render pass into the caller's
/// encoder. The pass clears the target to the background and its own depth buffer, then draws:
///
/// - the shell's faces, unlit: each pixel shows the colormap's colour of its value
///   ([`fringe_colour`](crate::fringe_colour)), so a value interpolated between two nodes shows
///   the colours in between, not a blend of the two end colours; or white without values.
///   Values per node are interpolated perspective-correct, WGSL's default, so that they are
///   linear in space, not on the screen. Values per element reach the shader unchanged, through
///   an attribute with flat interpolation (`@interpolate(flat)`): interpolating four equal
///   values need not return the value bit for bit, and a field at min = max would then speckle
///   red;
/// - with [`RenderOptions::edges`], each quad's four edges as black lines, which must not be
///   hidden by their own faces (WebGPU allows a depth bias only on triangles: offset the faces
///   away from the camera, or move the lines toward it), yet are hidden by a tool in front, even
///   a tool 0.5 mm in front of a 500 mm blank, as in contact;
/// - the tools, grey, shaded as [`ToolMesh`] says.
///
/// Everything is depth-tested against everything else, in a depth buffer of format
/// `Depth32Float`: one of 16 bits cannot tell a tool 0.5 mm from the blank at forming scale, and
/// the faces' depth bias must stay well below that distance too. Nothing is culled.
///
/// A scene or a frame too large for the device does not panic: [`set_shell`](Self::set_shell),
/// [`set_tools`](Self::set_tools) and [`prepare`](Self::prepare) return a [`RenderError`] when
/// the device cannot hold it, and the scene set before stays.
// The shaders are src/shaders/shell.wgsl (the faces and the edges) and src/shaders/tool.wgsl
// (the tools), included with include_str!. The private fields and types below are the
// scaffold's suggestion; the implementer may change them. The vertex and uniform data are
// plain arrays, such as [f32; 4] per shell vertex and [u32; 24] for the uniforms, which
// bytemuck::cast_slice takes without bytemuck's `derive` feature.
#[expect(dead_code, reason = "scaffold for FS-109")]
pub struct Renderer {
    /// Whether the target's format is sRGB, so that the shaders write linear values.
    target_srgb: bool,
    /// The uniforms: the view-projection, the camera's axis b (for the tools' shading), the
    /// range, and the kinds of target and of values.
    uniforms: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    /// Triangles, pushed away from the camera by a small depth bias.
    face_pipeline: wgpu::RenderPipeline,
    /// Lines, at their true depth.
    edge_pipeline: wgpu::RenderPipeline,
    tool_pipeline: wgpu::RenderPipeline,
    shell: Option<ShellBuffers>,
    tools: Option<ToolBuffers>,
    /// The kind of values that `set_shell` got, for the uniforms.
    values: u32,
    /// `Depth32Float`, made again when `prepare` gets another size.
    depth: Option<Depth>,
    /// What `prepare` keeps for `render`; `None` after a `prepare` that failed.
    frame: Option<Frame>,
}

/// The shell on the device: four vertices per quad, each [x, y, z, value], so that values per
/// node and per element share one layout (per element through the flat attribute); the faces'
/// triangles; the edges' lines.
#[expect(dead_code, reason = "scaffold for FS-109")]
struct ShellBuffers {
    vertices: wgpu::Buffer,
    faces: wgpu::Buffer,
    face_indices: u32,
    edges: wgpu::Buffer,
    edge_indices: u32,
}

/// All tools in one vertex and one index buffer.
#[expect(dead_code, reason = "scaffold for FS-109")]
struct ToolBuffers {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    count: u32,
}

/// The depth buffer and its size.
#[expect(dead_code, reason = "scaffold for FS-109")]
struct Depth {
    view: wgpu::TextureView,
    size: (u32, u32),
}

/// The clear colour, the background's linear values for an sRGB target and its sRGB values
/// otherwise; and whether the edges are drawn.
#[expect(dead_code, reason = "scaffold for FS-109")]
struct Frame {
    clear: wgpu::Color,
    edges: bool,
}

impl Renderer {
    /// Builds the pipelines for targets of `format`, on `device`: for the app, the device that
    /// eframe's wgpu backend gives, and the format of the texture the app renders into.
    ///
    /// The pixels show the sRGB colours of the colormap, the background and the edges with
    /// either kind of format, so the same frame reads back as the same bytes from
    /// `Rgba8Unorm` and from `Rgba8UnormSrgb`:
    ///
    /// - for an sRGB format (`format.is_srgb()`), the shaders write the colours' linear values,
    ///   which the hardware encodes back to sRGB, and the clear colour is the background's
    ///   linear values: wgpu takes a clear colour as linear for an sRGB target;
    /// - for any other format, the shaders write the sRGB values themselves, and the clear
    ///   colour is the background's sRGB values.
    ///
    /// The linear value of an sRGB component c is IEC 61966-2-1's: c/12.92 for c ≤ 0.04045,
    /// else ((c + 0.055)/1.055)^2.4. The shortcut c^2.2 puts the tests' background component
    /// 0.25 at about 61.5 instead of 63.75, outside their 2/255.
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Renderer {
        let _ = device;
        todo!("FS-109: the pipelines for {format:?}")
    }

    /// Uploads the shell: it replaces the previous one. A mesh without quads draws nothing,
    /// whatever its positions and values.
    ///
    /// # Errors
    ///
    /// On either error the previous shell stays, with its values:
    ///
    /// - [`RenderError::TooLarge`] if a buffer that the mesh needs would be larger than
    ///   `device.limits().max_buffer_size`, with the largest such buffer's size: checked
    ///   before any buffer is created;
    /// - [`RenderError::OutOfMemory`] if the device cannot allocate the buffers, or the memory
    ///   for their data cannot be reserved (`Vec::try_reserve_exact`).
    ///
    /// # Panics
    ///
    /// If a quad names a position that `positions` does not have, with a message that names
    /// the node ("node 7"); or if the values do not have one entry per position
    /// ([`Values::PerNode`](crate::Values::PerNode)) or per quad
    /// ([`Values::PerElement`](crate::Values::PerElement)), with a message that says "values".
    pub fn set_shell(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        mesh: &ShellMesh,
    ) -> Result<(), RenderError> {
        // For the implementer:
        // - An empty buffer cannot be bound: wgpu panics on an empty buffer slice. Test for
        //   quads, not positions.
        // - Catch an allocation that fails with an error scope, which in wgpu 30 is
        //   thread-local: let scope = device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
        //   create the buffers; then pollster::block_on(scope.pop()) is Some(error) if one
        //   failed (on native the future is ready at once). Pop it before writing the buffers
        //   with queue.write_buffer, in a scope of their own: create_buffer_init (wgpu::util)
        //   panics on a buffer whose allocation failed.
        let _ = (device, queue);
        todo!("FS-109: upload a shell of {} quads", mesh.quads.len())
    }

    /// Uploads the tools: they replace the previous ones. No tools, or tools without
    /// triangles, with or without positions, draw nothing.
    ///
    /// # Errors
    ///
    /// As [`set_shell`](Self::set_shell)'s: [`RenderError::TooLarge`] and
    /// [`RenderError::OutOfMemory`], and on either the previous tools stay.
    ///
    /// # Panics
    ///
    /// If a triangle names a position that its tool does not have, with a message that names
    /// the node ("node 5"): each tool's indices count from its own first position.
    pub fn set_tools(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        tools: &[ToolMesh],
    ) -> Result<(), RenderError> {
        let _ = (device, queue);
        todo!("FS-109: upload {} tools", tools.len())
    }

    /// Writes the uniforms for the next [`render`](Self::render): the camera's
    /// view-projection for the aspect ratio size.0/size.1, the camera's axis, the range and the
    /// kind of values; keeps the background and the edge flag; and creates the depth buffer
    /// when `size` (width, height in pixels, the size of the target that `render` gets)
    /// differs from the last one.
    ///
    /// # Errors
    ///
    /// - [`RenderError::InvalidSize`] if a side of `size` is above the device's largest
    ///   texture side, `device.limits().max_texture_dimension_2d`, checked before the depth
    ///   buffer is created;
    /// - [`RenderError::OutOfMemory`] if the device cannot allocate the depth buffer.
    ///
    /// After either, [`render`](Self::render) panics until a `prepare` succeeds: skip the
    /// frame.
    ///
    /// # Panics
    ///
    /// If a side of `size` is 0, with a message that says "size": skip drawing a viewport that
    /// has no pixels.
    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        size: (u32, u32),
        camera: &Camera,
        options: &RenderOptions,
    ) -> Result<(), RenderError> {
        let _ = (device, queue, camera, options);
        todo!("FS-109: prepare a frame of {size:?}")
    }

    /// Records the frame's render pass into `encoder`, drawing into `target`, a view of a
    /// texture of the format given to [`new`](Self::new) and of the size given to the last
    /// [`prepare`](Self::prepare).
    ///
    /// # Panics
    ///
    /// If [`prepare`](Self::prepare) has not been called, or the last call returned an error,
    /// with a message that says "prepare".
    pub fn render(&self, encoder: &mut wgpu::CommandEncoder, target: &wgpu::TextureView) {
        let _ = (encoder, target);
        todo!("FS-109: record the frame")
    }
}
