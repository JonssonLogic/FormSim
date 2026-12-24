//! Helpers for formsim-render's tests: meshes, framing, rendering, colour checks and panic
//! messages.

#![allow(dead_code, reason = "each test file uses some of the helpers")]

use formsim_render::{Camera, Image, RenderOptions, ShellMesh, ToolMesh, Values, render_to_image};

/// The colormap's stops and the other colours of FS-109, as sRGB bytes.
pub const BLUE: [f32; 3] = [0.0, 0.0, 255.0];
pub const CYAN: [f32; 3] = [0.0, 255.0, 255.0];
pub const GREEN: [f32; 3] = [0.0, 255.0, 0.0];
pub const RED: [f32; 3] = [255.0, 0.0, 0.0];
pub const BLACK: [f32; 3] = [0.0, 0.0, 0.0];
pub const WHITE: [f32; 3] = [255.0, 255.0, 255.0];

/// The tests' background: an sRGB colour that is neither grey nor on the colormap, so a check
/// sees which of them a pixel shows. Its components are not 0 or 1, where sRGB and linear
/// agree, so a background written without its conversion fails.
pub const BACKGROUND: [f32; 4] = [0.25, 0.5, 0.75, 1.0];
/// [`BACKGROUND`] as the image shows it: 255·c.
pub const BACKGROUND_BYTES: [f32; 3] = [63.75, 127.5, 191.25];

/// The options of most tests: the range, edges on or off, and [`BACKGROUND`].
pub fn options(range: (f32, f32), edges: bool) -> RenderOptions {
    RenderOptions {
        range,
        edges,
        background: BACKGROUND,
    }
}

/// A grid of nx × ny square quads of side `cell` in the plane z = 0, from the origin, numbered
/// as formsim-mesh numbers a rectangle: node (i, j) is j(nx + 1) + i, quad (i, j) is j·nx + i
/// with the nodes (i, j), (i+1, j), (i+1, j+1), (i, j+1).
pub fn grid(nx: u32, ny: u32, cell: f32, values: Option<Values>) -> ShellMesh {
    let mut positions = Vec::new();
    for j in 0..=ny {
        for i in 0..=nx {
            positions.push([i as f32 * cell, j as f32 * cell, 0.0]);
        }
    }
    let mut quads = Vec::new();
    for j in 0..ny {
        for i in 0..nx {
            let a = j * (nx + 1) + i;
            quads.push([a, a + 1, a + nx + 2, a + nx + 1]);
        }
    }
    ShellMesh {
        positions,
        quads,
        values,
    }
}

/// A square tool in the plane z = `z`, from (x0, y0) to (x1, y1), as two triangles.
pub fn square_tool(x0: f32, y0: f32, x1: f32, y1: f32, z: f32) -> ToolMesh {
    ToolMesh {
        positions: vec![[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]],
        triangles: vec![[0, 1, 2], [0, 2, 3]],
    }
}

/// The axis-aligned bounding box of the positions of a shell and tools.
pub fn bounds(shell: &ShellMesh, tools: &[ToolMesh]) -> ([f32; 3], [f32; 3]) {
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    let points = shell
        .positions
        .iter()
        .chain(tools.iter().flat_map(|t| t.positions.iter()));
    for p in points {
        for k in 0..3 {
            min[k] = min[k].min(p[k]);
            max[k] = max[k].max(p[k]);
        }
    }
    (min, max)
}

/// The camera that frames the shell and the tools, looking down −Z, for an image of `size`.
pub fn top_view(shell: &ShellMesh, tools: &[ToolMesh], size: (u32, u32)) -> Camera {
    let (min, max) = bounds(shell, tools);
    Camera::fit(min, max, [0.0, 0.0, -1.0], size.0 as f32 / size.1 as f32)
}

/// Renders the shell and the tools seen from above, framed by [`top_view`].
pub fn render_top(
    shell: &ShellMesh,
    tools: &[ToolMesh],
    options: &RenderOptions,
    size: (u32, u32),
) -> (Image, Camera) {
    let camera = top_view(shell, tools, size);
    let image = render_to_image(shell, tools, &camera, options, size)
        .unwrap_or_else(|e| panic!("render_to_image: {e}"));
    assert_eq!(
        (image.width, image.height, image.pixels.len()),
        (size.0, size.1, 4 * size.0 as usize * size.1 as usize),
        "the image's size, and four bytes per pixel without row padding"
    );
    (image, camera)
}

/// The pixel (column, row) that contains the point's projection.
pub fn pixel_of(camera: &Camera, point: [f32; 3], size: (u32, u32)) -> (u32, u32) {
    let [x, y] = camera
        .project(point, size)
        .unwrap_or_else(|| panic!("{point:?} is not in view"));
    assert!(
        x >= 0.0 && y >= 0.0 && x < size.0 as f32 && y < size.1 as f32,
        "{point:?} projects to ({x}, {y}), outside the image of {size:?}"
    );
    (x as u32, y as u32)
}

/// The RGB of a pixel, as f32.
pub fn rgb(image: &Image, x: u32, y: u32) -> [f32; 3] {
    let [r, g, b, _] = image.pixel(x, y);
    [f32::from(r), f32::from(g), f32::from(b)]
}

/// Whether pixel (x, y) shows `expected` (sRGB bytes) within `tolerance` levels per channel.
pub fn colour_is(image: &Image, x: u32, y: u32, expected: [f32; 3], tolerance: f32) -> bool {
    let found = rgb(image, x, y);
    (0..3).all(|k| (found[k] - expected[k]).abs() <= tolerance)
}

/// Asserts that pixel (x, y) shows `expected` (sRGB bytes) within `tolerance` levels per
/// channel.
pub fn assert_colour(
    image: &Image,
    x: u32,
    y: u32,
    expected: [f32; 3],
    tolerance: f32,
    what: &str,
) {
    assert!(
        colour_is(image, x, y, expected, tolerance),
        "{what}: pixel ({x}, {y}) is {:?}, expected {expected:?} within {tolerance} per channel",
        rgb(image, x, y)
    );
}

/// The pixel (x, y) and those of its eight neighbours that lie in the image: a one-pixel line
/// may be drawn on either side of its exact position.
pub fn around(image: &Image, x: u32, y: u32) -> impl Iterator<Item = (u32, u32)> {
    let (width, height) = (image.width, image.height);
    (y.saturating_sub(1)..=(y + 1).min(height - 1))
        .flat_map(move |j| (x.saturating_sub(1)..=(x + 1).min(width - 1)).map(move |i| (i, j)))
}

/// Asserts that every pixel shows one of `colours` (sRGB bytes), within 2 levels per channel,
/// and that each of them shows somewhere.
pub fn assert_only(image: &Image, colours: &[[f32; 3]], what: &str) {
    let mut seen = vec![false; colours.len()];
    for y in 0..image.height {
        for x in 0..image.width {
            let Some(k) = colours.iter().position(|&c| colour_is(image, x, y, c, 2.0)) else {
                panic!(
                    "{what}: pixel ({x}, {y}) is {:?}, none of {colours:?}",
                    rgb(image, x, y)
                );
            };
            seen[k] = true;
        }
    }
    for (colour, seen) in colours.iter().zip(seen) {
        assert!(seen, "{what}: no pixel is {colour:?}");
    }
}

/// The grey of a tool face at the angle θ to the camera's axis, as `ToolMesh` gives it:
/// 255·(0.2 + 0.7·|cos θ|), from `cos θ`.
pub fn tool_grey(cos: f32) -> [f32; 3] {
    let level = 255.0 * (0.2 + 0.7 * cos.abs());
    [level; 3]
}

/// Asserts that pixel (x, y) is a tool's grey, as `ToolMesh` describes it: R, G and B within
/// 2 levels of each other, and between 0.2 and 0.9 (sRGB), with 2 levels of tolerance.
pub fn assert_grey(image: &Image, x: u32, y: u32, what: &str) {
    let [r, g, b] = rgb(image, x, y);
    let level = (r + g + b) / 3.0;
    assert!(
        (r - g).abs() <= 2.0
            && (g - b).abs() <= 2.0
            && (r - b).abs() <= 2.0
            && (0.2 * 255.0 - 2.0..=0.9 * 255.0 + 2.0).contains(&level),
        "{what}: pixel ({x}, {y}) is ({r}, {g}, {b}), not a tool's grey"
    );
}

/// The message of the panic that `f` raises, or `None` if it returns.
pub fn panic_message(f: impl FnOnce() + std::panic::UnwindSafe) -> Option<String> {
    let payload = std::panic::catch_unwind(f).err()?;
    Some(if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "a panic without a message".to_string()
    })
}
