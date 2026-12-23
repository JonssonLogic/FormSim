// The tools: grey, shaded, from both sides (FS-109).
//
// The scaffold's stub: the implementer writes the shader, as the doc comments of `Renderer`
// and `ToolMesh` describe it.
//
// - R = G = B, between 0.2 and 0.9 in sRGB: lighter where a triangle faces the eye, darker
//   where it is turned away. A ToolMesh has no vertex normals, so each triangle is flat; its
//   normal can come from the screen-space derivatives of the position (`dpdx`, `dpdy`), and the
//   shading must not depend on the normal's sign, since nothing is culled.
// - As in shell.wgsl, an sRGB target gets the linear value of the grey, any other target the
//   sRGB value itself.
