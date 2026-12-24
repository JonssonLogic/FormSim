// The tools: grey, shaded, from both sides (FS-109).
//
// R = G = B: the sRGB level g = 0.2 + 0.7·|cos θ|, with θ the angle between the triangle's
// normal and the camera's axis b, from the target toward the eye. A ToolMesh has no vertex
// normals: the CPU gives each vertex its triangle's unit normal (or zero for a degenerate
// triangle), and it reaches the fragment flat. The absolute value makes the shading
// independent of the normal's sign, since nothing is culled. As in shell.wgsl, an sRGB target
// gets the linear value of the grey, any other target the sRGB value itself.

struct Uniforms {
    // The view-projection, column-major.
    view_projection: mat4x4<f32>,
    // The camera's axis b, from the target toward the eye (xyz).
    axis: vec4<f32>,
    // The fringe's range: x = min, y = max (not used here).
    range: vec4<f32>,
    // x: 1 for an sRGB target, 0 otherwise (y and z: only the shell uses them).
    flags: vec4<u32>,
}

@group(0) @binding(0) var<uniform> u: Uniforms;

struct Vertex {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
}

struct Tool {
    @builtin(position) clip: vec4<f32>,
    @location(0) @interpolate(flat) normal: vec3<f32>,
}

@vertex
fn vs_main(v: Vertex) -> Tool {
    var out: Tool;
    out.clip = u.view_projection * vec4<f32>(v.position, 1.0);
    out.normal = v.normal;
    return out;
}

// IEC 61966-2-1: the linear value of an sRGB component.
fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        return c / 12.92;
    }
    return pow((c + 0.055) / 1.055, 2.4);
}

@fragment
fn fs_main(in: Tool) -> @location(0) vec4<f32> {
    let level = 0.2 + 0.7 * abs(dot(in.normal, u.axis.xyz));
    if u.flags.x == 1u {
        return vec4<f32>(vec3<f32>(srgb_to_linear(level)), 1.0);
    }
    return vec4<f32>(vec3<f32>(level), 1.0);
}
