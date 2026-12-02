//! Independent spinodal references and pressure-stability properties.
mod common;
use common::{fluid_data, index};
use ricemath_helmholtz::density::spinodal_densities;
use ricemath_helmholtz::{Error, Float, alphar, saturation_t};

fn replay<T: Float>(text: &str) {
    let (mut values, mut errors) = (0, 0);
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 12);
        assert_eq!(f[0], "spinodal_densities");
        let n = |i: usize| f[i].parse::<f64>().unwrap();
        let data = fluid_data::<T>(n(1));
        let result = spinodal_densities(&data.fluid(), T::from_f64(n(3)));
        if f[7] == "-" {
            let got = result.unwrap()[index(n(6))].to_f64();
            assert!(
                (got - n(8)).abs() <= n(10) * T::EPSILON.to_f64() * n(9),
                "{line}: {got}"
            );
            assert!((n(11) - n(8)).abs() <= 1e-9 * n(9), "route X: {line}");
            values += 1;
        } else {
            match result {
                Err(Error::NoValue { .. }) => assert_eq!(f[7], "NoValue"),
                Err(Error::InvalidInput { name, .. }) => {
                    assert_eq!(f[7], format!("InvalidInput:{name}"));
                }
                other => panic!("{line}: {other:?}"),
            }
            errors += 1;
        }
    }
    assert_eq!((values, errors), (32, 4));
    assert!(
        common::replay::<T, _>("density_pt", |a| {
            let data = fluid_data::<T>(a[0].to_f64());
            ricemath_helmholtz::density_pt(&data.fluid(), a[1], a[2], common::phase(a[3].to_f64()))
        })
        .counts()
        .0 > 0
    );
}
#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/critical.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/critical_f32.tsv"));
}

fn properties<T: Float>() {
    for code in [1.0, 2.0] {
        let data = fluid_data::<T>(code);
        let mut f = data.fluid();
        for row in common::rows::<T>().into_iter().filter(|row| {
            row.function == "saturation_t"
                && row.error.is_none()
                && index(row.args[0]) == index(code)
                && index(row.args[4]) == 0
        }) {
            let a: Vec<_> = row.args.into_iter().map(T::from_f64).collect();
            let sat = saturation_t(&f, a[1], a[2], a[3]).unwrap();
            let [v, l] = spinodal_densities(&f, a[1]).unwrap();
            assert!(sat.rho_v < v && v < l && l < sat.rho_l);
            for rho in [v, l] {
                let d = rho / f.rho_red;
                let r = alphar(&f.residual, d, f.t_red / a[1]).unwrap();
                assert!(
                    (T::ONE + T::TWO * d * r.a_d + d * d * r.a_dd).abs()
                        < T::from_f64(256.0) * T::EPSILON
                );
            }
        }
        for t in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                spinodal_densities(&f, T::from_f64(t)),
                Err(Error::InvalidInput { name: "t", .. })
            ));
        }
        f.r = T::ZERO;
        assert!(matches!(
            spinodal_densities(&f, T::ZERO),
            Err(Error::InvalidInput { name: "r", .. })
        ));
        f = data.fluid();
        f.residual = ricemath_helmholtz::Residual {
            power: &[],
            gauss: &[],
            nonanalytic: &[],
        };
        assert!(matches!(
            spinodal_densities(&f, f.t_red),
            Err(Error::NoValue { .. })
        ));
    }
}
#[test]
fn thermodynamic_identities_and_inputs_f64() {
    properties::<f64>();
}
#[test]
fn thermodynamic_identities_and_inputs_f32() {
    properties::<f32>();
}
