//! The lumped mass, the rotary inertia and the element time step (shell.md, "Mass and rotary
//! inertia" and "Time step").

use formsim_core::id::NodeId;
use formsim_core::math::Vec3;
use formsim_material::Elastic;
use rayon::prelude::*;

use crate::characteristic_length;
use crate::geometry::diagonal_area;

/// The mass and the rotary inertia of one element (shell.md, "Mass and rotary inertia").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ElementMass {
    /// me = ρ t0 A0, in t.
    pub mass: f64,
    /// αe = max(t0²/12, A0/8), in mm²: the fibre's t0²/12, raised to A0/8 so that the mode in
    /// which the nodes rotate together against the transverse shear stays below the membrane
    /// frequency.
    pub alpha: f64,
    /// Ie = αe me, in t·mm².
    pub inertia: f64,
}

/// The mass and the rotary inertia of the element with the initial nodes `x0` (mm), the
/// density `density` (t/mm³) and the initial thickness `t0` (mm), from the initial area
/// A0 = |r31 × r42|/2. They do not change during the run; mass scaling (FS-232) adds to them.
///
/// The density and t0 must be finite and positive; they are not checked.
pub fn element_mass(x0: &[Vec3; 4], density: f64, t0: f64) -> ElementMass {
    let area = diagonal_area(x0);
    let mass = density * t0 * area;
    let alpha = (t0 * t0 / 12.0).max(area / 8.0);
    ElementMass {
        mass,
        alpha,
        inertia: alpha * mass,
    }
}

/// The lumped nodal masses (t) and rotary inertias (t·mm²) of a mesh: each element gives a
/// quarter of its [`element_mass`] to each of its nodes, from the initial nodes `nodes`, the
/// density `density` (t/mm³) and the initial thickness `t0` (mm). A node's rotary inertia is
/// a scalar, the same about every axis.
///
/// Each node adds its quarters in the order of the elements, starting from +0.0, as
/// `formsim_core::par::gather` would. A node that no element names gets 0.
///
/// The density and t0 must be finite and positive; they are not checked.
///
/// # Panics
///
/// If an element names a node that is not below `nodes.len()`.
pub fn lumped_mass(
    nodes: &[Vec3],
    elements: &[[NodeId; 4]],
    density: f64,
    t0: f64,
) -> (Vec<f64>, Vec<f64>) {
    let mut mass = vec![0.0; nodes.len()];
    let mut inertia = vec![0.0; nodes.len()];
    for element in elements {
        let m = element_mass(&element.map(|n| nodes[n.index()]), density, t0);
        let (quarter_mass, quarter_inertia) = (0.25 * m.mass, 0.25 * m.inertia);
        for node in element {
            mass[node.index()] += quarter_mass;
            inertia[node.index()] += quarter_inertia;
        }
    }
    (mass, inertia)
}

/// The plane-stress wave speed c = √(E / (ρ (1 − ν²))) in mm/s, with E in MPa and the density
/// in t/mm³. Plasticity does not change it.
///
/// The density must be finite and positive; it is not checked (0 gives an infinite c, and a
/// negative density NaN).
pub fn wave_speed(elastic: &Elastic, density: f64) -> f64 {
    let nu = elastic.poisson_ratio();
    (elastic.youngs_modulus() / (density * (1.0 - nu * nu))).sqrt()
}

/// Each element's time step Δte = Ls / c at the nodes `nodes`, written to `out`, in s
/// (shell.md, "Time step"): Ls from [`characteristic_length`] and c from [`wave_speed`].
///
/// The time loop calls it at x0 for the first step, and the mesh preview for its display;
/// [`step`](crate::step) computes the same values at x_{n+1}, bit for bit. Runs in parallel
/// over elements; each element writes only its own entry, so the result does not depend on
/// the number of threads.
///
/// Neither the density nor the elements are checked. The density must be finite and
/// positive, and a degenerate element gives a Δte of 0 or NaN ([`characteristic_length`]),
/// which the caller must reject before it takes the smallest Δte: `f64::min` drops a NaN.
///
/// # Panics
///
/// Before the loop, if `out` and `elements` differ in length or an element names a node that
/// is not below `nodes.len()`.
pub fn time_steps(
    nodes: &[Vec3],
    elements: &[[NodeId; 4]],
    elastic: &Elastic,
    density: f64,
    out: &mut [f64],
) {
    assert_eq!(
        out.len(),
        elements.len(),
        "time_steps: an output of {} for {} elements",
        out.len(),
        elements.len()
    );
    crate::pass::check_nodes(elements, nodes.len());
    let c = wave_speed(elastic, density);
    out.par_iter_mut()
        .zip(elements.par_iter())
        .for_each(|(dt, element)| {
            *dt = characteristic_length(&element.map(|n| nodes[n.index()])) / c;
        });
}
