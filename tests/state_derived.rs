//! Replay and thermodynamic identities for derived state properties.
mod common;

use common::{fluid_data, index};
use core::str::FromStr;
use ricemath_helmholtz::{Error, Float, state::state_derived};

fn one<T: Float>(a: &[T]) -> Result<T, Error> {
    let f = fluid_data::<T>(a[0].to_f64());
    let fl = f.fluid();
    let values = state_derived(&fl, a[1], a[2])?.to_array();
    Ok(values[index(a[3].to_f64())])
}

fn replay_file<T: Float>(text: &str) -> (usize, usize) {
    let mut rows = 0;
    let mut errors = 0;
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), 15);
        if fields[0] != "state_derived" {
            continue;
        }
        rows += 1;
        let args: Vec<T> = fields[1..8]
            .iter()
            .filter(|&&field| field != "-")
            .map(|field| T::from_f64(f64::from_str(field).unwrap()))
            .collect();
        let got = one(&args).map(Float::to_f64);
        if fields[8] != "-" {
            errors += 1;
            match (fields[8], got) {
                ("NoValue", Err(Error::NoValue { .. })) => {}
                (want, Err(Error::InvalidInput { name, .. }))
                    if want == format!("InvalidInput:{name}") => {}
                other => panic!("{line}: unexpected result {other:?}"),
            }
            continue;
        }
        let y = got.unwrap();
        let o = f64::from_str(fields[9]).unwrap();
        let scale = f64::from_str(fields[10]).unwrap();
        let k = f64::from_str(fields[11]).unwrap();
        assert!((y - o).abs() <= k * T::EPSILON.to_f64() * scale, "{line}");
        if fields[12] != "-" {
            let x = f64::from_str(fields[12]).unwrap();
            assert!((y - x).abs() <= k * T::EPSILON.to_f64() * scale + (x - o).abs());
        }
    }
    assert!(rows > 0);
    (rows, errors)
}

#[test]
fn replay_f64() {
    assert!(
        common::replay::<f64, _>("state", |a| {
            let f = fluid_data::<f64>(a[0].to_f64());
            Ok(
                ricemath_helmholtz::state::state(&f.fluid(), a[1], a[2])?.to_array()
                    [index(a[3].to_f64())],
            )
        })
        .counts()
        .0 > 0
    );
    assert_eq!(
        replay_file::<f64>(include_str!("data/state_derived.tsv")).1,
        3
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        replay_file::<f32>(include_str!("data/state_derived_f32.tsv")).1,
        3
    );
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
