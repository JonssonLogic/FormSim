//! Geometry files (.fsgeo, STL, OBJ), Nagata patches, BVH, closest-point and projection queries.
//!
//! Part of FormSim. M1 (FS-107) holds the rigid tools as triangle meshes, as
//! `docs/theory/geometry.md` specifies them:
//!
//! - [`read_stl`]: binary and ASCII STL files, in the length unit the caller states
//!   (R-GEO-03);
//! - [`TriMesh`]: a welded, consistently oriented triangle mesh with its face normals and the
//!   pseudo-normals of its edges and vertices;
//! - [`closest_on_triangle`] and [`closest_brute_force`]: the closest point by Ericson's region
//!   test, on one triangle and over a whole mesh;
//! - [`Bvh`]: the bounding-volume hierarchy, whose query gives the brute force's answer bit for
//!   bit.
//!
//! Coordinates are in mm (ADR-0005) once a file is read. Contact (FS-112) queries the
//! hierarchy in the tool's own frame for every blank node in every time step, so the queries
//! are hot code: they allocate nothing.

mod bvh;
mod closest;
mod error;
mod stl;
mod trimesh;

pub use bvh::{Bvh, BvhNode, BvhNodeKind};
pub use closest::{ClosestPoint, Feature, closest_brute_force, closest_on_triangle};
pub use error::GeomError;
pub use stl::{ImportReport, LengthUnit, StlImport, read_stl};
pub use trimesh::{TriId, TriMesh, VertexId, WeldReport};
