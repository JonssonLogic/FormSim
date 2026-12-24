// The blank: its faces, coloured by the fringe, and its element edges (FS-109).
//
// - Faces: the value is interpolated across each triangle and the colour is looked up per
//   pixel, with the stops of `colormap` and the rule of `fringe_colour` for the range (a range
//   with min = max is a step, with no division by zero). So a fringe between two nodes shows
//   the colours in between, not a blend of the two end colours. Values per node use WGSL's
//   default, perspective-correct interpolation; values per element use `@interpolate(flat)`,
//   so that each pixel gets the value bit for bit. Without values the faces are white. The
//   faces are pushed away from the camera by the pipeline's depth bias, so that the edges stay
//   in front of them.
// - Edges: black, as lines at their true depth.
// - Colours are sRGB values. For an sRGB target the shader writes their linear values
//   (IEC 61966-2-1), which the hardware encodes back; for any other target, the sRGB values
//   themselves.
//
// The uniforms are the same as in tool.wgsl, and are written by `Renderer::prepare`.

struct Uniforms {
    // The view-projection, column-major.
    view_projection: mat4x4<f32>,
    // The camera's axis b, from the target toward the eye (xyz).
    axis: vec4<f32>,
    // The fringe's range: x = min, y = max.
    range: vec4<f32>,
    // x: 1 for an sRGB target, 0 otherwise; y: the values, 0 none, 1 per node, 2 per element.
    flags: vec4<u32>,
}

@group(0) @binding(0) var<uniform> u: Uniforms;

struct Vertex {
    // x, y, z in mm.
    @location(0) position: vec3<f32>,
    @location(1) value: f32,
}

struct Faces {
    @builtin(position) clip: vec4<f32>,
    @location(0) node_value: f32,
    @location(1) @interpolate(flat) element_value: f32,
}

@vertex
fn vs_main(v: Vertex) -> Faces {
    var out: Faces;
    out.clip = u.view_projection * vec4<f32>(v.position, 1.0);
    out.node_value = v.value;
    out.element_value = v.value;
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

// The colour of a value in the range; a range with min = max is a step.
fn fringe_colour(value: f32, lo: f32, hi: f32) -> vec3<f32> {
    let width = hi - lo;
    let ramp = (value - lo) / max(width, 1.0e-30);
    let step_up = select(0.0, 1.0, value > lo);
    return colormap(select(step_up, ramp, width > 0.0));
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

@fragment
fn fs_main(in: Faces) -> @location(0) vec4<f32> {
    var colour = vec3<f32>(1.0);
    if u.flags.y == 1u {
        colour = fringe_colour(in.node_value, u.range.x, u.range.y);
    } else if u.flags.y == 2u {
        colour = fringe_colour(in.element_value, u.range.x, u.range.y);
    }
    return output_colour(colour);
}

@fragment
fn fs_edge(in: Faces) -> @location(0) vec4<f32> {
    return output_colour(vec3<f32>(0.0));
}
