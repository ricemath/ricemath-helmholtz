//! Replay saturation-slope fixture rows (routes O, X) and the route P checks.
mod common;

use common::{fluid_data, index};
use ricemath_helmholtz::saturation::{saturation_slopes, saturation_t, vaporization};
use ricemath_helmholtz::{Error, Float};

/// Rows: `function fluid t_ratio t rho_l0 rho_v0 out error o scale k x`.
fn replay<T: Float>(text: &str) -> (usize, usize) {
    let mut rows = 0;
    let mut errors = 0;
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), 12, "row has 12 columns: {line}");
        assert_eq!(fields[0], "saturation_slopes");
        let code: f64 = fields[1].parse().unwrap();
        let num = |i: usize| T::from_f64(fields[i].parse::<f64>().unwrap());
        let f = fluid_data::<T>(code);
        let fl = f.fluid();
        let result = saturation_slopes(&fl, num(3), num(4), num(5));
        if fields[7] == "-" {
            let v = result.unwrap();
            let out: f64 = fields[6].parse().unwrap();
            let got = [
                v.drho_l_dt,
                v.drho_v_dt,
                v.dh_l_dt,
                v.dh_v_dt,
                v.c_sat_l,
                v.c_sat_v,
            ][index(out)]
            .to_f64();
            let expected: f64 = fields[8].parse().unwrap();
            let scale: f64 = fields[9].parse().unwrap();
            let k: f64 = fields[10].parse().unwrap();
            let bound = k * T::EPSILON.to_f64() * scale;
            assert!(
                (got - expected).abs() <= bound,
                "{line}: got {got}, bound {bound:e}"
            );
            // Route X: float64 scipy central differences of the density slopes.
            if fields[11] != "-" && size_of::<T>() == 8 {
                let x: f64 = fields[11].parse().unwrap();
                assert!(
                    (got - x).abs() <= 1e-4 * x.abs(),
                    "{line}: route X {x}, got {got}"
                );
            }
        } else {
            errors += 1;
            let name = fields[7].split(':').nth(1).unwrap();
            assert!(
                matches!(result, Err(Error::InvalidInput { name: n, .. }) if n == name),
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
    let counts = common::replay::<f64, _>("saturation_t", |a| {
        let f = fluid_data::<f64>(a[0].to_f64());
        let fl = f.fluid();
        let s = saturation_t(&fl, a[1], a[2], a[3])?;
        Ok([s.p, s.rho_l, s.rho_v][index(a[4].to_f64())])
    })
    .counts();
    assert!(counts.0 > 0);
    assert_eq!(
        replay::<f64>(include_str!("data/saturation_slopes.tsv")),
        (100, 4)
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        replay::<f32>(include_str!("data/saturation_slopes_f32.tsv")),
        (100, 4)
    );
}

#[test]
fn signs_and_central_differences() {
    let fluid = fluid_data::<f64>(1.0);
    let f = fluid.fluid();
    let t = 0.8 * f.t_crit;
    let (rl0, rv0) = (2.1 * f.rho_crit, 0.12 * f.rho_crit);
    let s = saturation_slopes(&f, t, rl0, rv0).unwrap();
    assert!(s.drho_l_dt < 0.0 && s.drho_v_dt > 0.0);
    let h = 1e-4 * t;
    let p = saturation_t(&f, t + h, rl0, rv0).unwrap();
    let m = saturation_t(&f, t - h, rl0, rv0).unwrap();
    let close = |a: f64, b: f64| (a - b).abs() <= 1e-5 * b.abs();
    assert!(close((p.rho_l - m.rho_l) / (2.0 * h), s.drho_l_dt));
    assert!(close((p.rho_v - m.rho_v) / (2.0 * h), s.drho_v_dt));
    let vp = vaporization(&f, t + h, rl0, rv0).unwrap();
    let vm = vaporization(&f, t - h, rl0, rv0).unwrap();
    assert!(close((vp.dh - vm.dh) / (2.0 * h), s.dh_v_dt - s.dh_l_dt));
}

#[test]
fn input_errors_pass_through() {
    let fluid = fluid_data::<f64>(1.0);
    let f = fluid.fluid();
    assert!(matches!(
        saturation_slopes(&f, -1.0, 2.0, 1.0),
        Err(Error::InvalidInput { .. })
    ));
}
