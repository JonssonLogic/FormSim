// The blank: its faces, coloured by the fringe, with its element edges drawn in them (FS-109).
//
// - Faces: the value is interpolated across each triangle and the colour is looked up per
//   pixel, with the stops of `colormap` and the rule of `fringe_colour` for the range (a range
//   with min = max is a step, with no division by zero). So a fringe between two nodes shows
//   the colours in between, not a blend of the two end colours. Values per node use WGSL's
//   default, perspective-correct interpolation; values per element use `@interpolate(flat)`,
//   so that each pixel gets the value bit for bit. Without values the faces are white.
// - Edges: black, drawn by the face's own fragments, so that they have the faces' depth and need
//   no depth bias. Each corner of a quad has quad coordinates (u, v): n0 (0, 0), n1 (1, 0),
//   n2 (1, 1), n3 (0, 1), interpolated perspective-correct, so that u and v are linear in the
//   quad's plane. The edges are where u or v is 0 or 1; the diagonal n0-n2, where u = v, is
//   not an edge. A fragment is black when its distance to the nearest edge is under one pixel,
//   which is measured by the screen-space gradient of u and v. (Lines drawn over the faces
//   cannot do this: a depth bias that hides the faces' own pixels from their lines also moves
//   the faces behind a tool that is 0.5 mm behind them in a tilted view.)
// - Colours are sRGB values. For an sRGB target the shader writes their linear values
//   (IEC 61966-2-1), which the hardware encodes back; for any other target, the sRGB values
//   themselves.
//
// The uniforms are the same as in tool.wgsl, and are written by `Renderer::prepare` and
// `Renderer::set_shell` (the kind of values).

struct Uniforms {
    // The view-projection, column-major.
    view_projection: mat4x4<f32>,
    // The camera's axis b, from the target toward the eye (xyz).
    axis: vec4<f32>,
    // The fringe's range: x = min, y = max.
    range: vec4<f32>,
    // x: 1 for an sRGB target, 0 otherwise; y: the values, 0 none, 1 per node, 2 per element;
    // z: 1 when the edges are drawn.
    flags: vec4<u32>,
}

@group(0) @binding(0) var<uniform> u: Uniforms;

struct Vertex {
    @builtin(vertex_index) index: u32,
    // x, y, z in mm.
    @location(0) position: vec3<f32>,
    @location(1) value: f32,
}

struct Faces {
    @builtin(position) clip: vec4<f32>,
    @location(0) node_value: f32,
    @location(1) @interpolate(flat) element_value: f32,
    @location(2) quad: vec2<f32>,
}

@vertex
fn vs_main(v: Vertex) -> Faces {
    var out: Faces;
    out.clip = u.view_projection * vec4<f32>(v.position, 1.0);
    out.node_value = v.value;
    out.element_value = v.value;
    // Four vertices per quad, in the order n0 to n3, and the index buffer holds their own
    // numbers: the corner is the index modulo 4.
    let corner = v.index % 4u;
    out.quad = vec2<f32>(
        select(0.0, 1.0, corner == 1u || corner == 2u),
        select(0.0, 1.0, corner >= 2u),
    );
    return out;
}

// The colormap's colour at t in [0, 1]: blue, cyan, green, yellow and red at 0, 0.25, 0.5,
// 0.75 and 1, interpolated linearly in sRGB between the stops.
fn colormap(t_in: f32) -> vec3<f32> {
    let t = clamp(t_in, 0.0, 1.0);
    let r = clamp(4.0 * t - 2.0, 0.0, 1.0);
    let g = clamp(4.0 * t, 0.0, 1.0) - clamp(4.0 * t - 3.0, 0.0, 1.0);
    let b = 1.0 - clamp(4.0 * t - 1.0, 0.0, 1.0);
    return vec3<f32>(r, g, b);
}

// The colour of a value in the range; a range with min = max is a step. For width > 0 the value
// is clamped to the range first, so that the ratio is in [0, 1] whatever the width: a division
// by a tiny width could overflow to infinity, which WGSL lets an implementation assume never
// happens.
fn fringe_colour(value: f32, lo: f32, hi: f32) -> vec3<f32> {
    let width = hi - lo;
    if width > 0.0 {
        return colormap((clamp(value, lo, hi) - lo) / width);
    }
    return colormap(select(0.0, 1.0, value > lo));
}

// IEC 61966-2-1: the linear value of an sRGB component.
fn srgb_to_linear(c: vec3<f32>) -> vec3<f32> {
    let low = c / 12.92;
    let high = pow((c + vec3<f32>(0.055)) / 1.055, vec3<f32>(2.4));
    return select(high, low, c <= vec3<f32>(0.04045));
}

// What the target gets for the sRGB colour c.
fn output_colour(c: vec3<f32>) -> vec4<f32> {
    if u.flags.x == 1u {
        return vec4<f32>(srgb_to_linear(c), 1.0);
    }
    return vec4<f32>(c, 1.0);
}

// The distance in pixels from the fragment to the nearest edge of its quad. The derivatives are
// computed here, outside any branch of the caller.
fn edge_distance(quad: vec2<f32>) -> f32 {
    let gu = vec2<f32>(dpdx(quad.x), dpdy(quad.x));
    let gv = vec2<f32>(dpdx(quad.y), dpdy(quad.y));
    let du = min(quad.x, 1.0 - quad.x) / max(length(gu), 1.0e-20);
    let dv = min(quad.y, 1.0 - quad.y) / max(length(gv), 1.0e-20);
    return min(du, dv);
}

@fragment
fn fs_main(in: Faces) -> @location(0) vec4<f32> {
    let distance = edge_distance(in.quad);
    var colour = vec3<f32>(1.0);
    if u.flags.y == 1u {
        colour = fringe_colour(in.node_value, u.range.x, u.range.y);
    } else if u.flags.y == 2u {
        colour = fringe_colour(in.element_value, u.range.x, u.range.y);
    }
    if u.flags.z == 1u && distance < 1.0 {
        colour = vec3<f32>(0.0);
    }
    return output_colour(colour);
}
