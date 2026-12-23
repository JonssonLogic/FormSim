//! The renderer: pipelines and buffers on the caller's device, drawn into the caller's texture.

use crate::{Camera, ShellMesh, ToolMesh};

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
///   the colours in between, not a blend of the two end colours; or white without values;
/// - with [`RenderOptions::edges`], each quad's four edges as black lines, which must not be
///   hidden by their own faces (WebGPU allows a depth bias only on triangles: offset the faces
///   away from the camera, or move the lines toward it), yet are hidden by a tool in front;
/// - the tools, grey (R = G = B), shaded by the angle between the face and the line of sight.
///
/// Everything is depth-tested against everything else, and nothing is culled.
///
/// The shaders are `src/shaders/shell.wgsl` (the faces and the edges) and
/// `src/shaders/tool.wgsl` (the tools), included with `include_str!`. The private fields and
/// types are the scaffold's suggestion; the implementer may change them.
#[expect(dead_code, reason = "scaffold for FS-109")]
pub struct Renderer {
    /// Whether the target's format is sRGB, so that the shaders write linear values.
    target_srgb: bool,
    /// The uniforms: the view-projection, the eye, the range, and the kinds of target and of
    /// values.
    uniforms: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    /// Triangles, pushed away from the camera by a depth bias.
    face_pipeline: wgpu::RenderPipeline,
    /// Lines, at their true depth.
    edge_pipeline: wgpu::RenderPipeline,
    tool_pipeline: wgpu::RenderPipeline,
    shell: Option<ShellBuffers>,
    tools: Option<ToolBuffers>,
    /// The kind of values that `set_shell` got, for the uniforms.
    values: u32,
    /// Made again when `prepare` gets another size.
    depth: Option<Depth>,
    /// What `prepare` keeps for `render`.
    frame: Option<Frame>,
}

/// The shell on the device: four vertices per quad, each with its position and value, so that
/// values per node and per element take the same path; the faces' triangles; the edges' lines.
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

/// The clear colour, in the target's encoding, and whether the edges are drawn.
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
    /// either kind of format: for an sRGB format (`format.is_srgb()`) the shaders write the
    /// colours' linear values, which the hardware encodes back to sRGB; for any other format
    /// they write the sRGB values themselves. So the same frame reads back as the same bytes
    /// from `Rgba8Unorm` and from `Rgba8UnormSrgb`.
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Renderer {
        let _ = device;
        todo!("FS-109: the pipelines for {format:?}")
    }

    /// Uploads the shell: it replaces the previous one. An empty mesh draws nothing.
    ///
    /// # Panics
    ///
    /// If a quad names a position that `positions` does not have, with a message that names
    /// the node ("node 7"); or if the values do not have one entry per position
    /// ([`Values::PerNode`](crate::Values::PerNode)) or per quad
    /// ([`Values::PerElement`](crate::Values::PerElement)), with a message that says "values".
    pub fn set_shell(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, mesh: &ShellMesh) {
        let _ = (device, queue);
        todo!("FS-109: upload a shell of {} quads", mesh.quads.len())
    }

    /// Uploads the tools: they replace the previous ones. No tools, or tools without
    /// triangles, draw nothing.
    ///
    /// # Panics
    ///
    /// If a triangle names a position that its tool does not have, with a message that names
    /// the node ("node 5").
    pub fn set_tools(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, tools: &[ToolMesh]) {
        let _ = (device, queue);
        todo!("FS-109: upload {} tools", tools.len())
    }

    /// Writes the uniforms for the next [`render`](Self::render): the camera's
    /// view-projection for the aspect ratio size.0/size.1, the eye, the range and the kind of
    /// values; keeps the background and the edge flag; and creates the depth buffer when
    /// `size` (width, height in pixels, the size of the target that `render` gets) differs from
    /// the last one.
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
    ) {
        let _ = (device, queue, camera, options);
        todo!("FS-109: prepare a frame of {size:?}")
    }

    /// Records the frame's render pass into `encoder`, drawing into `target`, a view of a
    /// texture of the format given to [`new`](Self::new) and of the size given to the last
    /// [`prepare`](Self::prepare).
    ///
    /// # Panics
    ///
    /// If [`prepare`](Self::prepare) has not been called, with a message that says "prepare".
    pub fn render(&self, encoder: &mut wgpu::CommandEncoder, target: &wgpu::TextureView) {
        let _ = (encoder, target);
        todo!("FS-109: record the frame")
    }
}
