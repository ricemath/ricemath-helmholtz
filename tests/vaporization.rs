//! Replay vaporization fixture rows and check the Clapeyron identities.
mod common;

use common::{fluid_data, index};
use ricemath_helmholtz::saturation::vaporization;
use ricemath_helmholtz::{Error, Float};

fn replay<T: Float>(text: &str) -> (usize, usize) {
    let mut rows = 0;
    let mut errors = 0;
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let fields: Vec<&str> = line.split('\t').collect();
        let numbers: Vec<T> = fields[1..5]
            .iter()
            .map(|value| T::from_f64(value.parse().unwrap()))
            .collect();
        let fluid = fluid_data::<T>(numbers[0].to_f64());
        let f = fluid.fluid();
        let result = vaporization(&f, numbers[1], numbers[2], numbers[3]);
        if fields[5] != "-" {
            errors += 1;
            assert!(matches!(result, Err(Error::NoValue { .. })));
        } else {
            let value = result.unwrap();
            let got = [value.dh, value.ds, value.dp_dt][index(numbers[4].to_f64())];
            let expected: f64 = fields[6].parse().unwrap();
            let scale: f64 = fields[7].parse().unwrap();
            let k: f64 = fields[8].parse().unwrap();
            assert!((got.to_f64() - expected).abs() <= k * T::EPSILON.to_f64() * scale);
        }
        rows += 1;
    }
    (rows, errors)
}

#[test]
fn replay_f64() {
    assert_eq!(replay::<f64>(include_str!("data/vaporization.tsv")), (0, 0));
    let rows = common::rows::<f64>();
    let saturation_rows = rows.iter().filter(|row| row.function == "saturation_t");
    for row in saturation_rows {
        if row.error.is_some() {
            continue;
        }
        let f = fluid_data::<f64>(row.args[0]);
        let fl = f.fluid();
        let sat = ricemath_helmholtz::saturation::saturation_t(
            &fl,
            row.args[1] as f32,
            row.args[2] as f32,
            row.args[3] as f32,
        )
        .unwrap();
        assert!(sat.p.is_finite());
    }
}

#[test]
fn replay_f32() {
    assert_eq!(
        replay::<f32>(include_str!("data/vaporization_f32.tsv")),
        (0, 0)
    );
    let rows = common::rows::<f32>();
    let saturation_rows = rows.iter().filter(|row| row.function == "saturation_t");
    for row in saturation_rows {
        if row.error.is_some() {
            continue;
        }
        let f = fluid_data::<f32>(row.args[0]);
        let fl = f.fluid();
        let sat = ricemath_helmholtz::saturation::saturation_t(
            &fl,
            row.args[1],
            row.args[2],
            row.args[3],
        )
        .unwrap();
        assert!(sat.p.is_finite());
    }
}

#[test]
fn clapeyron_identity_and_pressure_difference() {
    let fluid = fluid_data::<f64>(1.0);
    let f = fluid.fluid();
    let t = 0.8 * f.t_crit;
    let v = vaporization(&f, t, 2.1 * f.rho_crit, 0.12 * f.rho_crit).unwrap();
    assert!((v.dh - t * v.ds).abs() < 1e-8 * v.dh.abs());
    let h = 1e-4 * t;
    let plus = vaporization(&f, t + h, 2.1 * f.rho_crit, 0.12 * f.rho_crit).unwrap();
    let minus = vaporization(&f, t - h, 2.1 * f.rho_crit, 0.12 * f.rho_crit).unwrap();
    let slope = (plus.sat.p - minus.sat.p) / (2.0 * h);
    assert!((slope - v.dp_dt).abs() <= 1e-6 * v.dp_dt.abs());
}
