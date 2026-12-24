//! Pixel tests through `render_to_image` (AC #1–#5 and #7): sRGB pixels compared with the
//! criteria's tolerances, on whichever adapter the machine has, a GPU or the fallback
//! (software) one. The images have odd sizes, so their rows are not a multiple of 256 bytes.

mod common;

use common::*;
use formsim_render::{Camera, Image, RenderError, ShellMesh, ToolMesh, Values, render_to_image};

/// Most tests' image: odd, so that the image's centre is the centre of pixel (200, 200).
const SIZE: (u32, u32) = (401, 401);

/// AC #2: a unit square with every node value at the range's minimum shows blue at the image's
/// centre, and the background at its corners, within 2/255. The range (2, 7) does not start at
/// 0, so a renderer that takes the value for the normalised value shows red.
#[test]
fn a_square_at_the_minimum_is_blue_on_the_background() {
    let shell = grid(1, 1, 1.0, Some(Values::PerNode(vec![2.0; 4])));
    let (image, _) = render_top(&shell, &[], &options((2.0, 7.0), false), SIZE);
    assert_colour(&image, 200, 200, BLUE, 2.0, "the centre");
    for (x, y) in [(0, 0), (400, 0), (0, 400), (400, 400)] {
        assert_colour(&image, x, y, BACKGROUND_BYTES, 2.0, "a corner");
    }
}

/// AC #3: two elements with per-element values at the range's minimum and maximum show blue
/// and red at their centres, within 2/255, and keep their colour up to the shared edge. The
/// left quad is listed from node 1, (1, 4, 3, 0), so both quads start at node 1: values per
/// element stored at a quad's first node, shared by both, would show one colour on both.
#[test]
fn two_elements_at_the_minimum_and_the_maximum_are_blue_and_red() {
    let mut shell = grid(2, 1, 1.0, Some(Values::PerElement(vec![-3.0, 4.0])));
    assert_eq!(shell.quads, [[0, 1, 4, 3], [1, 2, 5, 4]]);
    shell.quads[0] = [1, 4, 3, 0];
    let (image, camera) = render_top(&shell, &[], &options((-3.0, 4.0), false), SIZE);
    for (point, colour, what) in [
        ([0.5, 0.5, 0.0], BLUE, "the left element's centre"),
        (
            [0.9, 0.5, 0.0],
            BLUE,
            "the left element near the shared edge",
        ),
        ([1.5, 0.5, 0.0], RED, "the right element's centre"),
        (
            [1.1, 0.5, 0.0],
            RED,
            "the right element near the shared edge",
        ),
    ] {
        let (x, y) = pixel_of(&camera, point, SIZE);
        assert_colour(&image, x, y, colour, 2.0, what);
    }
}

/// AC #3: with the range (0, 0), state 0's thinning range, per-element values 0 and 1 show
/// blue and red.
#[test]
fn with_the_range_zero_to_zero_values_zero_and_one_are_blue_and_red() {
    let shell = grid(2, 1, 1.0, Some(Values::PerElement(vec![0.0, 1.0])));
    let (image, camera) = render_top(&shell, &[], &options((0.0, 0.0), false), SIZE);
    let (x, y) = pixel_of(&camera, [0.5, 0.5, 0.0], SIZE);
    assert_colour(&image, x, y, BLUE, 2.0, "the value 0");
    let (x, y) = pixel_of(&camera, [1.5, 0.5, 0.0], SIZE);
    assert_colour(&image, x, y, RED, 2.0, "the value 1");
}

/// Values per element reach the shader unchanged (flat interpolation): a field of 1.3 with the
/// range (1.3, 1.3) is blue in every pixel of the blank, seen at two angles. Interpolated, four
/// equal values need not give 1.3 bit for bit, and the step shows red where they come out
/// above it.
#[test]
fn a_field_at_a_range_of_zero_width_is_blue_in_every_pixel() {
    let shell = grid(2, 1, 1.0, Some(Values::PerElement(vec![1.3, 1.3])));
    let (min, max) = bounds(&shell, &[]);
    for direction in [[0.5, 1.0, -1.0], [-1.0, -0.3, 0.6]] {
        let camera = Camera::fit(min, max, direction, 1.0);
        let image = render_to_image(&shell, &[], &camera, &options((1.3, 1.3), false), SIZE)
            .unwrap_or_else(|e| panic!("render_to_image: {e}"));
        assert_only(
            &image,
            &[BLUE, BACKGROUND_BYTES],
            &format!("along {direction:?}"),
        );
    }
}

/// Values outside the range take the end colours, also on the GPU: per-element values −5 and
/// 10 with the range (0, 1) show blue and red.
#[test]
fn values_outside_the_range_take_the_end_colours() {
    let shell = grid(2, 1, 1.0, Some(Values::PerElement(vec![-5.0, 10.0])));
    let (image, camera) = render_top(&shell, &[], &options((0.0, 1.0), false), SIZE);
    let (x, y) = pixel_of(&camera, [0.5, 0.5, 0.0], SIZE);
    assert_colour(&image, x, y, BLUE, 2.0, "the value −5");
    let (x, y) = pixel_of(&camera, [1.5, 0.5, 0.0], SIZE);
    assert_colour(&image, x, y, RED, 2.0, "the value 10");
}

/// Colours between the stops are the colormap's sRGB values: (0, 127.5, 255) at t = 0.125 and
/// (127.5, 255, 0) at t = 0.625. Written without the sRGB conversion, or converted twice, they
/// are off by about 60 levels; the stops' colours, whose components are 0 and 255, are not.
#[test]
fn colours_between_the_stops_are_the_colormaps_srgb_values() {
    let shell = grid(2, 1, 1.0, Some(Values::PerElement(vec![0.5, 2.5])));
    let (image, camera) = render_top(&shell, &[], &options((0.0, 4.0), false), SIZE);
    let (x, y) = pixel_of(&camera, [0.5, 0.5, 0.0], SIZE);
    assert_colour(&image, x, y, [0.0, 127.5, 255.0], 2.0, "t = 0.125");
    let (x, y) = pixel_of(&camera, [1.5, 0.5, 0.0], SIZE);
    assert_colour(&image, x, y, [127.5, 255.0, 0.0], 2.0, "t = 0.625");
}

/// AC #4: node values 0 on the left edge and 1 on the right, range (0, 1), drawn at least
/// 200 px wide: green at the centre within 3/255, where the blend of the end colours would be
/// (128, 0, 128); and the colours in between toward the edges.
#[test]
fn a_quad_from_zero_to_one_is_green_in_the_middle() {
    // grid's nodes 0 and 2 are on the left edge, x = 0, and 1 and 3 on the right.
    let shell = grid(1, 1, 1.0, Some(Values::PerNode(vec![0.0, 1.0, 0.0, 1.0])));
    let (image, camera) = render_top(&shell, &[], &options((0.0, 1.0), false), SIZE);
    let (left, _) = pixel_of(&camera, [0.0, 0.5, 0.0], SIZE);
    let (right, _) = pixel_of(&camera, [1.0, 0.5, 0.0], SIZE);
    assert!(right - left >= 200, "the quad is {} px wide", right - left);
    assert_colour(&image, 200, 200, GREEN, 3.0, "the centre");
    // The colormap gives (0, 102, 255) at t = 0.1 and (255, 102, 0) at t = 0.9. A pixel's
    // centre is up to half a pixel, 0.002 in t, from the point: 2 levels of G.
    let (x, y) = pixel_of(&camera, [0.1, 0.5, 0.0], SIZE);
    assert_colour(&image, x, y, [0.0, 102.0, 255.0], 4.0, "t = 0.1");
    let (x, y) = pixel_of(&camera, [0.9, 0.5, 0.0], SIZE);
    assert_colour(&image, x, y, [255.0, 102.0, 0.0], 4.0, "t = 0.9");
}

/// Values per node are interpolated perspective-correct, WGSL's default: AC #4's quad seen
/// along (1, 0, −1), so that its edge at x = 1 is about 1.5 times as far from the eye as its
/// edge at x = 0, still shows green at the point (0.5, 0.5, 0), within AC #4's 3/255.
/// Interpolated linearly on the screen, it would show t ≈ 0.60 there, about (98, 255, 0). The
/// image is 601 pixels high, so that the quad spans at least 200 px from x = 0 to x = 1, as
/// AC #4 asks of its width.
#[test]
fn values_per_node_are_interpolated_perspective_correct() {
    let shell = grid(1, 1, 1.0, Some(Values::PerNode(vec![0.0, 1.0, 0.0, 1.0])));
    let size = (601, 601);
    let (min, max) = bounds(&shell, &[]);
    let camera = Camera::fit(min, max, [1.0, 0.0, -1.0], 1.0);
    let image = render_to_image(&shell, &[], &camera, &options((0.0, 1.0), false), size)
        .unwrap_or_else(|e| panic!("render_to_image: {e}"));
    // Seen so, x runs up the image: the quad's extent from x = 0 to x = 1 is vertical.
    let at = |point| camera.project(point, size).expect("in view");
    let ([x0, y0], [x1, y1]) = (at([0.0, 0.5, 0.0]), at([1.0, 0.5, 0.0]));
    let extent = (x1 - x0).hypot(y1 - y0);
    assert!(
        extent >= 200.0,
        "the quad is {extent} px from x = 0 to x = 1"
    );
    let (x, y) = pixel_of(&camera, [0.5, 0.5, 0.0], size);
    assert_colour(&image, x, y, GREEN, 3.0, "the point (0.5, 0.5, 0)");
}

/// The quad's two triangles are (n0, n1, n2) and (n0, n2, n3), as `ShellMesh` documents: with
/// 1 at n2 only, the centre lies on the diagonal n0–n2 and shows 0.5, green. Split along the
/// other diagonal, n1–n3, it would show 0, blue.
#[test]
fn a_quad_is_split_along_its_diagonal_from_n0_to_n2() {
    let shell = ShellMesh {
        positions: vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ],
        quads: vec![[0, 1, 2, 3]],
        values: Some(Values::PerNode(vec![0.0, 0.0, 1.0, 0.0])),
    };
    let (image, _) = render_top(&shell, &[], &options((0.0, 1.0), false), SIZE);
    assert_colour(&image, 200, 200, GREEN, 3.0, "the centre");
}

/// Without values the faces are white.
#[test]
fn a_shell_without_values_is_white() {
    let shell = grid(1, 1, 1.0, None);
    let (image, _) = render_top(&shell, &[], &options((0.0, 1.0), false), SIZE);
    assert_colour(&image, 200, 200, WHITE, 2.0, "the centre");
}

/// A shell with positions but no quads, and an empty list of values per element, draws
/// nothing: the background in every pixel, edges on. wgpu panics on an empty buffer slice, so
/// a renderer that tests the positions instead of the quads fails here.
#[test]
fn a_shell_without_quads_draws_nothing() {
    let mut shell = grid(1, 1, 1.0, Some(Values::PerElement(vec![])));
    shell.quads.clear();
    let (image, _) = render_top(&shell, &[], &options((0.0, 1.0), true), (31, 17));
    assert_only(&image, &[BACKGROUND_BYTES], "no quads");
}

/// Tools without triangles draw nothing, with or without positions; a tool after them is drawn
/// where it is, though the tools before it have positions.
#[test]
fn tools_without_triangles_draw_nothing_and_do_not_move_the_others() {
    let mut no_triangles = square_tool(-1.0, -1.0, 0.0, 0.0, 0.0);
    no_triangles.triangles.clear();
    let empty = [ToolMesh::default(), no_triangles];
    let camera = Camera::fit([0.0; 3], [1.0, 1.0, 0.0], [0.0, 0.0, -1.0], 1.0);
    let render = |tools: &[ToolMesh]| {
        render_to_image(
            &ShellMesh::default(),
            tools,
            &camera,
            &options((0.0, 1.0), true),
            SIZE,
        )
        .unwrap_or_else(|e| panic!("render_to_image: {e}"))
    };
    assert_only(
        &render(&empty),
        &[BACKGROUND_BYTES],
        "tools without triangles",
    );
    let mut tools = empty.to_vec();
    tools.push(square_tool(0.0, 0.0, 1.0, 1.0, 0.0));
    let image = render(&tools);
    let (x, y) = pixel_of(&camera, [0.5, 0.5, 0.0], SIZE);
    assert_colour(&image, x, y, tool_grey(1.0), 2.0, "the tool after them");
    let (x, y) = pixel_of(&camera, [-0.1, -0.1, 0.0], SIZE);
    assert_colour(
        &image,
        x,
        y,
        BACKGROUND_BYTES,
        2.0,
        "where the tool without triangles has its positions",
    );
}

/// The image shows the scene where `Camera::project` places it, from above, from below, at an
/// angle, in a viewport twice as wide as high, and with a camera that `fit` did not make: a
/// mirrored, flipped, stretched or culled image puts the wrong colour at an element's centre.
#[test]
fn the_image_matches_camera_project() {
    // The elements (0, 0), (1, 0), (0, 1) and (1, 1): blue, green, yellow and red.
    let shell = grid(
        2,
        2,
        1.0,
        Some(Values::PerElement(vec![0.0, 0.5, 0.75, 1.0])),
    );
    let colours = [
        ([0.5, 0.5, 0.0], BLUE),
        ([1.5, 0.5, 0.0], GREEN),
        ([0.5, 1.5, 0.0], [255.0, 255.0, 0.0]),
        ([1.5, 1.5, 0.0], RED),
    ];
    let size = (401, 201);
    let aspect = size.0 as f32 / size.1 as f32;
    let (min, max) = bounds(&shell, &[]);
    let mut cameras: Vec<(String, Camera)> = [[0.0, 0.0, -1.0], [1.0, 1.0, 1.0], [-0.5, 1.0, -1.0]]
        .into_iter()
        .map(|d| (format!("fit along {d:?}"), Camera::fit(min, max, d, aspect)))
        .collect();
    cameras.push((
        "a camera of its own".to_string(),
        Camera {
            target: [1.2, 0.8, 0.0],
            distance: 4.0,
            yaw: 0.4,
            pitch: 0.9,
            fov_y: 0.6,
        },
    ));
    for (what, camera) in cameras {
        let image = render_to_image(&shell, &[], &camera, &options((0.0, 1.0), false), size)
            .unwrap_or_else(|e| panic!("render_to_image: {e}"));
        for (point, colour) in colours {
            let (x, y) = pixel_of(&camera, point, size);
            assert_colour(&image, x, y, colour, 2.0, &format!("{what}, {point:?}"));
        }
    }
}

/// AC #5, from above: a pixel on the shared edge of two elements, at x = 1, is black with edges
/// on, within 2/255, and has the fringe colour with edges off. A one-pixel line may fall on
/// either side of its exact position, so the pixels next to it count too. The elements' centres
/// keep their colour.
#[test]
fn the_shared_edge_is_black_with_edges_on_and_red_with_edges_off() {
    let shell = grid(2, 1, 1.0, Some(Values::PerElement(vec![1.0, 1.0])));
    for edges in [true, false] {
        let (image, camera) = render_top(&shell, &[], &options((0.0, 1.0), edges), SIZE);
        check_shared_edge(
            &image,
            &camera,
            SIZE,
            edges,
            &format!("from above, edges {edges}"),
        );
    }
}

/// AC #5 at an angle, where the depth changes along the edge: the edge is black all along it,
/// not hidden by its own faces in places.
#[test]
fn the_shared_edge_is_black_all_along_it_at_an_angle() {
    let shell = grid(2, 1, 1.0, Some(Values::PerElement(vec![1.0, 1.0])));
    let (min, max) = bounds(&shell, &[]);
    for direction in [[0.5, 1.0, -1.0], [-1.0, -0.3, 0.6]] {
        let camera = Camera::fit(min, max, direction, 1.0);
        for edges in [true, false] {
            let image = render_to_image(&shell, &[], &camera, &options((0.0, 1.0), edges), SIZE)
                .unwrap_or_else(|e| panic!("render_to_image: {e}"));
            let what = format!("along {direction:?}, edges {edges}");
            check_shared_edge(&image, &camera, SIZE, edges, &what);
        }
    }
}

/// Along the shared edge at x = 1 of `grid(2, 1, ..)` with both elements red: a black pixel
/// next to each point with edges on, and only red around them with edges off.
fn check_shared_edge(image: &Image, camera: &Camera, size: (u32, u32), edges: bool, what: &str) {
    for k in 1..10 {
        let point = [1.0, k as f32 / 10.0, 0.0];
        let (x, y) = pixel_of(camera, point, size);
        if edges {
            assert!(
                around(image, x, y).any(|(i, j)| colour_is(image, i, j, BLACK, 2.0)),
                "{what}: no black pixel around ({x}, {y}), the edge's point {point:?}"
            );
        } else {
            for (i, j) in around(image, x, y) {
                assert_colour(image, i, j, RED, 2.0, &format!("{what}, {point:?}"));
            }
        }
    }
    for point in [[0.5, 0.5, 0.0], [1.5, 0.5, 0.0]] {
        let (x, y) = pixel_of(camera, point, size);
        assert_colour(
            image,
            x,
            y,
            RED,
            2.0,
            &format!("{what}, the centre {point:?}"),
        );
    }
}

/// The scene of the depth tests: a red unit square at z = 0, a tool at z = 0.25 over
/// x in [−0.5, 0.5], and a tool at z = −0.25 over x in [0.5, 1.5], both over y in [−0.5, 1.5].
fn depth_scene() -> (ShellMesh, [ToolMesh; 2]) {
    let shell = grid(1, 1, 1.0, Some(Values::PerElement(vec![1.0])));
    let tools = [
        square_tool(-0.5, -0.5, 0.5, 1.5, 0.25),
        square_tool(0.5, -0.5, 1.5, 1.5, -0.25),
    ];
    (shell, tools)
}

/// AC #7, from above: the tool at z = 0.25 is grey where it lies over the blank, and the blank
/// shows red where it lies over the tool at z = −0.25. The edges are hidden by a tool in front
/// of them, and shown in front of a tool behind them.
#[test]
fn tools_and_the_blank_hide_each_other_by_depth_from_above() {
    let (shell, tools) = depth_scene();
    for edges in [false, true] {
        let (image, camera) = render_top(&shell, &tools, &options((0.0, 1.0), edges), SIZE);
        let what = |s: &str| format!("from above, edges {edges}: {s}");
        let (x, y) = pixel_of(&camera, [0.25, 0.5, 0.25], SIZE);
        assert_grey(&image, x, y, &what("the upper tool over the blank"));
        let (x, y) = pixel_of(&camera, [-0.25, 0.5, 0.25], SIZE);
        assert_grey(&image, x, y, &what("the upper tool beside the blank"));
        let (x, y) = pixel_of(&camera, [0.75, 0.5, 0.0], SIZE);
        assert_colour(
            &image,
            x,
            y,
            RED,
            2.0,
            &what("the blank over the lower tool"),
        );
        let (x, y) = pixel_of(&camera, [1.25, 0.5, -0.25], SIZE);
        assert_grey(&image, x, y, &what("the lower tool beside the blank"));
        if edges {
            let (x, y) = pixel_of(&camera, [0.0, 0.5, 0.0], SIZE);
            for (i, j) in around(&image, x, y) {
                assert_grey(&image, i, j, &what("the blank's edge under the upper tool"));
            }
            let (x, y) = pixel_of(&camera, [1.0, 0.5, 0.0], SIZE);
            assert!(
                around(&image, x, y).any(|(i, j)| colour_is(&image, i, j, BLACK, 2.0)),
                "{}",
                what("no black pixel at the blank's edge over the lower tool")
            );
        }
    }
}

/// AC #7, from below: now the tool at z = −0.25 is in front of the blank, and the blank in
/// front of the tool at z = 0.25. Both are seen from their other side, so nothing may be culled.
#[test]
fn tools_and_the_blank_hide_each_other_by_depth_from_below() {
    let (shell, tools) = depth_scene();
    let (min, max) = bounds(&shell, &tools);
    let camera = Camera::fit(min, max, [0.0, 0.0, 1.0], 1.0);
    let image = render_to_image(&shell, &tools, &camera, &options((0.0, 1.0), false), SIZE)
        .unwrap_or_else(|e| panic!("render_to_image: {e}"));
    let (x, y) = pixel_of(&camera, [0.75, 0.5, -0.25], SIZE);
    assert_grey(&image, x, y, "from below: the lower tool under the blank");
    let (x, y) = pixel_of(&camera, [0.25, 0.5, 0.0], SIZE);
    assert_colour(
        &image,
        x,
        y,
        RED,
        2.0,
        "from below: the blank under the upper tool",
    );
    let (x, y) = pixel_of(&camera, [-0.25, 0.5, 0.25], SIZE);
    assert_grey(&image, x, y, "from below: the upper tool beside the blank");
}

/// The scene at forming scale: a red blank of 500 mm × 500 mm at z = 0, a tool 0.5 mm above it
/// over x in [−50, 250] and one 0.5 mm below it over x in [250, 550], as in contact. Framed
/// whole, at some 1100 mm, 0.5 mm is about 4.5·10⁻⁶ in depth, some 76 steps of f32 depth: a
/// depth buffer of 16 bits cannot tell them apart, and a face bias much above what the edges
/// need pushes the blank behind the lower tool.
fn forming_scene() -> (ShellMesh, [ToolMesh; 2]) {
    let shell = grid(1, 1, 500.0, Some(Values::PerElement(vec![1.0])));
    let tools = [
        square_tool(-50.0, -50.0, 250.0, 550.0, 0.5),
        square_tool(250.0, -50.0, 550.0, 550.0, -0.5),
    ];
    (shell, tools)
}

/// Checks the forming scene seen along `direction`, ±Z: `near` is the x of the tool in front
/// of the blank, `far` of the one behind it.
fn check_forming_scene(direction: [f32; 3], near: f32, far: f32) {
    let (shell, tools) = forming_scene();
    let (min, max) = bounds(&shell, &tools);
    let camera = Camera::fit(min, max, direction, 1.0);
    let z_near = if direction[2] < 0.0 { 0.5 } else { -0.5 };
    for edges in [false, true] {
        let image = render_to_image(&shell, &tools, &camera, &options((0.0, 1.0), edges), SIZE)
            .unwrap_or_else(|e| panic!("render_to_image: {e}"));
        let what = |s: &str| format!("along {direction:?}, edges {edges}: {s}");
        let (x, y) = pixel_of(&camera, [near, 250.0, z_near], SIZE);
        assert_grey(&image, x, y, &what("the tool in front of the blank"));
        let (x, y) = pixel_of(&camera, [far, 250.0, 0.0], SIZE);
        assert_colour(
            &image,
            x,
            y,
            RED,
            2.0,
            &what("the blank in front of the tool"),
        );
        if edges {
            // The blank's edges at x = 0 and x = 500: hidden by the tool in front, shown over
            // the tool behind.
            let hidden = if near < 250.0 { 0.0 } else { 500.0 };
            let (x, y) = pixel_of(&camera, [hidden, 250.0, 0.0], SIZE);
            for (i, j) in around(&image, x, y) {
                assert_grey(&image, i, j, &what("the edge under the tool in front"));
            }
            let (x, y) = pixel_of(&camera, [500.0 - hidden, 250.0, 0.0], SIZE);
            assert!(
                around(&image, x, y).any(|(i, j)| colour_is(&image, i, j, BLACK, 2.0)),
                "{}",
                what("no black pixel at the edge over the tool behind")
            );
        }
    }
}

/// AC #7 at forming scale, from above: the tool 0.5 mm above the blank is grey over it, and the
/// blank red over the tool 0.5 mm below it.
#[test]
fn at_forming_scale_tools_and_the_blank_hide_each_other_from_above() {
    check_forming_scene([0.0, 0.0, -1.0], 125.0, 375.0);
}

/// AC #7 at forming scale, from below: the mirror image.
#[test]
fn at_forming_scale_tools_and_the_blank_hide_each_other_from_below() {
    check_forming_scene([0.0, 0.0, 1.0], 375.0, 125.0);
}

/// The tools are shaded as `ToolMesh` says, 255·(0.2 + 0.7·|cos θ|): seen from above, a
/// horizontal face is 0.9, 229.5, and a face at 60° to the horizontal, whose normal is 60°
/// from the camera's axis, 0.55, 140.25; each within 2 levels.
#[test]
fn a_tool_face_is_grey_by_its_angle_to_the_camera() {
    let flat = square_tool(-1.0, -0.5, 0.0, 0.5, 0.0);
    let (c, s) = (0.5_f32, 0.75_f32.sqrt());
    let tilted = ToolMesh {
        positions: vec![
            [0.2, -0.5, 0.0],
            [0.2 + c, -0.5, s],
            [0.2 + c, 0.5, s],
            [0.2, 0.5, 0.0],
        ],
        triangles: vec![[0, 1, 2], [0, 2, 3]],
    };
    let tools = [flat, tilted];
    let (image, camera) = render_top(
        &ShellMesh::default(),
        &tools,
        &options((0.0, 1.0), false),
        SIZE,
    );
    let (x, y) = pixel_of(&camera, [-0.5, 0.0, 0.0], SIZE);
    assert_colour(&image, x, y, tool_grey(1.0), 2.0, "the horizontal face");
    let (x, y) = pixel_of(&camera, [0.2 + c / 2.0, 0.0, s / 2.0], SIZE);
    assert_colour(&image, x, y, tool_grey(0.5), 2.0, "the face at 60°");
}

/// With nothing to draw, every pixel is the background; at 31 × 17 pixels a row is 124 bytes,
/// so a row padding to 256 bytes that is not removed shifts every row after the first.
#[test]
fn an_empty_scene_is_the_background_in_every_pixel() {
    let camera = Camera::fit([0.0; 3], [1.0; 3], [0.0, 0.0, -1.0], 31.0 / 17.0);
    let image = render_to_image(
        &ShellMesh::default(),
        &[],
        &camera,
        &options((0.0, 1.0), true),
        (31, 17),
    )
    .unwrap_or_else(|e| panic!("render_to_image: {e}"));
    assert_eq!(
        (image.width, image.height, image.pixels.len()),
        (31, 17, 4 * 31 * 17)
    );
    for y in 0..17 {
        for x in 0..31 {
            assert_colour(&image, x, y, BACKGROUND_BYTES, 2.0, "the background");
        }
    }
}

/// The alpha channel is 255 where the scene is drawn, and the background's alpha elsewhere:
/// here 0, a transparent background.
#[test]
fn the_alpha_is_opaque_on_the_scene_and_the_backgrounds_elsewhere() {
    let shell = grid(1, 1, 1.0, Some(Values::PerNode(vec![0.0, 1.0, 0.0, 1.0])));
    let mut options = options((0.0, 1.0), true);
    options.background[3] = 0.0;
    let (image, _) = render_top(&shell, &[], &options, SIZE);
    assert_eq!(image.pixel(200, 200)[3], 255, "the centre");
    assert_eq!(image.pixel(0, 0)[3], 0, "a corner");
}

/// AC #1's other half is a unit test in src/offscreen.rs (no adapter); this one: a size with a
/// side of 0, or above the largest texture of the limits that `render_to_image` requests,
/// 8192, is a `RenderError::InvalidSize` that names the limit, not a panic. On a GPU that
/// offers more, a renderer that requests the adapter's limits names a larger one.
#[test]
fn a_size_without_pixels_or_above_the_limit_is_an_error() {
    let shell = grid(1, 1, 1.0, None);
    let camera = top_view(&shell, &[], (10, 10));
    let options = options((0.0, 1.0), false);
    let render =
        |size| render_to_image(&shell, &[], &camera, &options, size).map(|i| (i.width, i.height));
    // render_to_image requests wgpu::Limits::default(), whatever the adapter offers.
    let limit = 8192;
    assert_eq!(
        render((0, 10)),
        Err(RenderError::InvalidSize {
            width: 0,
            height: 10,
            limit
        })
    );
    assert_eq!(
        render((10, 0)),
        Err(RenderError::InvalidSize {
            width: 10,
            height: 0,
            limit
        })
    );
    assert_eq!(
        render((limit + 1, 1)),
        Err(RenderError::InvalidSize {
            width: limit + 1,
            height: 1,
            limit
        })
    );
}

/// The camera that frames `grid(2, 1, ..)` from above in a small image, for the panic tests.
fn small_view() -> Camera {
    Camera::fit([0.0; 3], [2.0, 1.0, 0.0], [0.0, 0.0, -1.0], 1.0)
}

#[test]
#[should_panic(expected = "node 7")]
fn a_quad_that_names_a_missing_node_panics() {
    let mut shell = grid(2, 1, 1.0, None);
    shell.quads[1][2] = 7;
    let _ = render_to_image(
        &shell,
        &[],
        &small_view(),
        &options((0.0, 1.0), false),
        (9, 9),
    );
}

#[test]
#[should_panic(expected = "values")]
fn node_values_that_do_not_match_the_positions_panic() {
    let shell = grid(2, 1, 1.0, Some(Values::PerNode(vec![0.0; 5])));
    let _ = render_to_image(
        &shell,
        &[],
        &small_view(),
        &options((0.0, 1.0), false),
        (9, 9),
    );
}

#[test]
#[should_panic(expected = "values")]
fn element_values_that_do_not_match_the_quads_panic() {
    let shell = grid(2, 1, 1.0, Some(Values::PerElement(vec![0.0; 3])));
    let _ = render_to_image(
        &shell,
        &[],
        &small_view(),
        &options((0.0, 1.0), false),
        (9, 9),
    );
}

/// The first of two tools names node 5, which it does not have, though the two together have
/// eight positions: each tool's indices are its own.
#[test]
#[should_panic(expected = "node 5")]
fn a_tool_triangle_that_names_a_missing_node_panics() {
    let mut first = square_tool(0.0, 0.0, 1.0, 1.0, 0.5);
    first.triangles[1][1] = 5;
    let second = square_tool(1.0, 0.0, 2.0, 1.0, 0.5);
    let shell = grid(2, 1, 1.0, None);
    let _ = render_to_image(
        &shell,
        &[first, second],
        &small_view(),
        &options((0.0, 1.0), false),
        (9, 9),
    );
}

/// A tool's grey does not depend on the order of its triangle's indices, which turns its normal
/// around: seen from above, a horizontal face wound clockwise and one wound counterclockwise
/// are both 0.9.
#[test]
fn a_tool_face_has_the_same_grey_whichever_way_it_is_wound() {
    let counterclockwise = square_tool(-1.0, -0.5, 0.0, 0.5, 0.0);
    let mut clockwise = square_tool(0.5, -0.5, 1.5, 0.5, 0.0);
    for triangle in &mut clockwise.triangles {
        triangle.swap(1, 2);
    }
    let tools = [counterclockwise, clockwise];
    let (image, camera) = render_top(
        &ShellMesh::default(),
        &tools,
        &options((0.0, 1.0), false),
        SIZE,
    );
    for x in [-0.5, 1.0] {
        let (i, j) = pixel_of(&camera, [x, 0.0, 0.0], SIZE);
        assert_colour(&image, i, j, tool_grey(1.0), 2.0, "a horizontal face");
    }
}

/// AC #7 at forming scale in tilted views (review round 1): the tool 0.5 mm in front of the
/// blank is grey over it, the blank is red over the tool 0.5 mm behind it, and the edges are
/// hidden by the tool in front and shown over the tool behind, with edges on and off. A depth
/// bias with a slope term, or lines drawn over the faces, fail here.
#[test]
fn at_forming_scale_tools_and_the_blank_hide_each_other_in_tilted_views() {
    // From above, with the tool at x < 250 in front; from below, the tool at x > 250.
    check_forming_scene([0.3, 0.0, -1.0], 125.0, 375.0);
    check_forming_scene([0.3, 0.2, -1.0], 125.0, 375.0);
    check_forming_scene([1.0, 1.0, -1.0], 125.0, 375.0);
    check_forming_scene([1.0, 1.0, 1.0], 375.0, 125.0);
    check_forming_scene([-0.5, 1.0, 1.0], 375.0, 125.0);
}

/// A 500 mm blank of 10 × 10 elements under a tool 0.5 mm in front of it, covering it: with edges on, not one black
/// pixel shows through the tool, in any of the views, and the blank's colour does not either.
/// Behind the tool the same blank shows its edges: black pixels, and red.
#[test]
fn a_tool_in_front_hides_every_edge_and_a_tool_behind_hides_none_in_tilted_views() {
    let shell = grid(10, 10, 50.0, Some(Values::PerElement(vec![1.0; 100])));
    let count = |image: &Image, colour: [f32; 3]| {
        (0..image.height)
            .flat_map(|y| (0..image.width).map(move |x| (x, y)))
            .filter(|&(x, y)| colour_is(image, x, y, colour, 2.0))
            .count()
    };
    for direction in [
        [0.0, 0.0, -1.0],
        [0.0, 1.0, -1.0],
        [0.3, 0.0, -1.0],
        [1.0, 1.0, -1.0],
        [1.0, 1.0, 1.0],
    ] {
        // The tool is in front when it is on the side of the eye.
        let in_front = if direction[2] < 0.0 { 0.5 } else { -0.5 };
        let cover = |z: f32| square_tool(-50.0, -50.0, 550.0, 550.0, z);
        let (min, max) = bounds(&shell, &[cover(in_front)]);
        let camera = Camera::fit(min, max, direction, 1.0);
        let draw = |z: f32| {
            let tools = [cover(z)];
            render_to_image(&shell, &tools, &camera, &options((0.0, 1.0), true), SIZE)
                .unwrap_or_else(|e| panic!("render_to_image: {e}"))
        };
        let in_front_image = draw(in_front);
        assert_eq!(
            count(&in_front_image, BLACK),
            0,
            "along {direction:?}, in front"
        );
        assert_eq!(
            count(&in_front_image, RED),
            0,
            "along {direction:?}, in front"
        );
        let behind_image = draw(-in_front);
        assert!(
            count(&behind_image, BLACK) > 100,
            "along {direction:?}, behind"
        );
        assert!(
            count(&behind_image, RED) > 1000,
            "along {direction:?}, behind"
        );
        assert_eq!(
            count(&behind_image, [51.0; 3]),
            0,
            "along {direction:?}, behind"
        );
    }
}

/// The tools' shade follows the camera's axis, not a fixed light: a horizontal tool seen along
/// (1, 0, −1), 45° from its normal, is 255·(0.2 + 0.7·cos 45°) = 177.2, within 2 levels. A
/// light along +Z gives 229.5.
#[test]
fn a_tool_face_is_grey_by_its_angle_to_the_camera_in_an_oblique_view() {
    let tools = [square_tool(-1.0, -1.0, 1.0, 1.0, 0.0)];
    let (min, max) = bounds(&ShellMesh::default(), &tools);
    let camera = Camera::fit(min, max, [1.0, 0.0, -1.0], 1.0);
    let image = render_to_image(
        &ShellMesh::default(),
        &tools,
        &camera,
        &options((0.0, 1.0), false),
        SIZE,
    )
    .unwrap_or_else(|e| panic!("render_to_image: {e}"));
    let (x, y) = pixel_of(&camera, [0.0, 0.0, 0.0], SIZE);
    assert_colour(
        &image,
        x,
        y,
        tool_grey(std::f32::consts::FRAC_1_SQRT_2),
        2.0,
        "a horizontal face seen at 45°",
    );
}
