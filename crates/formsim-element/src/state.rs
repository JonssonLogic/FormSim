//! The state of all elements, in flat arrays indexed by element (shell.md, "Nodal variables
//! and element state").

use formsim_material::PointState;

use crate::ShellParams;

/// The state of all elements of a mesh, in flat arrays indexed by element: the thickness, the
/// in-plane stress and ε̄p at every integration point, the transverse shear stresses and the
/// five hourglass resultants (shell.md, "Nodal variables and element state").
///
/// All components are in the element frame and are carried from one step's frame to the next
/// without transformation: that is what makes the formulation corotational. In M1 the element
/// frame is the material frame (material.md, "Conventions").
///
/// The arrays keep their lengths: the slices that the methods return can change the values
/// but not the number of elements or points.
#[derive(Clone, Debug, PartialEq)]
pub struct ElementStates {
    /// NIP, the points per element.
    nip: usize,
    /// t per element, in mm.
    thickness: Vec<f64>,
    /// The integration points, NIP per element, element after element.
    points: Vec<PointState>,
    /// (σ23, σ31) per element, in MPa.
    transverse_shear: Vec<[f64; 2]>,
    /// (Qᴹx, Qᴹy, Qᴮx, Qᴮy, Qᵂ) per element.
    hourglass: Vec<[f64; 5]>,
}

impl ElementStates {
    /// The state at the start of a run (explicit.md, "Central differences"): `n_elements`
    /// elements of the thickness `t0` (mm), with zero stress and ε̄p = 0 at each of the
    /// `params.nip()` points, and zero transverse shear and hourglass resultants.
    ///
    /// t0 must be finite and positive; it is not checked.
    pub fn new(n_elements: usize, params: &ShellParams, t0: f64) -> Self {
        let nip = params.nip();
        Self {
            nip,
            thickness: vec![t0; n_elements],
            points: vec![PointState::default(); n_elements * nip],
            transverse_shear: vec![[0.0; 2]; n_elements],
            hourglass: vec![[0.0; 5]; n_elements],
        }
    }

    /// The number of elements.
    pub fn len(&self) -> usize {
        self.thickness.len()
    }

    /// True if there are no elements.
    pub fn is_empty(&self) -> bool {
        self.thickness.is_empty()
    }

    /// NIP, the number of integration points of each element.
    pub fn nip(&self) -> usize {
        self.nip
    }

    /// The thickness of each element, in mm.
    pub fn thickness(&self) -> &[f64] {
        &self.thickness
    }

    /// The thickness of each element, to change.
    pub fn thickness_mut(&mut self) -> &mut [f64] {
        &mut self.thickness
    }

    /// The integration points of all elements: element e's NIP points are
    /// `points()[e * nip .. (e + 1) * nip]`, in ascending order of ζ, from the bottom
    /// (ζ = −1) to the top (ζ = +1). Stresses in MPa, tensor shear.
    pub fn points(&self) -> &[PointState] {
        &self.points
    }

    /// The integration points of all elements, to change.
    pub fn points_mut(&mut self) -> &mut [PointState] {
        &mut self.points
    }

    /// The integration points of element `element`.
    ///
    /// # Panics
    ///
    /// If `element` is not below [`len`](Self::len).
    pub fn element_points(&self, element: usize) -> &[PointState] {
        &self.points[element * self.nip..(element + 1) * self.nip]
    }

    /// The transverse shear stresses (σ23, σ31) of each element, in MPa: G times the shear
    /// strain, without the shear correction factor.
    pub fn transverse_shear(&self) -> &[[f64; 2]] {
        &self.transverse_shear
    }

    /// The transverse shear stresses, to change.
    pub fn transverse_shear_mut(&mut self) -> &mut [[f64; 2]] {
        &mut self.transverse_shear
    }

    /// The hourglass resultants (Qᴹx, Qᴹy, Qᴮx, Qᴮy, Qᵂ) of each element: Qᴹ and Qᵂ are forces
    /// in N, Qᴮ moments in N·mm.
    pub fn hourglass(&self) -> &[[f64; 5]] {
        &self.hourglass
    }

    /// The hourglass resultants, to change.
    pub fn hourglass_mut(&mut self) -> &mut [[f64; 5]] {
        &mut self.hourglass
    }

    /// The four arrays at once, for the mesh pass to split by element.
    pub(crate) fn parts_mut(&mut self) -> StateParts<'_> {
        StateParts {
            thickness: &mut self.thickness,
            points: &mut self.points,
            transverse_shear: &mut self.transverse_shear,
            hourglass: &mut self.hourglass,
        }
    }
}

/// The arrays of [`ElementStates`], borrowed together.
pub(crate) struct StateParts<'a> {
    pub(crate) thickness: &'a mut [f64],
    pub(crate) points: &'a mut [PointState],
    pub(crate) transverse_shear: &'a mut [[f64; 2]],
    pub(crate) hourglass: &'a mut [[f64; 5]],
}
