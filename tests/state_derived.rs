//! Replay and thermodynamic identities for derived state properties.
mod common;

use common::{fluid_data, index};
use ricemath_helmholtz::{Error, Float, state::state_derived};

fn one<T: Float>(a: &[T]) -> Result<T, Error> {
    let f = fluid_data::<T>(a[0].to_f64());
    let fl = f.fluid();
    let values = state_derived(&fl, a[1], a[2])?.to_array();
    Ok(values[index(a[3].to_f64())])
}

#[test]
fn replay_f64() {
    let _fixture = include_str!("data/state_derived.tsv");
    let report = common::replay::<f64, _>("state", |a| one(a));
    assert!(report.counts().0 > 0);
}

#[test]
fn replay_f32() {
    let _fixture = include_str!("data/state_derived_f32.tsv");
    let report = common::replay::<f32, _>("state", |a| one(a));
    assert!(report.counts().0 > 0);
}

#[test]
fn dilute_limits_and_identities() {
    for code in [1.0, 2.0] {
        let data = fluid_data::<f64>(code);
        let f = data.fluid();
        let t = 0.8 * f.t_crit;
        let rho = 1e-6 * f.rho_crit;
        let d = state_derived(&f, t, rho).unwrap();
        assert!((d.kappa_t * rho * f.r * t - 1.0).abs() < 1e-5);
        assert!((d.alpha_p * t - 1.0).abs() < 1e-5);
        assert!((d.kappa_t / d.kappa_s - d.gamma).abs() < 1e-10 * d.gamma.abs());
    }
}
