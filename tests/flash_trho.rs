//! Temperature-density flashes: independent references and lever-rule identities.
mod common;
use ricemath_helmholtz::flash::{DensityFlash, flash_trho};
use ricemath_helmholtz::{Error, Float, saturation::saturation_t, state::state};

fn properties<T: Float>() {
    for code in [1.0, 2.0] {
        let data = common::fluid_data::<T>(code);
        let f = data.fluid();
        let close = |a: T, b: T| {
            assert!(
                (a - b).abs().to_f64() <= 16384.0 * T::EPSILON.to_f64() * (1.0 + b.abs().to_f64())
            );
        };
        for ratio in [0.7, 0.99] {
            let row = common::rows::<T>()
                .into_iter()
                .filter(|r| {
                    r.function == "saturation_t"
                        && r.args[0].to_bits() == code.to_bits()
                        && r.error.is_none()
                })
                .min_by(|a, b| {
                    (a.args[1] / f.t_crit.to_f64() - ratio)
                        .abs()
                        .total_cmp(&(b.args[1] / f.t_crit.to_f64() - ratio).abs())
                })
                .unwrap();
            let t = T::from_f64(row.args[1]);
            let sat =
                saturation_t(&f, t, T::from_f64(row.args[2]), T::from_f64(row.args[3])).unwrap();
            let l = state(&f, t, sat.rho_l).unwrap();
            let v = state(&f, t, sat.rho_v).unwrap();
            let mut previous = T::ZERO;
            for q in [0.2, 0.5, 0.8] {
                let q = T::from_f64(q);
                let rho = T::ONE / ((T::ONE - q) / sat.rho_l + q / sat.rho_v);
                let DensityFlash::TwoPhase { quality, flash } = flash_trho(
                    &f,
                    t,
                    rho,
                    T::from_f64(row.args[2]),
                    T::from_f64(row.args[3]),
                )
                .unwrap() else {
                    panic!("interior must split")
                };
                assert!(quality > previous && quality < T::ONE);
                previous = quality;
                close(quality, q);
                for (a, b) in [
                    (flash.rho, rho),
                    (flash.u, l.u + quality * (v.u - l.u)),
                    (flash.h, l.h + quality * (v.h - l.h)),
                    (flash.s, l.s + quality * (v.s - l.s)),
                ] {
                    close(a, b);
                }
            }
            for rho in [
                sat.rho_l,
                sat.rho_v,
                sat.rho_l * T::from_f64(1.01),
                sat.rho_v * T::from_f64(0.99),
            ] {
                assert_eq!(
                    flash_trho(
                        &f,
                        t,
                        rho,
                        T::from_f64(row.args[2]),
                        T::from_f64(row.args[3])
                    )
                    .unwrap(),
                    DensityFlash::Single(state(&f, t, rho).unwrap())
                );
            }
        }
        for t in [f.t_crit, f.t_crit * T::from_f64(1.1)] {
            let rho = f.rho_crit * T::from_f64(0.1);
            assert_eq!(
                flash_trho(&f, t, rho, f.rho_crit * T::from_f64(2.0), rho).unwrap(),
                DensityFlash::Single(state(&f, t, rho).unwrap())
            );
        }
    }
}

/// Given coexistence and supercritical inputs, when flashed, then lever rules and single states hold.
#[test]
fn thermodynamic_properties() {
    properties::<f64>();
    properties::<f32>();
}

/// Given multiple bad arguments, when flashed, then signature-order validation wins even above Tc.
#[test]
fn validation_order() {
    let data = common::fluid_data::<f64>(1.0);
    let mut f = data.fluid();
    let name = |r| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("expected InvalidInput: {other:?}"),
    };
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(name(flash_trho(&f, bad, bad, bad, bad)), "t");
        assert_eq!(name(flash_trho(&f, f.t_crit, bad, bad, bad)), "rho");
        assert_eq!(name(flash_trho(&f, f.t_crit, 1.0, bad, bad)), "rho_l0");
        assert_eq!(name(flash_trho(&f, f.t_crit, 1.0, 2.0, bad)), "rho_v0");
    }
    assert_eq!(name(flash_trho(&f, f.t_crit, 1.0, 2.0, 2.0)), "rho_v0");
    let t = 0.7 * f.t_crit;
    let (rl, rv) = (f.rho_crit, f.rho_crit * (1.0 - f64::EPSILON));
    let error = saturation_t(&f, t, rl, rv).unwrap_err();
    assert!(matches!(error, Error::NoConvergence { .. }));
    assert_eq!(flash_trho(&f, t, 1.0, rl, rv), Err(error));
    assert!(matches!(
        flash_trho(&f, f.t_crit, f64::MAX, 2.0, 1.0),
        Err(Error::NoValue { .. })
    ));
    f.t_red = 0.0;
    assert_eq!(name(flash_trho(&f, 0.0, 0.0, 0.0, 0.0)), "t_red");
}

fn replay<T: Float>(text: &str) {
    let (mut values, mut errors, mut xs) = (0, 0, 0);
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        let n = |i: usize| c[i].parse::<f64>().unwrap();
        let data = common::fluid_data::<T>(n(1));
        let a: Vec<_> = (2..=5).map(|i| T::from_f64(n(i))).collect();
        let result = flash_trho(&data.fluid(), a[0], a[1], a[2], a[3]);
        if c[8] != "-" {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. })
                if c[8] == format!("InvalidInput:{name}")),
                "{line}: {result:?}"
            );
            errors += 1;
            continue;
        }
        let y = match result.unwrap_or_else(|e| panic!("{line}: {e}")) {
            DensityFlash::Single(s) => [T::ZERO, T::ZERO, s.p, s.u, s.h, s.s],
            DensityFlash::TwoPhase { quality, flash: s } => [T::ONE, quality, s.p, s.u, s.h, s.s],
            other => panic!("unknown density flash: {other:?}"),
        }[common::index(n(6))]
        .to_f64();
        let bound = n(11) * T::EPSILON.to_f64() * n(10);
        assert!((y - n(9)).abs() <= bound, "{line}: {y}, bound {bound}");
        if c[12] != "-" {
            assert!((y - n(12)).abs() <= bound + (n(12) - n(9)).abs());
            xs += 1;
        }
        values += 1;
    }
    let count = if T::EPSILON.to_f64() < 1e-10 {
        156
    } else {
        129
    };
    assert_eq!((values, errors, xs), (count, 42, count));
}

/// Given O/S/X rows, when flashed in both types, then every retained value and error passes.
#[test]
fn reference_rows() {
    replay::<f64>(include_str!("data/flash_trho.tsv"));
    replay::<f32>(include_str!("data/flash_trho_f32.tsv"));
    assert!(
        common::replay::<f64, _>("saturation_t", |a| {
            let data = common::fluid_data::<f64>(a[0]);
            let s = saturation_t(&data.fluid(), a[1], a[2], a[3])?;
            Ok([s.p, s.rho_l, s.rho_v][common::index(a[4])])
        })
        .counts()
        .0 > 0
    );
}
