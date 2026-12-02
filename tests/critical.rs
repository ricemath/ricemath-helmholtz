//! Replay independent critical-point fixtures and thermodynamic identities.
mod common;
use common::{fluid_data, index};
use ricemath_helmholtz::density::{critical_point, spinodal_densities};
use ricemath_helmholtz::{Error, Float, Fluid, alphar, saturation_t};

fn replay<T: Float>(text: &str) {
    let (mut rows, mut errors) = (0, 0);
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 12);
        let n = |i: usize| f[i].parse::<f64>().unwrap();
        let data = fluid_data::<T>(n(1));
        let fluid = data.fluid();
        let result = if f[0] == "spinodal_densities" {
            spinodal_densities(&fluid, T::from_f64(n(3))).map(|v| v[index(n(6))])
        } else {
            critical_point(&fluid, T::from_f64(n(4)), T::from_f64(n(5)))
                .map(|v| [v.t, v.rho, v.p][index(n(6))])
        };
        if f[7] == "-" {
            let got = result.unwrap().to_f64();
            let eps = T::EPSILON.to_f64();
            let noise = if f[0] == "critical_point" && index(n(6)) == 1 {
                eps.sqrt()
            } else {
                eps
            };
            let bound = n(10) * noise * n(9);
            assert!(
                (got - n(8)).abs() <= bound,
                "{line}: got {got}, bound {bound}"
            );
            assert!((n(11) - n(8)).abs() <= 1e-9 * n(9), "route X: {line}");
        } else {
            errors += 1;
            match result {
                Err(Error::NoValue { .. }) => assert_eq!(f[7], "NoValue"),
                Err(Error::InvalidInput { name, .. }) => {
                    assert_eq!(f[7], format!("InvalidInput:{name}"));
                }
                other => panic!("{line}: {other:?}"),
            }
        }
        rows += 1;
    }
    assert_eq!((rows, errors), (52, 8));
    assert!(
        common::replay::<T, _>("density_pt", |a| {
            let d = fluid_data::<T>(a[0].to_f64());
            ricemath_helmholtz::density_pt(&d.fluid(), a[1], a[2], common::phase(a[3].to_f64()))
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
fn slope(f: &Fluid<'_, f64>, t: f64, rho: f64) -> f64 {
    let d = rho / f.rho_red;
    let r = alphar(&f.residual, d, f.t_red / t).unwrap();
    1.0 + 2.0 * d * r.a_d + d * d * r.a_dd
}
#[test]
fn thermodynamic_identities() {
    for code in [1.0, 2.0] {
        let data = fluid_data::<f64>(code);
        let f = data.fluid();
        let c = critical_point(&f, 0.8 * f.t_crit, 1.2 * f.t_crit).unwrap();
        assert!(slope(&f, c.t, c.rho).abs() < 1e-12);
        let h = 1e-4 * c.rho;
        assert!((slope(&f, c.t, c.rho + h) - slope(&f, c.t, c.rho - h)).abs() < 1e-6);
        for ratio in [0.5, 0.8, 0.995] {
            let t = ratio * c.t;
            let [v, l] = spinodal_densities(&f, t).unwrap();
            assert!(v < l && slope(&f, t, v).abs() < 1e-12 && slope(&f, t, l).abs() < 1e-12);
        }
        for row in common::rows::<f64>().into_iter().filter(|row| {
            row.function == "saturation_t"
                && row.error.is_none()
                && index(row.args[0]) == index(code)
                && index(row.args[4]) == 0
        }) {
            let a = row.args;
            let sat = saturation_t(&f, a[1], a[2], a[3]).unwrap();
            let [v, l] = spinodal_densities(&f, a[1]).unwrap();
            assert!(sat.rho_v < v && l < sat.rho_l);
        }
    }
}

#[test]
fn input_checks_and_absent_roots() {
    let data = fluid_data::<f64>(1.0);
    let mut f = data.fluid();
    for t in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            spinodal_densities(&f, t),
            Err(Error::InvalidInput { name: "t", .. })
        ));
        assert!(matches!(
            critical_point(&f, t, 500.0),
            Err(Error::InvalidInput { name: "t_lo", .. })
        ));
        assert!(matches!(
            critical_point(&f, 100.0, t),
            Err(Error::InvalidInput { name: "t_hi", .. })
        ));
    }
    f.r = 0.0;
    assert!(matches!(
        critical_point(&f, 0.0, 0.0),
        Err(Error::InvalidInput { name: "r", .. })
    ));
    assert!(matches!(
        spinodal_densities(&f, 0.0),
        Err(Error::InvalidInput { name: "r", .. })
    ));
    f = data.fluid();
    f.residual = ricemath_helmholtz::Residual {
        power: &[],
        gauss: &[],
        nonanalytic: &[],
    };
    assert!(matches!(
        spinodal_densities(&f, 300.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        critical_point(&f, 100.0, 600.0),
        Err(Error::NoValue { .. })
    ));
}
