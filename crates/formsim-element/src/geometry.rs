//! The corotational geometry of one element at one configuration (shell.md, "Corotational
//! frame", "Area and B", "Hourglass control", "Time step" and "Element validity").

use formsim_core::math::{Mat3, Vec3};

/// h = (1, −1, 1, −1), the hourglass vector of the four nodes.
pub(crate) const H: [f64; 4] = [1.0, -1.0, 1.0, -1.0];

/// The geometry of one element at one configuration, everything the strain rates and the
/// nodal forces need: the corotational frame, the local nodal coordinates, the warping, the
/// area, B and the hourglass shape vector τ.
///
/// - **Frame** from the diagonals: s3 = r31 × r42, ê3 = s3/|s3|; s1 = r21 − (r21 · ê3) ê3,
///   ê1 = s1/|s1|; ê2 = ê3 × ê1, with rIJ = xI − xJ. E = [ê1 ê2 ê3] has the base vectors as
///   columns, so a global vector a has the local components â = Eᵀa.
/// - **Local coordinates** about the centroid x̄ = (x1 + x2 + x3 + x4)/4:
///   x̂I = ê1 · (xI − x̄), ŷI = ê2 · (xI − x̄), ẑI = ê3 · (xI − x̄). Because ê3 is normal to
///   both diagonals, ẑI = zw hI with h = (1, −1, 1, −1).
/// - **Area** 2A = |s3| = x̂31 ŷ42 − x̂42 ŷ31, always positive.
/// - **B**, the derivatives of the bilinear shape functions at the centre:
///   B1I = (1/2A) [ŷ24, ŷ31, ŷ42, ŷ13], B2I = (1/2A) [x̂42, x̂13, x̂24, x̂31].
/// - **τ**, Flanagan and Belytschko's (1981) hourglass shape vector:
///   τI = hI − (hJ x̂J) B1I − (hJ ŷJ) B2I.
///
/// The arrays are indexed by the element's local node, 0 to 3 for shell.md's nodes 1 to 4.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geometry {
    /// ê1.
    e1: Vec3,
    /// ê2.
    e2: Vec3,
    /// ê3.
    e3: Vec3,
    /// x̄.
    centroid: Vec3,
    /// x̂I.
    x_hat: [f64; 4],
    /// ŷI.
    y_hat: [f64; 4],
    /// ẑI.
    z_hat: [f64; 4],
    /// zw = (h · ẑ)/4.
    warping: f64,
    /// A.
    area: f64,
    /// B1I.
    b1: [f64; 4],
    /// B2I.
    b2: [f64; 4],
    /// τI.
    tau: [f64; 4],
}

/// s3 = r31 × r42, whose length is twice the area.
fn diagonal_normal(x: &[Vec3; 4]) -> Vec3 {
    (x[2] - x[0]).cross(&(x[3] - x[1]))
}

/// A = |r31 × r42| / 2, the area of the element from its diagonals: the area of its
/// projection onto the plane normal to s3.
pub(crate) fn diagonal_area(x: &[Vec3; 4]) -> f64 {
    0.5 * diagonal_normal(x).norm()
}

fn dot4(a: &[f64; 4], b: &[f64; 4]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]
}

impl Geometry {
    /// The geometry of the element with the nodes `x` (global coordinates, in mm, numbered
    /// counterclockwise about the normal).
    ///
    /// Returns `None` when the frame does not exist: when the diagonals are parallel (2A = 0),
    /// when side 1–2 has zero length or lies along ê3 (so that it has no direction in the
    /// element plane), or when a coordinate is not finite. A valid mesh never has such an
    /// element; the mesh pass reports it as [`ElementError::Degenerate`].
    ///
    /// [`ElementError::Degenerate`]: crate::ElementError::Degenerate
    pub fn new(x: &[Vec3; 4]) -> Option<Self> {
        let s3 = diagonal_normal(x);
        let two_area = s3.norm();
        // NaN fails `>`; an infinite length fails `is_finite`.
        if !(two_area > 0.0 && two_area.is_finite()) {
            return None;
        }
        let e3 = s3 / two_area;
        let r21 = x[1] - x[0];
        let s1 = r21 - r21.dot(&e3) * e3;
        let length = s1.norm();
        if !(length > 0.0 && length.is_finite()) {
            return None;
        }
        let e1 = s1 / length;
        let e2 = e3.cross(&e1);

        let centroid = (x[0] + x[1] + x[2] + x[3]) * 0.25;
        let mut x_hat = [0.0; 4];
        let mut y_hat = [0.0; 4];
        let mut z_hat = [0.0; 4];
        for i in 0..4 {
            let d = x[i] - centroid;
            x_hat[i] = e1.dot(&d);
            y_hat[i] = e2.dot(&d);
            z_hat[i] = e3.dot(&d);
        }
        // ẑ = zw h holds exactly with this frame; the mean is zw to the rounding.
        let warping = 0.25 * dot4(&H, &z_hat);

        let b1 = [
            (y_hat[1] - y_hat[3]) / two_area,
            (y_hat[2] - y_hat[0]) / two_area,
            (y_hat[3] - y_hat[1]) / two_area,
            (y_hat[0] - y_hat[2]) / two_area,
        ];
        let b2 = [
            (x_hat[3] - x_hat[1]) / two_area,
            (x_hat[0] - x_hat[2]) / two_area,
            (x_hat[1] - x_hat[3]) / two_area,
            (x_hat[2] - x_hat[0]) / two_area,
        ];
        let (hx, hy) = (dot4(&H, &x_hat), dot4(&H, &y_hat));
        let tau = std::array::from_fn(|i| H[i] - hx * b1[i] - hy * b2[i]);

        Some(Self {
            e1,
            e2,
            e3,
            centroid,
            x_hat,
            y_hat,
            z_hat,
            warping,
            area: 0.5 * two_area,
            b1,
            b2,
            tau,
        })
    }

    /// ê1, along side 1–2 projected onto the element plane.
    pub fn e1(&self) -> Vec3 {
        self.e1
    }

    /// ê2 = ê3 × ê1.
    pub fn e2(&self) -> Vec3 {
        self.e2
    }

    /// ê3, the normal, along r31 × r42.
    pub fn e3(&self) -> Vec3 {
        self.e3
    }

    /// E = [ê1 ê2 ê3], with the base vectors as columns.
    pub fn frame(&self) -> Mat3 {
        Mat3::from_columns(&[self.e1, self.e2, self.e3])
    }

    /// x̄, the mean of the four nodes, in global coordinates.
    pub fn centroid(&self) -> Vec3 {
        self.centroid
    }

    /// x̂I, the local x coordinates of the nodes about the centroid, in mm.
    pub fn x_hat(&self) -> &[f64; 4] {
        &self.x_hat
    }

    /// ŷI.
    pub fn y_hat(&self) -> &[f64; 4] {
        &self.y_hat
    }

    /// ẑI = zw hI.
    pub fn z_hat(&self) -> &[f64; 4] {
        &self.z_hat
    }

    /// zw, the warping: half the distance between the two diagonals, positive when nodes 1
    /// and 3 lie above them along ê3.
    pub fn warping(&self) -> f64 {
        self.warping
    }

    /// A = |r31 × r42| / 2, in mm².
    pub fn area(&self) -> f64 {
        self.area
    }

    /// B1I = ∂NI/∂x̂ at the centre, in 1/mm.
    pub fn b1(&self) -> &[f64; 4] {
        &self.b1
    }

    /// B2I = ∂NI/∂ŷ at the centre, in 1/mm.
    pub fn b2(&self) -> &[f64; 4] {
        &self.b2
    }

    /// τI, the hourglass shape vector, orthogonal to the linear fields:
    /// τI x̂I = τI ŷI = ΣI τI = 0.
    pub fn tau(&self) -> &[f64; 4] {
        &self.tau
    }

    /// BB = ΣI (B1I² + B2I²), in 1/mm².
    pub fn bb(&self) -> f64 {
        dot4(&self.b1, &self.b1) + dot4(&self.b2, &self.b2)
    }

    /// The corner Jacobians JI = ((xI+1 − xI) × (xI−1 − xI)) · ê3, I cyclic, in mm²
    /// (shell.md, "Element validity"). All four are positive for a convex element numbered
    /// counterclockwise about ê3; a corner Jacobian <= 0 means the element is inverted or not
    /// convex. Computed from x̂ and ŷ: the components along ê3 do not enter the ê3 component of
    /// a cross product.
    pub fn corner_jacobians(&self) -> [f64; 4] {
        std::array::from_fn(|i| {
            let (next, previous) = ((i + 1) % 4, (i + 3) % 4);
            let (ax, ay) = (
                self.x_hat[next] - self.x_hat[i],
                self.y_hat[next] - self.y_hat[i],
            );
            let (bx, by) = (
                self.x_hat[previous] - self.x_hat[i],
                self.y_hat[previous] - self.y_hat[i],
            );
            ax * by - ay * bx
        })
    }

    /// â = Eᵀa: the components of the global vector `a` in the element frame.
    pub fn to_local(&self, a: &Vec3) -> Vec3 {
        Vec3::new(self.e1.dot(a), self.e2.dot(a), self.e3.dot(a))
    }

    /// a = E â: the global components of the element-frame vector `a_hat`.
    pub fn to_global(&self, a_hat: &Vec3) -> Vec3 {
        self.e1 * a_hat.x + self.e2 * a_hat.y + self.e3 * a_hat.z
    }
}

/// Ls = A / max(L1, L2, L3, L4), the characteristic length of the time step (shell.md, "Time
/// step"), in mm: A = |r31 × r42|/2 at `x` and LI = |xI+1 − xI| the 3-D edge lengths. On a
/// warped element, edges projected onto the element plane would give another Ls.
///
/// A degenerate element gives 0, or NaN when all its edges have zero length or a coordinate
/// is not finite.
pub fn characteristic_length(x: &[Vec3; 4]) -> f64 {
    let longest = (0..4)
        .map(|i| (x[(i + 1) % 4] - x[i]).norm())
        .fold(0.0, f64::max);
    diagonal_area(x) / longest
}
