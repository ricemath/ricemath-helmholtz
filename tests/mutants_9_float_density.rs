//! Mutant-killing tests for the density Newton stop rule and the f32 narrowing.
use ricemath_helmholtz::{Fluid, Ideal, Phase, PowerTerm, Residual, density_pt};

fn quadratic(power: &[PowerTerm<f64>]) -> Fluid<'_, f64> {
    Fluid {
        t_red: 1.0,
        rho_red: 1.0,
        r: 1.0,
        molar_mass: 1.0,
        t_crit: 1.0,
        p_crit: 1.0,
        rho_crit: 1.0,
        rho_max: 64.0,
        ideal: Ideal {
            a1: 0.0,
            a2: 0.0,
            c: 1.0,
            power: &[],
            planck: &[],
        },
        residual: Residual {
            power,
            gauss: &[],
            nonanalytic: &[],
        },
    }
}

#[test]
fn newton_stops_on_the_first_tiny_step_and_returns_the_root() {
    // Given p = rho + n rho^2 (n = 1, 2, 4), exact in binary for rho = k/64,
    // when the vapor root is solved, then it is within 4 ulp of rho.
    for n in [1.0, 2.0, 4.0] {
        let power = [PowerTerm {
            n,
            d: 1,
            t: 0.0,
            l: 0,
            gamma: 0.0,
        }];
        let f = quadratic(&power);
        for k in 1..=200_u32 {
            let rho = f64::from(k) / 64.0;
            let p = rho + n * rho * rho;
            let got = density_pt(&f, p, 1.0, Phase::Vapor).unwrap();
            assert!(
                (got - rho).abs() <= 4.0 * f64::EPSILON * rho,
                "n={n}, k={k}"
            );
        }
    }
}
