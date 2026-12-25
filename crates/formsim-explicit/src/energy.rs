//! The energies of a run and their balance (explicit.md, "Energies").

/// The energies of a run at one time, in N·mm (explicit.md, "Energies"). The solver sums the
/// work terms over the steps by the trapezoidal rule; these are the reported values.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Energies {
    /// Ekin = ½ Σ (m|v|² + I|ω|²), with the whole-step velocities.
    pub kinetic: f64,
    /// Eint = Wint − Ehg, elastic and plastic.
    pub internal: f64,
    /// Ehg, the work of the hourglass resultants.
    pub hourglass: f64,
    /// Ec = Wtool − Wc, the energy held in the penalty springs.
    pub contact: f64,
    /// Wtool, the work of all tools on the blank.
    pub tool_work: f64,
    /// Wext, the work of other external loads: none in M1, so 0.
    pub external_work: f64,
    /// Ekin(0), the kinetic energy at the start.
    pub initial_kinetic: f64,
}

impl Energies {
    /// Ebal = Ekin + Eint + Ehg + Ec − (Ekin(0) + Wtool + Wext), zero up to the scheme's error.
    pub fn balance(&self) -> f64 {
        self.kinetic + self.internal + self.hourglass + self.contact
            - (self.initial_kinetic + self.tool_work + self.external_work)
    }

    /// The balance error |Ebal| / max(Ekin, Eint + Ehg, Wtool), defined as 0 while the
    /// denominator is 0.
    pub fn balance_error(&self) -> f64 {
        let scale = self
            .kinetic
            .max(self.internal + self.hourglass)
            .max(self.tool_work);
        if scale > 0.0 {
            self.balance().abs() / scale
        } else {
            0.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_balance_follows_explicit_md() {
        let e = Energies {
            kinetic: 3.0,
            internal: 5.0,
            hourglass: 0.5,
            contact: 0.25,
            tool_work: 8.0,
            external_work: 0.0,
            initial_kinetic: 1.0,
        };
        // 3 + 5 + 0.5 + 0.25 − (1 + 8 + 0) = −0.25, over max(3, 5.5, 8) = 8.
        assert_eq!(e.balance(), -0.25);
        assert_eq!(e.balance_error(), 0.25 / 8.0);
    }

    #[test]
    fn the_balance_error_is_zero_while_the_denominator_is() {
        assert_eq!(Energies::default().balance_error(), 0.0);
        let e = Energies {
            contact: 1e-3,
            ..Energies::default()
        };
        assert_eq!(e.balance(), 1e-3);
        assert_eq!(e.balance_error(), 0.0);
    }
}
