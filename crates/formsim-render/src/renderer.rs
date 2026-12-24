//! The renderer: pipelines and buffers on the caller's device, drawn into the caller's texture.

use crate::{Camera, RenderError, ShellMesh, ToolMesh, Values};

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
// (the tools), included with include_str!. The vertex and uniform data are plain arrays, which
// bytemuck::cast_slice takes without bytemuck's `derive` feature.
pub struct Renderer {
    /// Whether the target's format is sRGB, so that the shaders write linear values.
    target_srgb: bool,
    /// The uniforms: the view-projection, the camera's axis b (for the tools' shading), the
    /// range, and the kinds of target and of values.
    uniforms: wgpu::Buffer,
    /// What `uniforms` holds, as words: the shell's kind of values changes it in `set_shell`.
    uniform_words: [u32; UNIFORM_WORDS],
    bind_group: wgpu::BindGroup,
    /// Triangles, pushed away from the camera by a small depth bias.
    face_pipeline: wgpu::RenderPipeline,
    /// Lines, at their true depth.
    edge_pipeline: wgpu::RenderPipeline,
    tool_pipeline: wgpu::RenderPipeline,
    shell: Option<ShellBuffers>,
    tools: Option<ToolBuffers>,
    /// `Depth32Float`, made again when `prepare` gets another size.
    depth: Option<Depth>,
    /// What `prepare` keeps for `render`; `None` after a `prepare` that failed.
    frame: Option<Frame>,
}

/// The uniforms in 32-bit words: the view-projection (16, column-major), the camera's axis b
/// (4, the last unused), the range (4: min, max, and two unused) and the flags (4: sRGB target,
/// kind of values, and two unused). The same struct is in both shaders.
const UNIFORM_WORDS: usize = 28;
const WORD_AXIS: usize = 16;
const WORD_RANGE: usize = 20;
const WORD_SRGB: usize = 24;
const WORD_VALUES: usize = 25;

/// The kinds of values, in the shader's flags.
const VALUES_NONE: u32 = 0;
const VALUES_PER_NODE: u32 = 1;
const VALUES_PER_ELEMENT: u32 = 2;

/// Bytes of a shell vertex: x, y, z, value.
const SHELL_VERTEX_BYTES: u64 = 16;
/// Bytes of a tool vertex: position and the triangle's normal.
const TOOL_VERTEX_BYTES: u64 = 24;

/// The depth buffer's format: 32 bits, so that a tool 0.5 mm from the blank is told apart at
/// forming scale.
const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// The faces' depth bias, away from the camera: a constant of 4 steps of the depth buffer (about
/// 2.4·10⁻⁷ of the depth range at the scales used: 0.03 mm at 1100 mm, forming scale) and twice
/// the depth's slope over a pixel, which covers the difference between a line's depth and a
/// triangle's at a pixel next to it.
const FACE_BIAS: wgpu::DepthBiasState = wgpu::DepthBiasState {
    constant: 4,
    slope_scale: 2.0,
    clamp: 0.0,
};

/// The shell on the device: four vertices per quad, each [x, y, z, value], so that values per
/// node and per element share one layout (per element through the flat attribute); the faces'
/// triangles; the edges' lines.
struct ShellBuffers {
    vertices: wgpu::Buffer,
    faces: wgpu::Buffer,
    face_indices: u32,
    edges: wgpu::Buffer,
    edge_indices: u32,
}

/// All tools in one vertex buffer: three vertices per triangle, each with the triangle's normal.
struct ToolBuffers {
    vertices: wgpu::Buffer,
    count: u32,
}

/// The depth buffer and its size.
struct Depth {
    view: wgpu::TextureView,
    size: (u32, u32),
}

/// The clear colour, the background's linear values for an sRGB target and its sRGB values
/// otherwise; and whether the edges are drawn.
struct Frame {
    clear: wgpu::Color,
    edges: bool,
}

/// Runs `f`, which creates or submits resources, in an out-of-memory error scope: a failed
/// allocation is [`RenderError::OutOfMemory`], not wgpu's default handler's panic. (A scope is
/// thread-local in wgpu 30; on native the future of `pop` is ready at once.)
pub(crate) fn with_memory_scope<T>(
    device: &wgpu::Device,
    f: impl FnOnce() -> T,
) -> Result<T, RenderError> {
    let scope = device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
    let value = f();
    if pollster::block_on(scope.pop()).is_some() {
        Err(RenderError::OutOfMemory)
    } else {
        Ok(value)
    }
}

/// [`RenderError::TooLarge`] if the largest of the buffers of `sizes` is above the device's
/// `max_buffer_size`: checked before any buffer is created.
pub(crate) fn check_buffer_sizes(device: &wgpu::Device, sizes: &[u64]) -> Result<(), RenderError> {
    let limit = device.limits().max_buffer_size;
    let bytes = sizes.iter().copied().max().unwrap_or(0);
    if bytes > limit {
        Err(RenderError::TooLarge { bytes, limit })
    } else {
        Ok(())
    }
}

/// A vector with room for `count` items, or [`RenderError::OutOfMemory`].
fn reserved<T>(count: usize) -> Result<Vec<T>, RenderError> {
    let mut vec = Vec::new();
    vec.try_reserve_exact(count)
        .map_err(|_| RenderError::OutOfMemory)?;
    Ok(vec)
}

/// The size in bytes of `count` items of `bytes` each.
fn bytes_of(count: usize, bytes: u64) -> u64 {
    (count as u64).saturating_mul(bytes)
}

/// Creates one buffer per `(label, usage, data)` of `parts`, in an out-of-memory scope, and then
/// writes the data in another: `create_buffer_init` panics on a buffer whose allocation failed.
/// No part is empty: wgpu panics on an empty buffer slice.
fn create_buffers(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    parts: &[(&str, wgpu::BufferUsages, &[u8])],
) -> Result<Vec<wgpu::Buffer>, RenderError> {
    let buffers = with_memory_scope(device, || {
        parts
            .iter()
            .map(|&(label, usage, data)| {
                device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some(label),
                    size: data.len() as u64,
                    usage: usage | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                })
            })
            .collect::<Vec<_>>()
    })?;
    with_memory_scope(device, || {
        for (buffer, &(_, _, data)) in buffers.iter().zip(parts) {
            queue.write_buffer(buffer, 0, data);
        }
    })?;
    Ok(buffers)
}

/// The linear value of an sRGB component c, IEC 61966-2-1: c/12.92 for c ≤ 0.04045, else
/// ((c + 0.055)/1.055)^2.4. (The shortcut c^2.2 is not it.)
fn srgb_to_linear(c: f32) -> f64 {
    let c = f64::from(c);
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// The unit normal of the triangle (a, b, c), or zero for a degenerate one, computed in f64.
fn triangle_normal(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    let e1: [f64; 3] = std::array::from_fn(|k| f64::from(b[k]) - f64::from(a[k]));
    let e2: [f64; 3] = std::array::from_fn(|k| f64::from(c[k]) - f64::from(a[k]));
    let n = [
        e1[1] * e2[2] - e1[2] * e2[1],
        e1[2] * e2[0] - e1[0] * e2[2],
        e1[0] * e2[1] - e1[1] * e2[0],
    ];
    let length = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if length > 0.0 && length.is_finite() {
        n.map(|x| (x / length) as f32)
    } else {
        [0.0; 3]
    }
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
        let target_srgb = format.is_srgb();
        let uniform_bytes = (UNIFORM_WORDS * 4) as u64;
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("formsim-render uniforms"),
            size: uniform_bytes,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("formsim-render bind group layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(uniform_bytes),
                },
                count: None,
            }],
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("formsim-render bind group"),
            layout: &bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            }],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("formsim-render pipeline layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let shell_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("formsim-render shell"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/shell.wgsl").into()),
        });
        let tool_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("formsim-render tool"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/tool.wgsl").into()),
        });
        let shell_attributes = [
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x3,
                offset: 0,
                shader_location: 0,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32,
                offset: 12,
                shader_location: 1,
            },
        ];
        let tool_attributes = [
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x3,
                offset: 0,
                shader_location: 0,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x3,
                offset: 12,
                shader_location: 1,
            },
        ];
        let shell_buffer = wgpu::VertexBufferLayout {
            array_stride: SHELL_VERTEX_BYTES,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &shell_attributes,
        };
        let tool_buffer = wgpu::VertexBufferLayout {
            array_stride: TOOL_VERTEX_BYTES,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &tool_attributes,
        };
        let targets = [Some(wgpu::ColorTargetState {
            format,
            blend: None,
            write_mask: wgpu::ColorWrites::ALL,
        })];
        let pipeline = |label: &str,
                        module: &wgpu::ShaderModule,
                        buffer: &wgpu::VertexBufferLayout<'_>,
                        fragment: &str,
                        topology: wgpu::PrimitiveTopology,
                        compare: wgpu::CompareFunction,
                        bias: wgpu::DepthBiasState| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module,
                    entry_point: Some("vs_main"),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    buffers: std::slice::from_ref(&Some(buffer.clone())),
                },
                primitive: wgpu::PrimitiveState {
                    topology,
                    cull_mode: None,
                    ..wgpu::PrimitiveState::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(compare),
                    stencil: wgpu::StencilState::default(),
                    bias,
                }),
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module,
                    entry_point: Some(fragment),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    targets: &targets,
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let no_bias = wgpu::DepthBiasState::default();
        let face_pipeline = pipeline(
            "formsim-render faces",
            &shell_module,
            &shell_buffer,
            "fs_main",
            wgpu::PrimitiveTopology::TriangleList,
            wgpu::CompareFunction::Less,
            FACE_BIAS,
        );
        let edge_pipeline = pipeline(
            "formsim-render edges",
            &shell_module,
            &shell_buffer,
            "fs_edge",
            wgpu::PrimitiveTopology::LineList,
            wgpu::CompareFunction::LessEqual,
            no_bias,
        );
        let tool_pipeline = pipeline(
            "formsim-render tools",
            &tool_module,
            &tool_buffer,
            "fs_main",
            wgpu::PrimitiveTopology::TriangleList,
            wgpu::CompareFunction::Less,
            no_bias,
        );
        let mut uniform_words = [0_u32; UNIFORM_WORDS];
        uniform_words[WORD_SRGB] = u32::from(target_srgb);
        uniform_words[WORD_VALUES] = VALUES_NONE;
        Renderer {
            target_srgb,
            uniforms,
            uniform_words,
            bind_group,
            face_pipeline,
            edge_pipeline,
            tool_pipeline,
            shell: None,
            tools: None,
            depth: None,
            frame: None,
        }
    }

    /// Writes the uniforms' words to the device.
    fn write_uniforms(&self, queue: &wgpu::Queue) {
        queue.write_buffer(&self.uniforms, 0, bytemuck::cast_slice(&self.uniform_words));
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
        let nodes = mesh.positions.len();
        for (k, quad) in mesh.quads.iter().enumerate() {
            for &node in quad {
                assert!(
                    (node as usize) < nodes,
                    "Renderer::set_shell: quad {k} names node {node}, but the mesh has {nodes} \
                     positions"
                );
            }
        }
        let (kind, values) = match &mesh.values {
            None => (VALUES_NONE, None),
            Some(Values::PerNode(v)) => {
                assert!(
                    v.len() == nodes,
                    "Renderer::set_shell: {} values per node for {nodes} positions: one value \
                     per position",
                    v.len()
                );
                (VALUES_PER_NODE, Some(v))
            }
            Some(Values::PerElement(v)) => {
                assert!(
                    v.len() == mesh.quads.len(),
                    "Renderer::set_shell: {} values per element for {} quads: one value per quad",
                    v.len(),
                    mesh.quads.len()
                );
                (VALUES_PER_ELEMENT, Some(v))
            }
        };
        let quads = mesh.quads.len();
        if quads == 0 {
            self.shell = None;
            self.uniform_words[WORD_VALUES] = kind;
            self.write_uniforms(queue);
            return Ok(());
        }
        // The sizes, before anything is created or reserved.
        let vertex_bytes = bytes_of(4 * quads, SHELL_VERTEX_BYTES);
        let sizes = [vertex_bytes, bytes_of(6 * quads, 4), bytes_of(8 * quads, 4)];
        check_buffer_sizes(device, &sizes)?;
        let limit = device.limits().max_buffer_size;
        let vertex_count = u32::try_from(4 * quads).map_err(|_| RenderError::TooLarge {
            bytes: vertex_bytes,
            limit,
        })?;
        // The data: four vertices per quad.
        let mut vertices: Vec<[f32; 4]> = reserved(4 * quads)?;
        let mut faces: Vec<u32> = reserved(6 * quads)?;
        let mut edges: Vec<u32> = reserved(8 * quads)?;
        for (k, quad) in mesh.quads.iter().enumerate() {
            for &node in quad {
                let p = mesh.positions[node as usize];
                let value = match (&mesh.values, values) {
                    (Some(Values::PerNode(_)), Some(v)) => v[node as usize],
                    (Some(Values::PerElement(_)), Some(v)) => v[k],
                    _ => 0.0,
                };
                vertices.push([p[0], p[1], p[2], value]);
            }
            let a = 4 * k as u32;
            faces.extend_from_slice(&[a, a + 1, a + 2, a, a + 2, a + 3]);
            edges.extend_from_slice(&[a, a + 1, a + 1, a + 2, a + 2, a + 3, a + 3, a]);
        }
        debug_assert_eq!(vertices.len(), vertex_count as usize);
        let buffers = create_buffers(
            device,
            queue,
            &[
                (
                    "formsim-render shell vertices",
                    wgpu::BufferUsages::VERTEX,
                    bytemuck::cast_slice(&vertices),
                ),
                (
                    "formsim-render shell faces",
                    wgpu::BufferUsages::INDEX,
                    bytemuck::cast_slice(&faces),
                ),
                (
                    "formsim-render shell edges",
                    wgpu::BufferUsages::INDEX,
                    bytemuck::cast_slice(&edges),
                ),
            ],
        )?;
        let [vertices_buffer, faces_buffer, edges_buffer]: [wgpu::Buffer; 3] = buffers
            .try_into()
            .unwrap_or_else(|_| unreachable!("three buffers were created"));
        self.shell = Some(ShellBuffers {
            vertices: vertices_buffer,
            faces: faces_buffer,
            face_indices: faces.len() as u32,
            edges: edges_buffer,
            edge_indices: edges.len() as u32,
        });
        self.uniform_words[WORD_VALUES] = kind;
        self.write_uniforms(queue);
        Ok(())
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
        for (t, tool) in tools.iter().enumerate() {
            let nodes = tool.positions.len();
            for (k, triangle) in tool.triangles.iter().enumerate() {
                for &node in triangle {
                    assert!(
                        (node as usize) < nodes,
                        "Renderer::set_tools: triangle {k} of tool {t} names node {node}, but \
                         the tool has {nodes} positions"
                    );
                }
            }
        }
        let triangles: usize = tools.iter().map(|t| t.triangles.len()).sum();
        if triangles == 0 {
            self.tools = None;
            return Ok(());
        }
        let bytes = bytes_of(3 * triangles, TOOL_VERTEX_BYTES);
        check_buffer_sizes(device, &[bytes])?;
        let count = u32::try_from(3 * triangles).map_err(|_| RenderError::TooLarge {
            bytes,
            limit: device.limits().max_buffer_size,
        })?;
        let mut vertices: Vec<[f32; 6]> = reserved(3 * triangles)?;
        for tool in tools {
            for triangle in &tool.triangles {
                let [a, b, c] = triangle.map(|i| tool.positions[i as usize]);
                let n = triangle_normal(a, b, c);
                for p in [a, b, c] {
                    vertices.push([p[0], p[1], p[2], n[0], n[1], n[2]]);
                }
            }
        }
        let buffers = create_buffers(
            device,
            queue,
            &[(
                "formsim-render tool vertices",
                wgpu::BufferUsages::VERTEX,
                bytemuck::cast_slice(&vertices),
            )],
        )?;
        let [vertices_buffer]: [wgpu::Buffer; 1] = buffers
            .try_into()
            .unwrap_or_else(|_| unreachable!("one buffer was created"));
        self.tools = Some(ToolBuffers {
            vertices: vertices_buffer,
            count,
        });
        Ok(())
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
        let (width, height) = size;
        assert!(
            width > 0 && height > 0,
            "Renderer::prepare: the size {width} × {height} has a side of 0: a viewport without \
             pixels cannot be drawn"
        );
        self.frame = None;
        let limit = device.limits().max_texture_dimension_2d;
        if width > limit || height > limit {
            return Err(RenderError::InvalidSize {
                width,
                height,
                limit,
            });
        }
        if self.depth.as_ref().map(|d| d.size) != Some(size) {
            let view = with_memory_scope(device, || {
                device
                    .create_texture(&wgpu::TextureDescriptor {
                        label: Some("formsim-render depth"),
                        size: wgpu::Extent3d {
                            width,
                            height,
                            depth_or_array_layers: 1,
                        },
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: wgpu::TextureDimension::D2,
                        format: DEPTH_FORMAT,
                        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                        view_formats: &[],
                    })
                    .create_view(&wgpu::TextureViewDescriptor::default())
            })?;
            self.depth = Some(Depth { view, size });
        }
        // The uniforms.
        let matrix = camera.view_projection(width as f32 / height as f32);
        let (axis, _, _) = camera.axes();
        let words = &mut self.uniform_words;
        for (c, column) in matrix.iter().enumerate() {
            for (r, value) in column.iter().enumerate() {
                words[4 * c + r] = value.to_bits();
            }
        }
        for (k, value) in axis.iter().enumerate() {
            words[WORD_AXIS + k] = value.to_bits();
        }
        words[WORD_AXIS + 3] = 0;
        words[WORD_RANGE] = options.range.0.to_bits();
        words[WORD_RANGE + 1] = options.range.1.to_bits();
        self.write_uniforms(queue);
        // The clear colour: linear values for an sRGB target, which encodes them back.
        let [r, g, b, a] = options.background;
        let channel = |c: f32| {
            if self.target_srgb {
                srgb_to_linear(c)
            } else {
                f64::from(c)
            }
        };
        self.frame = Some(Frame {
            clear: wgpu::Color {
                r: channel(r),
                g: channel(g),
                b: channel(b),
                a: f64::from(a),
            },
            edges: options.edges,
        });
        Ok(())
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
        let (Some(frame), Some(depth)) = (&self.frame, &self.depth) else {
            panic!(
                "Renderer::render: call prepare first, and skip the frame if it returned an error"
            );
        };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("formsim-render frame"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(frame.clear),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &depth.view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_bind_group(0, &self.bind_group, &[]);
        if let Some(shell) = &self.shell {
            pass.set_vertex_buffer(0, shell.vertices.slice(..));
            pass.set_pipeline(&self.face_pipeline);
            pass.set_index_buffer(shell.faces.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..shell.face_indices, 0, 0..1);
            if frame.edges {
                pass.set_pipeline(&self.edge_pipeline);
                pass.set_index_buffer(shell.edges.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..shell.edge_indices, 0, 0..1);
            }
        }
        if let Some(tools) = &self.tools {
            pass.set_pipeline(&self.tool_pipeline);
            pass.set_vertex_buffer(0, tools.vertices.slice(..));
            pass.draw(0..tools.count, 0..1);
        }
    }
}
