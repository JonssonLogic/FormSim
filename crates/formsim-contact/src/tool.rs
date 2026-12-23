//! A tool's surface, and its place at one time.

use formsim_core::math::Vec3;
use formsim_geom::{Bvh, TriMesh};

/// A rigid tool's surface in the tool's own frame: its triangle mesh and the bounding-volume
/// hierarchy built from it (geometry.md, "Bounding-volume hierarchy"). The two are kept
/// together because [`Bvh::closest`] needs the mesh its hierarchy was built from (FS-107).
///
/// Built once per tool, before the run. The hierarchy is never rebuilt or moved: the tool's
/// motion moves the query point instead ([`ContactTool`]).
#[derive(Clone, Debug, PartialEq)]
pub struct ToolSurface {
    mesh: TriMesh,
    bvh: Bvh,
}

impl ToolSurface {
    /// The surface of `mesh`, with the hierarchy built from it.
    pub fn new(mesh: TriMesh) -> ToolSurface {
        let bvh = Bvh::build(&mesh);
        ToolSurface { mesh, bvh }
    }

    /// The mesh, in the tool's own frame.
    pub fn mesh(&self) -> &TriMesh {
        &self.mesh
    }

    /// The hierarchy built from [`mesh`](Self::mesh).
    pub fn bvh(&self) -> &Bvh {
        &self.bvh
    }
}

/// A tool as the contact pass sees it at one time: its surface and its current translation.
#[derive(Clone, Copy, Debug)]
pub struct ContactTool<'a> {
    /// The surface, in the tool's own frame.
    pub surface: &'a ToolSurface,
    /// The translation sT(t)·aT of the tool from its own frame, in mm (explicit.md, "Tool
    /// motion").
    pub translation: Vec3,
}
