//! Tests for virial temperature derivative and zero-density Joule-Thomson functions.
mod common;

use common::fluid_data;
use ricemath_helmholtz::virial::{
    joule_thomson_inversion_zero_density, joule_thomson_zero_density, virial_b, virial_b_dt,
};
use ricemath_helmholtz::{Error, Float};

const F64_ROWS: &str = include_str!("data/virial_dt.tsv");
const F32_ROWS: &str = include_str!("data/virial_dt_f32.tsv");

fn replay<T: Float>(text: &str) -> usize {
    let mut count = 0;
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let row: Vec<&str> = line.split('\t').collect();
        let function = row[0];
        let fluid = fluid_data::<T>(row[1].parse().unwrap());
        let fluid = fluid.fluid();
        let t = T::from_f64(row[2].parse().unwrap());
        if row[0] == "joule_thomson_inversion_zero_density" {
            let inversion = joule_thomson_inversion_zero_density(
                &fluid,
                T::from_f64(100.0),
                T::from_f64(4000.0),
            )
            .unwrap();
            let expected = row[9].parse::<f64>().unwrap();
            let scale = row[10].parse::<f64>().unwrap();
            let k = row[11].parse::<f64>().unwrap();
            assert!((inversion.to_f64() - expected).abs() <= k * T::EPSILON.to_f64() * scale);
            count += 1;
            continue;
        }
        let expected = row[9].parse::<f64>().unwrap();
        let scale = row[10].parse::<f64>().unwrap();
        let k = row[11].parse::<f64>().unwrap();
        let got = match function {
            "virial_b_dt" => virial_b_dt(&fluid, t),
            "joule_thomson_zero_density" => joule_thomson_zero_density(&fluid, t),
            _ => panic!("unknown function {function}"),
        }
        .unwrap()
        .to_f64();
        assert!((got - expected).abs() <= k * T::EPSILON.to_f64() * scale);
        count += 1;
    }
    count
}

#[test]
fn oracle_replay_f64_and_f32() {
    assert!((56..=58).contains(&replay::<f64>(F64_ROWS)));
    assert!((56..=58).contains(&replay::<f32>(F32_ROWS)));
    let old = common::replay::<f64, _>("virial_b", |a| {
        let data = fluid_data::<f64>(a[0].to_f64());
        virial_b(&data.fluid(), a[1])
    });
    assert_eq!(old.rows, 14);
    for (function, f) in [
        (
            "virial_b_dt",
            common::replay::<f64, _>("virial_b_dt", |a| {
                let data = fluid_data::<f64>(a[0].to_f64());
                virial_b_dt(&data.fluid(), a[1])
            }),
        ),
        (
            "joule_thomson_zero_density",
            common::replay::<f64, _>("joule_thomson_zero_density", |a| {
                let data = fluid_data::<f64>(a[0].to_f64());
                joule_thomson_zero_density(&data.fluid(), a[1])
            }),
        ),
        (
            "joule_thomson_inversion_zero_density",
            common::replay::<f64, _>("joule_thomson_inversion_zero_density", |a| {
                let data = fluid_data::<f64>(a[0].to_f64());
                joule_thomson_inversion_zero_density(&data.fluid(), a[1], a[2])
            }),
        ),
    ] {
        assert!(f.rows > 0, "missing replay rows for {function}");
    }
}

#[test]
fn derivative_matches_central_difference_and_inversion_zeroes_mu() {
    for code in [1.0, 2.0] {
        let data = fluid_data::<f64>(code);
        let fluid = data.fluid();
        for t in [300.0, 1000.0, 3000.0] {
            let h = 1e-5 * t;
            let difference =
                (virial_b(&fluid, t + h).unwrap() - virial_b(&fluid, t - h).unwrap()) / (2.0 * h);
            let derivative = virial_b_dt(&fluid, t).unwrap();
            assert!((difference - derivative).abs() <= 1e-8 * derivative.abs().max(1e-12));
        }
    }
    let data = fluid_data::<f64>(1.0);
    let fluid = data.fluid();
    let inversion = joule_thomson_inversion_zero_density(&fluid, 100.0, 4000.0).unwrap();
    assert!(joule_thomson_zero_density(&fluid, inversion).unwrap().abs() <= 1e-10);
    assert!(matches!(
        joule_thomson_inversion_zero_density(&fluid, 100.0, 200.0),
        Err(Error::NoValue { .. })
    ));
}
