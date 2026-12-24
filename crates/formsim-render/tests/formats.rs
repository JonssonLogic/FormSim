//! The renderer on the caller's device, drawing into the caller's texture, as the app uses it
//! (FS-113): the same colours with an sRGB and with a non-sRGB target format, as
//! `Renderer::new` documents; a change of size, of shell and of tools between frames; meshes
//! above the device's largest buffer, and frames above its largest texture; and its panics.

mod common;

use std::sync::{Mutex, MutexGuard, PoisonError};

use common::*;
use formsim_render::{
    Camera, Image, RenderError, RenderOptions, Renderer, ShellMesh, ToolMesh, Values, wgpu,
};

/// An sRGB format, the same without sRGB, and the BGRA order that window surfaces often have.
const FORMATS: [wgpu::TextureFormat; 3] = [
    wgpu::TextureFormat::Rgba8UnormSrgb,
    wgpu::TextureFormat::Rgba8Unorm,
    wgpu::TextureFormat::Bgra8Unorm,
];

/// The lock that keeps these tests, which run in parallel, from drawing on several devices at
/// once: the fallback adapter (WARP) crashes then, as `render_to_image` documents.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

/// A device as `render_to_image` takes one: the default adapter, or else the fallback one,
/// with WebGPU's default limits. With the lock, which the caller holds until the device is
/// dropped: bind it first.
fn device() -> (MutexGuard<'static, ()>, wgpu::Device, wgpu::Queue) {
    device_with(wgpu::Limits::default())
}

/// [`device`] with the given limits.
fn device_with(limits: wgpu::Limits) -> (MutexGuard<'static, ()>, wgpu::Device, wgpu::Queue) {
    let one_at_a_time = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
    descriptor.backends = wgpu::Backends::PRIMARY;
    let instance = wgpu::Instance::new(descriptor);
    let request = |force_fallback_adapter: bool| {
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            force_fallback_adapter,
            ..Default::default()
        }))
    };
    let adapter = request(false)
        .or_else(|_| request(true))
        .unwrap_or_else(|e| panic!("no adapter: {e}"));
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_limits: limits,
        ..Default::default()
    }))
    .unwrap_or_else(|e| panic!("no device: {e}"));
    (one_at_a_time, device, queue)
}

/// Records the renderer's frame into a new texture of `format` and `size`, and reads it back
/// as RGBA bytes, whatever the format's byte order.
fn draw(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Renderer,
    format: wgpu::TextureFormat,
    size: (u32, u32),
) -> Image {
    let (width, height) = size;
    let extent = wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("formats test target"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = texture.create_view(&Default::default());
    let row = 4 * width;
    let padded_row =
        row.div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("formats test readback"),
        size: u64::from(padded_row) * u64::from(height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    renderer.render(&mut encoder, &view);
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded_row),
                rows_per_image: Some(height),
            },
        },
        extent,
    );
    queue.submit([encoder.finish()]);
    buffer.map_async(wgpu::MapMode::Read, .., |result| {
        result.expect("the readback buffer maps");
    });
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("the device finishes");
    let mapped = buffer.get_mapped_range(..).expect("the mapped range");
    let bgra = matches!(
        format,
        wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb
    );
    let mut pixels = Vec::with_capacity(row as usize * height as usize);
    for y in 0..height as usize {
        let start = y * padded_row as usize;
        let (texels, _) = mapped[start..start + row as usize].as_chunks::<4>();
        for &[a, b, c, d] in texels {
            if bgra {
                pixels.extend_from_slice(&[c, b, a, d]);
            } else {
                pixels.extend_from_slice(&[a, b, c, d]);
            }
        }
    }
    Image {
        width,
        height,
        pixels,
    }
}

/// Builds a renderer for `format`, uploads the scene, prepares one frame and draws it.
fn render(
    format: wgpu::TextureFormat,
    shell: &ShellMesh,
    tools: &[ToolMesh],
    camera: &Camera,
    options: &RenderOptions,
    size: (u32, u32),
) -> Image {
    let (_one_at_a_time, device, queue) = device();
    let mut renderer = Renderer::new(&device, format);
    upload(&mut renderer, &device, &queue, shell, tools);
    prepare(&mut renderer, &device, &queue, size, camera, options);
    draw(&device, &queue, &renderer, format, size)
}

/// Sets the shell and the tools, which fit the device.
fn upload(
    renderer: &mut Renderer,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    shell: &ShellMesh,
    tools: &[ToolMesh],
) {
    renderer
        .set_shell(device, queue, shell)
        .unwrap_or_else(|e| panic!("set_shell: {e}"));
    renderer
        .set_tools(device, queue, tools)
        .unwrap_or_else(|e| panic!("set_tools: {e}"));
}

/// Prepares a frame, which fits the device.
fn prepare(
    renderer: &mut Renderer,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    size: (u32, u32),
    camera: &Camera,
    options: &RenderOptions,
) {
    renderer
        .prepare(device, queue, size, camera, options)
        .unwrap_or_else(|e| panic!("prepare: {e}"));
}

/// With each format the pixels show the same sRGB colours, within 2/255: green, a colour
/// between two stops, the background, a black edge, and a tool's grey, whose level is the same
/// with each format.
#[test]
fn every_format_shows_the_same_srgb_colours() {
    // The left element at t = 0.5, green; the right one at t = 0.125, (0, 127.5, 255); a tool
    // beside them.
    let shell = grid(2, 1, 1.0, Some(Values::PerElement(vec![0.5, 0.125])));
    let tools = [square_tool(0.0, 1.25, 2.0, 1.75, 0.0)];
    let size = (301, 201);
    let (min, max) = bounds(&shell, &tools);
    let camera = Camera::fit(min, max, [0.0, 0.0, -1.0], size.0 as f32 / size.1 as f32);
    let mut tool_levels = Vec::new();
    for format in FORMATS {
        let image = render(
            format,
            &shell,
            &tools,
            &camera,
            &options((0.0, 1.0), true),
            size,
        );
        let what = |s: &str| format!("{format:?}: {s}");
        let (x, y) = pixel_of(&camera, [0.5, 0.5, 0.0], size);
        assert_colour(&image, x, y, GREEN, 2.0, &what("t = 0.5"));
        let (x, y) = pixel_of(&camera, [1.5, 0.5, 0.0], size);
        assert_colour(&image, x, y, [0.0, 127.5, 255.0], 2.0, &what("t = 0.125"));
        assert_colour(&image, 0, 0, BACKGROUND_BYTES, 2.0, &what("the background"));
        let (x, y) = pixel_of(&camera, [1.0, 0.5, 0.0], size);
        assert!(
            around(&image, x, y).any(|(i, j)| colour_is(&image, i, j, BLACK, 2.0)),
            "{}",
            what("no black pixel on the shared edge")
        );
        let (x, y) = pixel_of(&camera, [1.0, 1.5, 0.0], size);
        assert_grey(&image, x, y, &what("the tool"));
        tool_levels.push(rgb(&image, x, y)[1]);
    }
    assert!(
        tool_levels
            .iter()
            .all(|l| (l - tool_levels[0]).abs() <= 2.0),
        "the tool's grey with {FORMATS:?}: {tool_levels:?}"
    );
}

/// One renderer, two frames: a new size between them (a new depth buffer) and a new shell,
/// which replaces the old one.
#[test]
fn a_renderer_follows_a_new_size_and_a_new_shell() {
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let (_one_at_a_time, device, queue) = device();
    let mut renderer = Renderer::new(&device, format);
    let options = options((0.0, 1.0), false);
    let blue = grid(1, 1, 1.0, Some(Values::PerElement(vec![0.0])));
    let red = grid(1, 1, 1.0, Some(Values::PerElement(vec![1.0])));
    upload(&mut renderer, &device, &queue, &blue, &[]);
    let size = (64, 48);
    let camera = top_view(&blue, &[], size);
    prepare(&mut renderer, &device, &queue, size, &camera, &options);
    let image = draw(&device, &queue, &renderer, format, size);
    assert_colour(&image, 32, 24, BLUE, 2.0, "the first frame");
    upload(&mut renderer, &device, &queue, &red, &[]);
    let size = (101, 77);
    let camera = top_view(&red, &[], size);
    prepare(&mut renderer, &device, &queue, size, &camera, &options);
    let image = draw(&device, &queue, &renderer, format, size);
    assert_colour(&image, 50, 38, RED, 2.0, "the second frame");
    assert_colour(
        &image,
        0,
        0,
        BACKGROUND_BYTES,
        2.0,
        "the second frame's corner",
    );
}

/// Tools that are set again replace the old ones; no tools draw none.
#[test]
fn tools_that_are_set_again_replace_the_old_ones() {
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let (_one_at_a_time, device, queue) = device();
    let mut renderer = Renderer::new(&device, format);
    let tool = square_tool(0.0, 0.0, 1.0, 1.0, 0.0);
    let size = (65, 65);
    let camera = top_view(&ShellMesh::default(), std::slice::from_ref(&tool), size);
    let options = options((0.0, 1.0), false);
    upload(
        &mut renderer,
        &device,
        &queue,
        &ShellMesh::default(),
        &[tool],
    );
    prepare(&mut renderer, &device, &queue, size, &camera, &options);
    let image = draw(&device, &queue, &renderer, format, size);
    assert_grey(&image, 32, 32, "the tool");
    upload(&mut renderer, &device, &queue, &ShellMesh::default(), &[]);
    prepare(&mut renderer, &device, &queue, size, &camera, &options);
    let image = draw(&device, &queue, &renderer, format, size);
    assert_colour(&image, 32, 32, BACKGROUND_BYTES, 2.0, "no tools");
}

/// The depth buffer is cleared in each frame: after a frame with a tool over the blank, the
/// next frame, of the same size and seen by the same camera, without the tool, shows the blank.
/// Left as it was, the depth buffer would hide the blank behind the tool that is gone.
#[test]
fn the_depth_buffer_is_cleared_in_each_frame() {
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let (_one_at_a_time, device, queue) = device();
    let mut renderer = Renderer::new(&device, format);
    let blank = grid(1, 1, 1.0, Some(Values::PerElement(vec![0.0])));
    let tool = square_tool(-0.5, -0.5, 1.5, 1.5, 0.25);
    let size = (65, 65);
    let camera = top_view(&blank, std::slice::from_ref(&tool), size);
    let options = options((0.0, 1.0), false);
    upload(&mut renderer, &device, &queue, &blank, &[tool]);
    prepare(&mut renderer, &device, &queue, size, &camera, &options);
    let image = draw(&device, &queue, &renderer, format, size);
    assert_grey(&image, 32, 32, "the first frame: the tool over the blank");
    upload(&mut renderer, &device, &queue, &blank, &[]);
    prepare(&mut renderer, &device, &queue, size, &camera, &options);
    let image = draw(&device, &queue, &renderer, format, size);
    assert_colour(
        &image,
        32,
        32,
        BLUE,
        2.0,
        "the second frame: the blank without the tool",
    );
}

/// Meshes that need a buffer above the device's `max_buffer_size`, here 4096 bytes, are
/// `RenderError::TooLarge`, checked before the buffer is created: wgpu would otherwise raise a
/// validation error, which panics. The scene set before them still draws, the blank with its
/// values: the grid that is too large has none, so that a renderer that took the new mesh's
/// kind of values before the error would draw the blank white. A 64 × 64 grid has 4225
/// positions, 50700 bytes as f32 alone, and the tool made of it as many; the frames are
/// 16 × 16 pixels, so that this test's own readback buffer, 16 rows of 256 bytes, fits.
#[test]
fn meshes_above_the_largest_buffer_are_too_large_and_the_scene_stays() {
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let (_one_at_a_time, device, queue) = device_with(wgpu::Limits {
        max_buffer_size: 4096,
        ..wgpu::Limits::default()
    });
    let mut renderer = Renderer::new(&device, format);
    // A blue blank, and a tool over its left half.
    let blank = grid(1, 1, 1.0, Some(Values::PerElement(vec![0.0])));
    let tool = square_tool(-0.5, -0.5, 0.5, 1.5, 0.25);
    let size = (16, 16);
    let camera = Camera::fit([0.0; 3], [1.0, 1.0, 0.0], [0.0, 0.0, -1.0], 1.0);
    let options = options((0.0, 1.0), false);
    upload(&mut renderer, &device, &queue, &blank, &[tool]);
    let check = |renderer: &mut Renderer, what: &str| {
        prepare(renderer, &device, &queue, size, &camera, &options);
        let image = draw(&device, &queue, renderer, format, size);
        let (x, y) = pixel_of(&camera, [0.25, 0.5, 0.25], size);
        assert_grey(&image, x, y, &format!("{what}: the tool"));
        let (x, y) = pixel_of(&camera, [0.75, 0.5, 0.0], size);
        assert_colour(&image, x, y, BLUE, 2.0, &format!("{what}: the blank"));
    };
    check(&mut renderer, "before");
    let big = grid(64, 64, 1.0 / 64.0, None);
    match renderer.set_shell(&device, &queue, &big) {
        Err(RenderError::TooLarge { bytes, limit: 4096 }) if bytes > 4096 => {}
        other => panic!("set_shell with a 64 × 64 grid: {other:?}"),
    }
    check(&mut renderer, "after the shell that is too large");
    let big_tool = ToolMesh {
        positions: big.positions.clone(),
        triangles: big
            .quads
            .iter()
            .flat_map(|q| [[q[0], q[1], q[2]], [q[0], q[2], q[3]]])
            .collect(),
    };
    match renderer.set_tools(&device, &queue, &[big_tool]) {
        Err(RenderError::TooLarge { bytes, limit: 4096 }) if bytes > 4096 => {}
        other => panic!("set_tools with a 64 × 64 grid: {other:?}"),
    }
    check(&mut renderer, "after the tools that are too large");
}

#[test]
#[should_panic(expected = "size")]
fn prepare_with_a_side_of_zero_panics() {
    let (_one_at_a_time, device, queue) = device();
    let mut renderer = Renderer::new(&device, wgpu::TextureFormat::Rgba8UnormSrgb);
    let camera = Camera::fit([0.0; 3], [1.0; 3], [0.0, 0.0, -1.0], 1.0);
    let _ = renderer.prepare(
        &device,
        &queue,
        (0, 10),
        &camera,
        &options((0.0, 1.0), false),
    );
}

#[test]
#[should_panic(expected = "prepare")]
fn render_before_prepare_panics() {
    let (_one_at_a_time, device, _queue) = device();
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let renderer = Renderer::new(&device, format);
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: 4,
            height: 4,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    renderer.render(&mut encoder, &texture.create_view(&Default::default()));
}

/// A frame with a side above the device's largest texture side, `max_texture_dimension_2d`,
/// here 64, is `RenderError::InvalidSize`, checked before the depth buffer is created: wgpu
/// would otherwise raise a validation error, which panics. After it, `render` panics with a
/// message that says "prepare", rather than draw the frame prepared before it; and the next
/// frame of 64 × 64 pixels is prepared and drawn.
#[test]
fn a_frame_above_the_largest_texture_is_invalid_size() {
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let (_one_at_a_time, device, queue) = device_with(wgpu::Limits {
        max_texture_dimension_2d: 64,
        ..wgpu::Limits::default()
    });
    let mut renderer = Renderer::new(&device, format);
    let camera = Camera::fit([0.0; 3], [1.0; 3], [0.0, 0.0, -1.0], 1.0);
    let options = options((0.0, 1.0), false);
    let size = (64, 64);
    prepare(&mut renderer, &device, &queue, size, &camera, &options);
    for (width, height) in [(65, 64), (64, 65)] {
        assert_eq!(
            renderer.prepare(&device, &queue, (width, height), &camera, &options),
            Err(RenderError::InvalidSize {
                width,
                height,
                limit: 64
            }),
        );
        let message = panic_message(std::panic::AssertUnwindSafe(|| {
            draw(&device, &queue, &renderer, format, size);
        }));
        assert!(
            message.as_deref().is_some_and(|m| m.contains("prepare")),
            "render after a prepare of {width} × {height} that failed: {message:?}"
        );
    }
    prepare(&mut renderer, &device, &queue, size, &camera, &options);
    let image = draw(&device, &queue, &renderer, format, size);
    assert_only(&image, &[BACKGROUND_BYTES], "the frame prepared again");
}

/// The kind of values is part of the uniforms, which `prepare` wrote before the shell changed:
/// a shell set after `prepare`, with values of the other kind, draws with its own kind in the
/// next `render`, without another `prepare`. Per element, then per node (0 on the left, 1 on
/// the right: green in the middle), then none: white.
#[test]
fn a_shell_set_after_prepare_is_drawn_with_its_own_kind_of_values() {
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let (_one_at_a_time, device, queue) = device();
    let mut renderer = Renderer::new(&device, format);
    let options = options((0.0, 1.0), false);
    let size = (65, 65);
    let per_element = grid(1, 1, 1.0, Some(Values::PerElement(vec![1.0])));
    let per_node = grid(1, 1, 1.0, Some(Values::PerNode(vec![0.0, 1.0, 0.0, 1.0])));
    let none = grid(1, 1, 1.0, None);
    let camera = top_view(&per_element, &[], size);
    upload(&mut renderer, &device, &queue, &per_element, &[]);
    prepare(&mut renderer, &device, &queue, size, &camera, &options);
    let image = draw(&device, &queue, &renderer, format, size);
    assert_colour(&image, 32, 32, RED, 2.0, "per element");
    upload(&mut renderer, &device, &queue, &per_node, &[]);
    let image = draw(&device, &queue, &renderer, format, size);
    assert_colour(&image, 32, 32, GREEN, 3.0, "per node, set after prepare");
    upload(&mut renderer, &device, &queue, &none, &[]);
    let image = draw(&device, &queue, &renderer, format, size);
    assert_colour(&image, 32, 32, WHITE, 2.0, "no values, set after prepare");
}
