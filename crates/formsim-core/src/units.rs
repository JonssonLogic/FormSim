//! FormSim's unit system (ADR-0005): mm, tonne, s, N, MPa.
//!
//! The set is consistent: 1 N = 1 t·mm/s², 1 MPa = 1 N/mm², density is in t/mm³ and energy
//! in N·mm (= mJ). The functions below convert values from outside FormSim into these units
//! at the boundary ([`m_to_mm`], [`density_kg_m3_to_t_mm3`]), and values shown to the user
//! out of them ([`tonne_to_gram`], for added mass).

/// Millimetres per metre.
pub const MM_PER_M: f64 = 1.0e3;

/// N·mm per joule: 1 J = 1 N·m = 10³ N·mm.
pub const N_MM_PER_J: f64 = 1.0e3;

/// Grams per tonne. Added mass is shown in grams (ADR-0005).
pub const GRAMS_PER_TONNE: f64 = 1.0e6;

/// kg/m³ per t/mm³: 1 t/mm³ = 10³ kg / 10⁻⁹ m³ = 10¹² kg/m³.
const KG_M3_PER_T_MM3: f64 = 1.0e12;

/// m to mm: 1 → 1000.
pub fn m_to_mm(length_m: f64) -> f64 {
    length_m * MM_PER_M
}

/// kg/m³ to t/mm³: 7850 → 7.85e-9.
pub fn density_kg_m3_to_t_mm3(density: f64) -> f64 {
    // Dividing by 10¹², which is exact in f64, rounds once; multiplying by 10⁻¹², which is
    // not, would round twice.
    density / KG_M3_PER_T_MM3
}

/// Tonnes to grams: 2.5e-6 → 2.5.
pub fn tonne_to_gram(mass_t: f64) -> f64 {
    mass_t * GRAMS_PER_TONNE
}
