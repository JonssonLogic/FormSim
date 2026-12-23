//! The renderer on the caller's device, drawing into the caller's texture, as the app uses it
//! (FS-113): the same colours with an sRGB and with a non-sRGB target format, as
//! `Renderer::new` documents; a change of size and of shell between frames; and its panics.

mod common;

use std::sync::{Mutex, MutexGuard, PoisonError};

use common::*;
use formsim_render::{Camera, Image, RenderOptions, Renderer, ShellMesh, ToolMesh, Values, wgpu};

/// An sRGB format, the same without sRGB, and the BGRA order that window surfaces often have.
const FORMATS: [wgpu::TextureFormat; 3] = [
    wgpu::TextureFormat::Rgba8UnormSrgb,
    wgpu::TextureFormat::Rgba8Unorm,
    wgpu::TextureFormat::Bgra8Unorm,
];

/// The lock that keeps these tests, which run in parallel, from drawing on several devices at
/// once: the fallback adapter (WARP) crashes then, as `render_to_image` documents.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

/// A device as `render_to_image` takes one: the default adapter, or else the fallback one.
/// With the lock, which the caller holds until the device is dropped: bind it first.
fn device() -> (MutexGuard<'static, ()>, wgpu::Device, wgpu::Queue) {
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
    let (device, queue) =
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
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
    renderer.set_shell(&device, &queue, shell);
    renderer.set_tools(&device, &queue, tools);
    renderer.prepare(&device, &queue, size, camera, options);
    draw(&device, &queue, &renderer, format, size)
}

/// With each format the pixels show the same sRGB colours, within 2/255: green, a colour
/// between two stops, the background, a black edge, and a tool's grey, whose level is the same
/// with each format.
#[test]
#[ignore = "FS-109"]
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
            around(x, y).any(|(i, j)| colour_is(&image, i, j, BLACK, 2.0)),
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
#[ignore = "FS-109"]
fn a_renderer_follows_a_new_size_and_a_new_shell() {
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let (_one_at_a_time, device, queue) = device();
    let mut renderer = Renderer::new(&device, format);
    let options = options((0.0, 1.0), false);
    let blue = grid(1, 1, 1.0, Some(Values::PerElement(vec![0.0])));
    let red = grid(1, 1, 1.0, Some(Values::PerElement(vec![1.0])));
    renderer.set_shell(&device, &queue, &blue);
    let size = (64, 48);
    let camera = top_view(&blue, &[], size);
    renderer.prepare(&device, &queue, size, &camera, &options);
    let image = draw(&device, &queue, &renderer, format, size);
    assert_colour(&image, 32, 24, BLUE, 2.0, "the first frame");
    renderer.set_shell(&device, &queue, &red);
    let size = (101, 77);
    let camera = top_view(&red, &[], size);
    renderer.prepare(&device, &queue, size, &camera, &options);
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
#[ignore = "FS-109"]
fn tools_that_are_set_again_replace_the_old_ones() {
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let (_one_at_a_time, device, queue) = device();
    let mut renderer = Renderer::new(&device, format);
    let tool = square_tool(0.0, 0.0, 1.0, 1.0, 0.0);
    let size = (65, 65);
    let camera = top_view(&ShellMesh::default(), std::slice::from_ref(&tool), size);
    let options = options((0.0, 1.0), false);
    renderer.set_shell(&device, &queue, &ShellMesh::default());
    renderer.set_tools(&device, &queue, &[tool]);
    renderer.prepare(&device, &queue, size, &camera, &options);
    let image = draw(&device, &queue, &renderer, format, size);
    assert_grey(&image, 32, 32, "the tool");
    renderer.set_tools(&device, &queue, &[]);
    renderer.prepare(&device, &queue, size, &camera, &options);
    let image = draw(&device, &queue, &renderer, format, size);
    assert_colour(&image, 32, 32, BACKGROUND_BYTES, 2.0, "no tools");
}

#[test]
#[ignore = "FS-109"]
#[should_panic(expected = "size")]
fn prepare_with_a_side_of_zero_panics() {
    let (_one_at_a_time, device, queue) = device();
    let mut renderer = Renderer::new(&device, wgpu::TextureFormat::Rgba8UnormSrgb);
    let camera = Camera::fit([0.0; 3], [1.0; 3], [0.0, 0.0, -1.0], 1.0);
    renderer.prepare(
        &device,
        &queue,
        (0, 10),
        &camera,
        &options((0.0, 1.0), false),
    );
}

#[test]
#[ignore = "FS-109"]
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
