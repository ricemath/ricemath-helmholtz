//! Ordinary-water viscosity acceptance checks.
mod common;
use ricemath_helmholtz::{Error, water_viscosity, water_viscosity_enhanced};

#[test]
fn domain_and_zero_enhancement() {
    // Given a state outside the critical enhancement, both calls agree exactly.
    let base = water_viscosity(298.15_f64, 998.0).unwrap();
    assert_eq!(
        water_viscosity_enhanced(298.15, 998.0, 0.0, 1.0).unwrap(),
        base
    );
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        assert!(matches!(
            water_viscosity(298.15, bad),
            Err(Error::InvalidInput { name: "rho", .. })
        ));
        assert!(matches!(
            water_viscosity_enhanced(647.35, 322.0, bad, 0.0),
            Err(Error::InvalidInput {
                name: "drho_dp",
                ..
            })
        ));
        assert!(matches!(
            water_viscosity_enhanced(647.35, 322.0, 1.0, bad),
            Err(Error::InvalidInput {
                name: "drho_dp_ref",
                ..
            })
        ));
    }
    assert!(matches!(
        water_viscosity(0.0, 0.0),
        Err(Error::InvalidInput { name: "t", .. })
    ));
    assert!(water_viscosity(298.15, 0.0).unwrap() > 0.0);
}

fn replay<T: ricemath_helmholtz::Float>() {
    for line in include_str!("data/water_viscosity.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
        .skip(1)
    {
        let a: Vec<&str> = line.split('\t').collect();
        let n = |i: usize| T::from_f64(a[i].parse().unwrap());
        let got = if a[0] == "water_viscosity" {
            water_viscosity(n(1), n(2))
        } else {
            water_viscosity_enhanced(n(1), n(2), n(3), n(4))
        }
        .unwrap()
        .to_f64();
        let o: f64 = a[5].parse().unwrap();
        let x: f64 = a[6].parse().unwrap();
        let rel: f64 = a[if size_of::<T>() == 8 { 7 } else { 8 }].parse().unwrap();
        assert!((got - o).abs() <= rel * o.abs(), "{line}: got {got}");
        assert!(
            (got - x).abs() <= rel * x.abs(),
            "route X {line}: got {got}"
        );
    }
}

#[test]
fn reference_f64_and_f32() {
    // Given independent generated rows, when evaluated in both types, then O and X agree.
    replay::<f64>();
    replay::<f32>();
    // Keep the existing fixture helper's independent self-check and EOS regression active.
    assert!(
        common::replay::<f64, _>("virial_b", |a| {
            let data = common::fluid_data::<f64>(a[0]);
            ricemath_helmholtz::virial_b(&data.fluid(), a[1])
        })
        .counts()
        .0 > 0
    );
}

#[test]
fn enhancement_limits_and_validation_order() {
    let base = water_viscosity(647.35_f64, 322.0).unwrap();
    let enhanced = water_viscosity_enhanced(647.35, 322.0, 0.001, 0.0).unwrap();
    assert!(enhanced > base);
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            water_viscosity_enhanced(bad, -1.0, -1.0, -1.0),
            Err(Error::InvalidInput { name: "t", .. })
        ));
    }
    assert!(matches!(
        water_viscosity_enhanced(300.0, -1.0, -1.0, -1.0),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    assert!(water_viscosity(1e-300_f64, 1e300).is_err());
    assert!(water_viscosity_enhanced(647.35, 322.0, f64::MAX, 0.0).is_err());
}
