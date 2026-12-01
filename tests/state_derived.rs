//! Replay and thermodynamic identities for derived state properties.
mod common;

use common::fluid_data;
use ricemath_helmholtz::{Error, Float, state::state_derived};
use core::str::FromStr;

fn one<T: Float>(a: &[T]) -> Result<T, Error> {
    let f = fluid_data::<T>(a[0].to_f64());
    let fl = f.fluid();
    let values = state_derived(&fl, a[1], a[2])?.to_array();
    let index = usize::try_from(a[3].to_f64() as u8).unwrap();
    Ok(values[index])
}

fn replay_file<T: Float>(name: &str) -> (usize, usize, usize) {
    let text: &str = if T::MANTISSA_DIGITS == 53 {
        include_str!("data/state_derived.tsv")
    } else {
        include_str!("data/state_derived_f32.tsv")
    };
    let mut rows = 0;
    let mut errors = 0;
    let mut xs = 0;
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 15, "bad fixture row: {line}");
        if f[0] != name {
            continue;
        }
        rows += 1;
        let args: Vec<T> = f[1..8]
            .iter()
            .filter(|&&v| v != "-")
            .map(|v| T::from_f64(f64::from_str(v).unwrap()))
            .collect();
        let got = one(&args).map(Float::to_f64);
        if f[8] != "-" {
            errors += 1;
            assert!(matches!(
                got,
                Err(Error::NoValue { .. } | Error::NoConvergence { .. })
            ));
            continue;
        }
        let y = got.unwrap();
        let o = f64::from_str(f[9]).unwrap();
        let scale = f64::from_str(f[10]).unwrap();
        let k = f64::from_str(f[11]).unwrap();
        let eps = T::EPSILON.to_f64();
        assert!((y - o).abs() <= k * eps * scale, "{line}: got {y:e}");
        if f[12] != "-" {
            xs += 1;
            let x = f64::from_str(f[12]).unwrap();
            assert!(
                (y - x).abs() <= k * eps * scale + (x - o).abs(),
                "route X: {line}"
            );
        }
    }
    assert!(rows > 0, "no rows for {name}");
    assert!(errors > 0, "no error rows for {name}");
    (rows, errors, xs)
}

#[test]
fn replay_f64() {
    let counts = replay_file::<f64>("state_derived");
    let report = common::replay::<f64, _>("state_derived", one);
    assert!(report.counts().0 > 0);
    assert!(counts.0 > 0);
}

#[test]
fn replay_f32() {
    let counts = replay_file::<f32>("state_derived");
    let report = common::replay::<f32, _>("state_derived", one);
    assert!(report.counts().0 > 0);
    assert!(counts.0 > 0);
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
