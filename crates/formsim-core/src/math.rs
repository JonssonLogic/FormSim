//! Shared math types with FormSim's Voigt and shear conventions (ADR-0005).
//!
//! In-plane vectors are in Voigt order (11, 22, 12). A stress carries the tensor component
//! σ12; a strain carries the engineering shear γ12 = 2·ε12. With this pairing the Voigt dot
//! product is the work per unit volume ([`Stress2::work`]). Rotations and principal values
//! work on the tensor, so a strain uses γ12/2 in them and a stress σ12. For matrix forms,
//! [`Stress2::to_voigt`] and [`Strain2::to_voigt`] give the components as a [`Vec3`], with the
//! shear as stored.

/// A 2-vector of f64.
pub type Vec2 = nalgebra::Vector2<f64>;
/// A 3-vector of f64.
pub type Vec3 = nalgebra::Vector3<f64>;
/// A 2×2 matrix of f64.
pub type Mat2 = nalgebra::Matrix2<f64>;
/// A 3×3 matrix of f64.
pub type Mat3 = nalgebra::Matrix3<f64>;

/// In-plane stress in Voigt order (11, 22, 12); s12 is the tensor component σ12.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Stress2 {
    /// σ11.
    pub s11: f64,
    /// σ22.
    pub s22: f64,
    /// σ12, the tensor component.
    pub s12: f64,
}

/// In-plane strain in Voigt order (11, 22, 12); g12 is the engineering shear γ12 = 2·ε12.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Strain2 {
    /// ε11.
    pub e11: f64,
    /// ε22.
    pub e22: f64,
    /// γ12 = 2·ε12, the engineering shear.
    pub g12: f64,
}

/// The components (a', b', x') of the symmetric tensor [[a, x], [x, b]] in the frame whose
/// axis 1 lies at `theta` counterclockwise from the current axis 1: Rᵀ·T·R, where the columns
/// of R are the new axes (c, s) and (−s, c), with c = cos θ and s = sin θ:
///
/// ```text
/// a' = c²·a + s²·b + 2cs·x
/// b' = s²·a + c²·b − 2cs·x
/// x' = cs·(b − a) + (c² − s²)·x
/// ```
///
/// At θ = 0 the result is the input exactly.
fn rotate_symmetric(a: f64, b: f64, x: f64, theta: f64) -> (f64, f64, f64) {
    let (s, c) = theta.sin_cos();
    let (cc, ss, cs) = (c * c, s * s, c * s);
    (
        cc * a + ss * b + 2.0 * cs * x,
        ss * a + cc * b - 2.0 * cs * x,
        cs * (b - a) + (cc - ss) * x,
    )
}

/// The eigenvalues (major, minor) of the symmetric tensor [[a, x], [x, b]]: the centre of
/// Mohr's circle, (a + b)/2, plus and minus its radius, sqrt(((a − b)/2)² + x²). The radius is
/// never negative, so major >= minor.
fn principal_symmetric(a: f64, b: f64, x: f64) -> (f64, f64) {
    let centre = 0.5 * (a + b);
    let half_difference = 0.5 * (a - b);
    let radius = (half_difference * half_difference + x * x).sqrt();
    (centre + radius, centre - radius)
}

impl Stress2 {
    /// From a 2×2 tensor; s12 is the mean of t[(0, 1)] and t[(1, 0)].
    pub fn from_tensor(t: &Mat2) -> Self {
        Self {
            s11: t[(0, 0)],
            s22: t[(1, 1)],
            s12: 0.5 * (t[(0, 1)] + t[(1, 0)]),
        }
    }

    /// The symmetric 2×2 tensor [[σ11, σ12], [σ12, σ22]].
    pub fn to_tensor(&self) -> Mat2 {
        Mat2::new(self.s11, self.s12, self.s12, self.s22)
    }

    /// (σ11, σ22, σ12): the tensor shear, as stored.
    ///
    /// The Voigt vector for matrix forms. With a strain's vector from [`Strain2::to_voigt`],
    /// the dot product is the work ([`work`](Self::work)), and a matrix in ADR-0005's pairing,
    /// such as the plane-stress elastic matrix E/(1−ν²)·[[1, ν, 0], [ν, 1, 0], [0, 0, (1−ν)/2]],
    /// maps the strain's vector to the stress's.
    pub fn to_voigt(&self) -> Vec3 {
        Vec3::new(self.s11, self.s22, self.s12)
    }

    /// From the Voigt vector (σ11, σ22, σ12); the third component is the tensor shear σ12.
    pub fn from_voigt(v: &Vec3) -> Self {
        Self {
            s11: v[0],
            s22: v[1],
            s12: v[2],
        }
    }

    /// Components in the frame whose axis 1 lies at `theta` (radians, counterclockwise
    /// about the shell normal) from the current axis 1.
    ///
    /// Uniaxial stress (1, 0, 0) at θ = 45° is (0.5, 0.5, −0.5).
    pub fn rotated(&self, theta: f64) -> Self {
        let (s11, s22, s12) = rotate_symmetric(self.s11, self.s22, self.s12, theta);
        Self { s11, s22, s12 }
    }

    /// Principal values (major, minor), major >= minor.
    pub fn principal(&self) -> (f64, f64) {
        principal_symmetric(self.s11, self.s22, self.s12)
    }

    /// sqrt(s11² − s11·s22 + s22² + 3·s12²).
    ///
    /// The von Mises equivalent stress of a plane stress state.
    pub fn von_mises(&self) -> f64 {
        let Self { s11, s22, s12 } = *self;
        (s11 * s11 - s11 * s22 + s22 * s22 + 3.0 * s12 * s12).sqrt()
    }

    /// Work per unit volume: s11·e11 + s22·e22 + s12·g12.
    ///
    /// With the engineering shear g12 this is the double contraction σ:ε of the tensors.
    pub fn work(&self, strain: &Strain2) -> f64 {
        self.s11 * strain.e11 + self.s22 * strain.e22 + self.s12 * strain.g12
    }
}

impl Strain2 {
    /// From a 2×2 tensor; g12 is twice the mean of t[(0, 1)] and t[(1, 0)].
    pub fn from_tensor(t: &Mat2) -> Self {
        Self {
            e11: t[(0, 0)],
            e22: t[(1, 1)],
            g12: t[(0, 1)] + t[(1, 0)],
        }
    }

    /// The symmetric 2×2 tensor [[ε11, γ12/2], [γ12/2, ε22]].
    pub fn to_tensor(&self) -> Mat2 {
        let e12 = 0.5 * self.g12;
        Mat2::new(self.e11, e12, e12, self.e22)
    }

    /// (ε11, ε22, γ12): the engineering shear, as stored, never halved.
    ///
    /// The Voigt vector for matrix forms, paired with [`Stress2::to_voigt`]. Halving γ12 here
    /// would hide the factor of 2 that the two types keep in sight (ADR-0005); the tensor shear
    /// ε12 = γ12/2 is in [`to_tensor`](Self::to_tensor).
    pub fn to_voigt(&self) -> Vec3 {
        Vec3::new(self.e11, self.e22, self.g12)
    }

    /// From the Voigt vector (ε11, ε22, γ12); the third component is the engineering shear
    /// γ12, taken as it is.
    pub fn from_voigt(v: &Vec3) -> Self {
        Self {
            e11: v[0],
            e22: v[1],
            g12: v[2],
        }
    }

    /// Components in the frame whose axis 1 lies at `theta` (radians, counterclockwise
    /// about the shell normal) from the current axis 1. The tensor rotates, so the shear
    /// enters as γ12/2.
    ///
    /// Uniaxial strain (1, 0, 0) at θ = 45° is (0.5, 0.5, −1).
    pub fn rotated(&self, theta: f64) -> Self {
        let (e11, e22, e12) = rotate_symmetric(self.e11, self.e22, 0.5 * self.g12, theta);
        Self {
            e11,
            e22,
            g12: 2.0 * e12,
        }
    }

    /// Principal values (major, minor), major >= minor, of the tensor: the shear enters as
    /// γ12/2. Pure shear (0, 0, 0.2) gives (0.1, −0.1).
    pub fn principal(&self) -> (f64, f64) {
        principal_symmetric(self.e11, self.e22, 0.5 * self.g12)
    }
}
