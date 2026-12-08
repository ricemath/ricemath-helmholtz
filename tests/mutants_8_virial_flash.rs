//! Boundary behaviour behind the equivalence entries in `docs/mutants/8-virial-flash.md`:
//! a zero residual at an interval end returns that end before any sign comparison.

use ricemath_helmholtz::virial::{boyle_temperature, joule_thomson_inversion_zero_density};
use ricemath_helmholtz::{Fluid, Ideal, PowerTerm, Residual};

/// Made-up fluid `alphar = delta (1 - tau)`, so `B = 1 - 1/t`. `B` is zero at `t = 1`
/// and `t B' - B = 2/t - 1` is zero at `t = 2`, both without rounding.
const TERMS: [PowerTerm<f64>; 2] = [
    PowerTerm {
        n: 1.0,
        d: 1,
        t: 0.0,
        l: 0,
        gamma: 0.0,
    },
    PowerTerm {
        n: -1.0,
        d: 1,
        t: 1.0,
        l: 0,
        gamma: 0.0,
    },
];

fn fluid() -> Fluid<'static, f64> {
    Fluid {
        t_red: 1.0,
        rho_red: 1.0,
        r: 1.0,
        molar_mass: 1.0,
        t_crit: 1.0,
        p_crit: 1.0,
        rho_crit: 1.0,
        rho_max: 4.0,
        ideal: Ideal {
            a1: 0.0,
            a2: 0.0,
            c: 1.5,
            power: &[],
            planck: &[],
        },
        residual: Residual {
            power: &TERMS,
            gauss: &[],
            nonanalytic: &[],
        },
    }
}

/// Given `B` zero at one end, when the Boyle temperature is sought, then that end is returned.
#[test]
fn boyle_temperature_returns_a_zero_end() {
    let f = fluid();
    for (lo, hi) in [(1.0, 4.0), (0.5, 1.0)] {
        assert_eq!(
            boyle_temperature(&f, lo, hi).map(f64::to_bits),
            Ok(1.0_f64.to_bits())
        );
    }
}

/// Given the inversion numerator zero at one end, when it is sought, then that end is returned.
#[test]
fn inversion_temperature_returns_a_zero_end() {
    let f = fluid();
    for (lo, hi) in [(2.0, 8.0), (0.5, 2.0)] {
        assert_eq!(
            joule_thomson_inversion_zero_density(&f, lo, hi).map(f64::to_bits),
            Ok(2.0_f64.to_bits())
        );
    }
}
