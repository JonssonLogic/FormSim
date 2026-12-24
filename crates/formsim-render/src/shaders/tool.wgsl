// The tools: grey, shaded, from both sides (FS-109).
//
// The scaffold's stub: the implementer writes the shader, as the doc comments of `Renderer`
// and `ToolMesh` describe it.
//
// - R = G = B: the sRGB level g = 0.2 + 0.7·|cos θ|, with θ the angle between the triangle's
//   normal and the camera's axis b, from the target toward the eye. A ToolMesh has no vertex
//   normals, so each triangle is flat; its normal can come from the screen-space derivatives of
//   the position (`dpdx`, `dpdy`), and the absolute value makes the shading independent of the
//   normal's sign, since nothing is culled.
// - As in shell.wgsl, an sRGB target gets the linear value of the grey, any other target the
//   sRGB value itself.
