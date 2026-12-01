//! Tests of the residual part of the seed: the replay of every fixture row of the three term
//! kinds and of their sum with the routes O, X and P, and properties (the sum, the limits at
//! `delta = 0`, differences).

mod common;

use common::{fluid_data, gauss_set, index, nonanalytic_set, power_set};
use ricemath_helmholtz::{
    Derivs, Error, Float, PowerTerm, alphar, gauss_terms, nonanalytic_terms, power_terms,
};

fn pick<T: Float>(d: Derivs<T>, out: T) -> T {
    d.to_array()[index(out.to_f64())]
}

type Counts = (usize, usize, usize);

fn replay_all<T: Float>() -> [Counts; 4] {
    [
        common::replay::<T, _>("power_terms", |a| {
            Ok(pick(
                power_terms(&power_set::<T>(a[0].to_f64()), a[1], a[2])?,
                a[3],
            ))
        })
        .counts(),
        common::replay::<T, _>("gauss_terms", |a| {
            Ok(pick(
                gauss_terms(&gauss_set::<T>(a[0].to_f64()), a[1], a[2])?,
                a[3],
            ))
        })
        .counts(),
        common::replay::<T, _>("nonanalytic_terms", |a| {
            Ok(pick(
                nonanalytic_terms(&nonanalytic_set::<T>(a[0].to_f64()), a[1], a[2])?,
                a[3],
            ))
        })
        .counts(),
        common::replay::<T, _>("alphar", |a| {
            let f = fluid_data::<T>(a[0].to_f64());
            Ok(pick(alphar(&f.fluid().residual, a[1], a[2])?, a[3]))
        })
        .counts(),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(
        replay_all::<f64>(),
        [(438, 6, 360), (292, 4, 240), (414, 6, 340), (417, 3, 350)]
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        replay_all::<f32>(),
        [(438, 6, 360), (288, 4, 240), (324, 6, 258), (417, 3, 350)]
    );
}

/// Route P: `alphar` is `(power + gauss) + nonanalytic`, bit for bit.
#[test]
fn alphar_is_the_sum_of_the_kinds() {
    let data = fluid_data::<f64>(2.0);
    let res = data.fluid().residual;
    for &(dl, tau) in &[(0.3, 0.9), (1.2, 1.1), (2.5, 2.0)] {
        let p = power_terms(res.power, dl, tau).unwrap();
        let g = gauss_terms(res.gauss, dl, tau).unwrap();
        let n = nonanalytic_terms(res.nonanalytic, dl, tau).unwrap();
        let sum = p.plus(g).plus(n).to_array().map(f64::to_bits);
        assert_eq!(
            alphar(&res, dl, tau).unwrap().to_array().map(f64::to_bits),
            sum
        );
    }
}

/// Route P: at `delta = 0` the value is 0; a central difference of `a` agrees with `a_d` and
/// `a_t`, and of `a_d` with `a_dd` and `a_dt`.
#[test]
fn limits_and_differences() {
    let data = fluid_data::<f64>(2.0);
    let res = data.fluid().residual;
    assert_eq!(
        alphar(&res, 0.0, 1.3).unwrap().a.to_bits(),
        0.0_f64.to_bits()
    );
    let h = 1e-6;
    for &(dl, tau) in &[(0.4, 0.8), (1.1, 1.05), (2.2, 1.6)] {
        let d = alphar(&res, dl, tau).unwrap();
        let (dp, dm) = (
            alphar(&res, dl + h, tau).unwrap(),
            alphar(&res, dl - h, tau).unwrap(),
        );
        let (tp, tm) = (
            alphar(&res, dl, tau + h).unwrap(),
            alphar(&res, dl, tau - h).unwrap(),
        );
        let close = |fd: f64, x: f64| (fd - x).abs() <= 1e-6 * (1.0 + x.abs());
        assert!(close((dp.a - dm.a) / (2.0 * h), d.a_d));
        assert!(close((tp.a - tm.a) / (2.0 * h), d.a_t));
        assert!(close((dp.a_d - dm.a_d) / (2.0 * h), d.a_dd));
        assert!(close((tp.a_d - tm.a_d) / (2.0 * h), d.a_dt));
        assert!(close((tp.a_t - tm.a_t) / (2.0 * h), d.a_tt));
    }
}

/// The input checks name the argument or the field; `Delta = 0` gives `NoValue`.
#[test]
fn input_checks_and_the_critical_point_of_a_term() {
    let bad = [PowerTerm {
        n: 1.0_f64,
        d: 1,
        t: 1.0,
        l: 1,
        gamma: -1.0,
    }];
    assert!(matches!(
        power_terms(&bad, 1.0, 1.0),
        Err(Error::InvalidInput { name: "gamma", .. })
    ));
    let ok = [PowerTerm {
        gamma: 1.0,
        ..bad[0]
    }];
    assert!(matches!(
        power_terms(&ok, -0.5, 1.0),
        Err(Error::InvalidInput { name: "delta", .. })
    ));
    assert!(matches!(
        power_terms(&ok, 0.5, 0.0),
        Err(Error::InvalidInput { name: "tau", .. })
    ));
    let na = nonanalytic_set::<f32>(1.0);
    assert!(matches!(
        nonanalytic_terms(&na, 1.0, 1.0),
        Err(Error::NoValue { .. })
    ));
    assert!(nonanalytic_terms(&na, 1.0, 1.001).is_ok());
}
