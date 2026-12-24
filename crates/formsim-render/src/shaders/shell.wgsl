// The blank: its faces, coloured by the fringe, and its element edges (FS-109).
//
// The scaffold's stub: the implementer writes the shaders, as the doc comments of `Renderer`,
// `ShellMesh` and `colormap` describe them.
//
// - Faces: interpolate the value across each triangle and look up the colour per pixel, with
//   the stops of `colormap` and the rule of `fringe_colour` for the range (a range with
//   min = max is a step, with no division by zero: WGSL lets an implementation assume that no
//   NaN or infinity occurs). So a fringe between two nodes shows the colours in between, not a
//   blend of the two end colours. Values per node use WGSL's default, perspective-correct
//   interpolation, not `@interpolate(linear)`, which is linear on the screen. Values per
//   element use `@interpolate(flat)`, so that each pixel gets the value bit for bit. Without
//   values the faces are white. The faces are pushed away from the camera by a small depth
//   bias, so that the edges stay in front of them.
// - Edges: black, as lines at their true depth (WebGPU allows no depth bias on lines).
// - Colours are sRGB values. For an sRGB target the shader writes their linear values
//   (IEC 61966-2-1, as `Renderer::new` gives it), which the hardware encodes back; for any
//   other target, the sRGB values themselves.
