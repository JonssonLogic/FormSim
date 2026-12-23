//! Derived variables that need only the results (ADR-0005, R-RES-03): thinning and thickness
//! strain per element, element areas, and the area-weighted mean of element values at the
//! nodes, for fringe plots.
//!
//! The functions take the slices that [`Results`](crate::Results) views in its memory map, so
//! nothing is copied on the way in. They compute in f64 and store f32, as the results are
//! stored (ADR-0005). Each panics if its slices do not fit together. A state and its own mesh,
//! [`StateView::mesh`](crate::StateView::mesh), always fit: in a file of several mesh epochs,
//! [`Results::mesh`](crate::Results::mesh) is the first epoch's mesh, which fits only the
//! states of that epoch.

/// The thinning (t0 − t)/t0 of each element: positive where the sheet got thinner, negative
/// where it got thicker (ADR-0005).
///
/// `t0` is the mesh's initial thickness and `t` a state's thickness, one per element.
///
/// # Panics
///
/// If `t0`, `t` and `out` do not have the same length.
pub fn thinning(t0: &[f32], t: &[f32], out: &mut [f32]) {
    check_thicknesses("thinning", t0, t, out);
    for ((out, &t0), &t) in out.iter_mut().zip(t0).zip(t) {
        let (t0, t) = (f64::from(t0), f64::from(t));
        *out = ((t0 - t) / t0) as f32;
    }
}

/// The thickness strain ε3 = ln(t/t0) of each element: negative where the sheet got thinner
/// (ADR-0005).
///
/// `t0` is the mesh's initial thickness and `t` a state's thickness, one per element.
///
/// # Panics
///
/// If `t0`, `t` and `out` do not have the same length.
pub fn thickness_strain(t0: &[f32], t: &[f32], out: &mut [f32]) {
    check_thicknesses("thickness_strain", t0, t, out);
    for ((out, &t0), &t) in out.iter_mut().zip(t0).zip(t) {
        *out = (f64::from(t) / f64::from(t0)).ln() as f32;
    }
}

fn check_thicknesses(function: &str, t0: &[f32], t: &[f32], out: &[f32]) {
    assert!(
        t0.len() == t.len() && t.len() == out.len(),
        "{function} needs as many initial thicknesses as thicknesses and outputs, one per \
         element, but has {} initial thicknesses, {} thicknesses and {} outputs",
        t0.len(),
        t.len(),
        out.len()
    );
}

/// Each element's area |(x3 − x1) × (x4 − x2)|/2, from the nodes' coordinates of a state (or
/// of the mesh): half the length of the cross product of the diagonals, which is exact for a
/// flat quadrilateral, and for a triangle stored as a quadrilateral with its last node
/// repeated.
///
/// # Panics
///
/// If `out` does not have one entry per element, or an element refers to a node that `nodes`
/// does not have.
pub fn element_areas(nodes: &[[f32; 3]], elements: &[[u32; 4]], out: &mut [f32]) {
    assert!(
        elements.len() == out.len(),
        "element_areas needs one output per element, but has {} elements and {} outputs",
        elements.len(),
        out.len()
    );
    for (e, (out, element)) in out.iter_mut().zip(elements).enumerate() {
        let x = element.map(|node| match nodes.get(node as usize) {
            Some(x) => x.map(f64::from),
            None => panic!(
                "element {e} refers to node {node}, but there are {} nodes",
                nodes.len()
            ),
        });
        let d1 = [x[2][0] - x[0][0], x[2][1] - x[0][1], x[2][2] - x[0][2]];
        let d2 = [x[3][0] - x[1][0], x[3][1] - x[1][1], x[3][2] - x[1][2]];
        let normal = [
            d1[1] * d2[2] - d1[2] * d2[1],
            d1[2] * d2[0] - d1[0] * d2[2],
            d1[0] * d2[1] - d1[1] * d2[0],
        ];
        let length = normal.iter().map(|c| c * c).sum::<f64>().sqrt();
        *out = (0.5 * length) as f32;
    }
}

/// The area-weighted mean of the adjacent elements' values at each node: for node n,
/// Σ A_e v_e / Σ A_e over the elements e that name n. An element that names a node twice (a
/// triangle stored as a quadrilateral) counts once. A node that no element names, or whose
/// elements have no area in all, gets NaN.
///
/// `elements` are the mesh's elements as stored, `areas` their areas (from
/// [`element_areas`]), `values` one value per element, and `out` one entry per node.
///
/// # Panics
///
/// If `areas` or `values` does not have one entry per element, or an element refers to a node
/// beyond the end of `out`.
pub fn nodal_mean(elements: &[[u32; 4]], areas: &[f32], values: &[f32], out: &mut [f32]) {
    assert!(
        areas.len() == elements.len() && values.len() == elements.len(),
        "nodal_mean needs one area and one value per element, but has {} elements, {} areas \
         and {} values",
        elements.len(),
        areas.len(),
        values.len()
    );
    // Per node: Σ A_e v_e and Σ A_e.
    let mut sums = vec![[0.0_f64; 2]; out.len()];
    for (e, ((element, &area), &value)) in elements.iter().zip(areas).zip(values).enumerate() {
        let (area, value) = (f64::from(area), f64::from(value));
        for (k, &node) in element.iter().enumerate() {
            if element[..k].contains(&node) {
                continue;
            }
            let Some(sum) = sums.get_mut(node as usize) else {
                panic!(
                    "element {e} refers to node {node}, but there are {} outputs, one per node",
                    out.len()
                );
            };
            sum[0] += area * value;
            sum[1] += area;
        }
    }
    for (out, [weighted, area]) in out.iter_mut().zip(sums) {
        *out = (weighted / area) as f32;
    }
}
