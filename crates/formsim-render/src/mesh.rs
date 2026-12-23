//! The meshes the renderer draws: the blank's quads and the tools' triangles.

/// The blank as the renderer sees it: f32 positions in mm, quads, and an optional scalar that
/// the fringe shows.
///
/// - Each quad lists four indices into `positions`. It is drawn as the two triangles
///   (n0, n1, n2) and (n0, n2, n3), so the diagonal n0–n2 is shared, and from both sides:
///   nothing is culled.
/// - [`Values::PerNode`] holds one value per position, interpolated linearly across each of
///   the two triangles, and [`Values::PerElement`] one value per quad, constant on it.
/// - Without values (`None`), the faces are white, (255, 255, 255).
///
/// Positions and values are finite; the renderer does not check them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShellMesh {
    /// The node positions in mm.
    pub positions: Vec<[f32; 3]>,
    /// The quads: four indices into `positions` each, counterclockwise about the blank's
    /// normal as in `formsim-mesh`; the renderer does not depend on the order's direction.
    pub quads: Vec<[u32; 4]>,
    /// The scalar shown as a fringe, or `None` for white faces.
    pub values: Option<Values>,
}

/// The scalar a [`ShellMesh`] shows.
#[derive(Clone, Debug, PartialEq)]
pub enum Values {
    /// One value per position, interpolated across each triangle of a quad.
    PerNode(Vec<f32>),
    /// One value per quad, constant on it.
    PerElement(Vec<f32>),
}

/// A rigid tool as the renderer sees it: f32 positions in mm and triangles, at the tool's
/// current position (the caller adds the tool's translation).
///
/// It is drawn grey, from both sides: R = G = B, between 0.2 and 0.9 in sRGB, so that it stands
/// out from the black edges and from a white blank. It is shaded by the angle between each
/// triangle's normal and the line of sight: lighter where the triangle faces the eye, darker
/// where it is turned away. No vertex normals are given, so each triangle is flat.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToolMesh {
    /// The vertex positions in mm.
    pub positions: Vec<[f32; 3]>,
    /// The triangles: three indices into `positions` each.
    pub triangles: Vec<[u32; 3]>,
}
