//! State replay and thermodynamic identities for the two made-up fixture fluids.
mod common;

use common::{fluid_data, index};
use ricemath_helmholtz::{Error, Float, state::state};

fn one<T: Float>(a: &[T]) -> Result<T, Error> {
    let f = fluid_data::<T>(a[0].to_f64());
    let fl = f.fluid();
    Ok(state(&fl, a[1], a[2])?.to_array()[index(a[3].to_f64())])
}

#[test]
fn replay_f64() {
    assert_eq!(
        common::replay::<f64, _>("state", one).counts(),
        (940, 17, 923)
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        common::replay::<f32, _>("state", one).counts(),
        (940, 17, 923)
    );
}

/// Given stable states in three regions, energy identities and heat capacity order hold.
#[test]
fn energy_identities_and_heat_capacities() {
    for code in [1.0, 2.0] {
        let data = fluid_data::<f64>(code);
        let f = data.fluid();
        for (tr, rr) in [(0.8, 0.02), (0.8, 2.0), (1.5, 1.0)] {
            let (t, rho) = (tr * f.t_crit, rr * f.rho_crit);
            let s = state(&f, t, rho).unwrap();
            let bound = 64.0 * f64::EPSILON;
            assert!(
                (s.h - (s.u + s.p / rho)).abs()
                    <= bound * s.h.abs().max(s.u.abs()).max((s.p / rho).abs())
            );
            assert!(
                (s.g - (s.h - t * s.s)).abs()
                    <= bound * s.g.abs().max(s.h.abs()).max((t * s.s).abs())
            );
            assert!(s.cp >= s.cv);
        }
    }
}

/// Given stable states, central pressure differences agree with both analytic derivatives.
#[test]
fn pressure_derivatives_agree_with_differences() {
    for code in [1.0, 2.0] {
        let data = fluid_data::<f64>(code);
        let f = data.fluid();
        for (tr, rr) in [(0.8, 0.02), (0.8, 2.0), (1.5, 1.0)] {
            let (t, rho) = (tr * f.t_crit, rr * f.rho_crit);
            let s = state(&f, t, rho).unwrap();
            let (dr, dt) = (1e-6 * rho, 1e-6 * t);
            let pr = (state(&f, t, rho + dr).unwrap().p - state(&f, t, rho - dr).unwrap().p)
                / (2.0 * dr);
            let pt = (state(&f, t + dt, rho).unwrap().p - state(&f, t - dt, rho).unwrap().p)
                / (2.0 * dt);
            assert!((pr - s.dp_drho).abs() <= 1e-6 * s.dp_drho.abs());
            assert!((pt - s.dp_dt).abs() <= 1e-6 * s.dp_dt.abs());
        }
    }
}

/// Given dilute states, fugacity and compressibility approach the ideal gas limits.
#[test]
fn dilute_gas_limits() {
    for code in [1.0, 2.0] {
        let data = fluid_data::<f64>(code);
        let f = data.fluid();
        for tr in [0.8, 1.0, 1.5] {
            let s = state(&f, tr * f.t_crit, 1e-4 * f.rho_crit).unwrap();
            assert!(s.ln_phi.abs() < 1e-3);
            assert!((s.z - 1.0).abs() < 1e-3);
        }
    }
}

/// Given invalid inputs or an unstable state, return the specified error in input order.
#[test]
fn input_checks_and_instability() {
    let data = fluid_data::<f64>(1.0);
    let f = data.fluid();
    assert!(matches!(
        state(&f, 0.8 * f.t_crit, f.rho_crit),
        Err(Error::NoValue { .. })
    ));
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            state(&f, bad, 0.0),
            Err(Error::InvalidInput { name: "t", .. })
        ));
        assert!(matches!(
            state(&f, f.t_crit, bad),
            Err(Error::InvalidInput { name: "rho", .. })
        ));
    }
    let mut bad = f;
    bad.r = 0.0;
    assert!(matches!(
        state(&bad, 0.0, 0.0),
        Err(Error::InvalidInput { name: "r", .. })
    ));
}
