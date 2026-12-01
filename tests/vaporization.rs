//! Replay vaporization fixture rows (routes O and P) and the saturation rows once through common.
mod common;

use common::{fluid_data, index};
use ricemath_helmholtz::saturation::{saturation_t, vaporization};
use ricemath_helmholtz::{Error, Float};

/// Parse the rows of a vaporization file: `function fluid t_ratio t rho_l0 rho_v0 out error o scale k x`.
fn replay<T: Float>(text: &str) -> (usize, usize) {
    let mut rows = 0;
    let mut errors = 0;
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), 12, "row has 12 columns: {line}");
        assert_eq!(fields[0], "vaporization");
        let code: f64 = fields[1].parse().unwrap();
        let num = |i: usize| T::from_f64(fields[i].parse::<f64>().unwrap());
        let (t, liquid_start, vapor_start) = (num(3), num(4), num(5));
        let f = fluid_data::<T>(code);
        let fl = f.fluid();
        let result = vaporization(&fl, t, liquid_start, vapor_start);
        if fields[7] == "-" {
            let value = result.unwrap();
            let out: f64 = fields[6].parse().unwrap();
            let got = [value.dh, value.ds, value.dp_dt][index(out)];
            let expected: f64 = fields[8].parse().unwrap();
            let scale: f64 = fields[9].parse().unwrap();
            let k: f64 = fields[10].parse().unwrap();
            let bound = k * T::EPSILON.to_f64() * scale;
            assert!(
                (got.to_f64() - expected).abs() <= bound,
                "{line}: got {}, bound {bound:e}",
                got.to_f64()
            );
        } else {
            errors += 1;
            assert!(
                matches!(result, Err(Error::InvalidInput { .. })),
                "expected {} for {line}",
                fields[7]
            );
        }
        rows += 1;
    }
    (rows, errors)
}

#[test]
fn replay_f64() {
    assert_eq!(
        replay::<f64>(include_str!("data/vaporization.tsv")),
        (52, 4)
    );
    let counts = common::replay::<f64, _>("saturation_t", |a| {
        let f = fluid_data::<f64>(a[0].to_f64());
        let fl = f.fluid();
        let s = saturation_t(&fl, a[1], a[2], a[3])?;
        Ok([s.p, s.rho_l, s.rho_v][index(a[4].to_f64())])
    })
    .counts();
    assert!(counts.0 > 0);
}

#[test]
fn replay_f32() {
    assert_eq!(
        replay::<f32>(include_str!("data/vaporization_f32.tsv")),
        (52, 4)
    );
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
