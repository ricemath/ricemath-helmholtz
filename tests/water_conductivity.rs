//! Ordinary-water conductivity acceptance checks.
mod common;
use ricemath_helmholtz::{
    Error, WaterConductivityCritical, water_conductivity, water_conductivity_enhanced,
};

#[test]
fn domain_and_zero_enhancement() {
    let mut c = WaterConductivityCritical {
        cp: 4200.0,
        cv: 4000.0,
        viscosity: 0.001,
        drho_dp: 0.0,
        drho_dp_ref: 1.0,
    };
    assert_eq!(
        water_conductivity_enhanced(298.15, 998.0, &c),
        water_conductivity(298.15, 998.0)
    );
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        assert!(matches!(
            water_conductivity(298.15, bad),
            Err(Error::InvalidInput { name: "rho", .. })
        ));
    }
    assert!(matches!(
        water_conductivity(0.0, 0.0),
        Err(Error::InvalidInput { name: "t", .. })
    ));
    c.cp = 0.0;
    assert!(matches!(
        water_conductivity_enhanced(298.15, 998.0, &c),
        Err(Error::InvalidInput { name: "cp", .. })
    ));
}

fn replay<T: ricemath_helmholtz::Float>() {
    for line in include_str!("data/water_conductivity.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
        .skip(1)
    {
        let a: Vec<&str> = line.split('\t').collect();
        let n = |i: usize| T::from_f64(a[i].parse().unwrap());
        let c = WaterConductivityCritical {
            cp: n(3),
            cv: n(4),
            viscosity: n(5),
            drho_dp: n(6),
            drho_dp_ref: n(7),
        };
        let got = if a[0] == "water_conductivity" {
            water_conductivity(n(1), n(2))
        } else {
            water_conductivity_enhanced(n(1), n(2), &c)
        }
        .unwrap()
        .to_f64();
        let o: f64 = a[8].parse().unwrap();
        let x: f64 = a[9].parse().unwrap();
        let rel: f64 = a[if size_of::<T>() == 8 { 10 } else { 11 }]
            .parse()
            .unwrap();
        assert!((got - o).abs() <= rel * o.abs(), "{line}: got {got}");
        assert!(
            (got - x).abs() <= rel * x.abs(),
            "route X {line}: got {got}"
        );
    }
}

#[test]
fn reference_f64_and_f32() {
    // Given generated O and X rows, both precisions stay within the declared bounds.
    replay::<f64>();
    replay::<f32>();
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
fn critical_inputs_and_limits() {
    let valid = WaterConductivityCritical {
        cp: 10000.0_f64,
        cv: 3000.0,
        viscosity: 0.00004,
        drho_dp: 0.001,
        drho_dp_ref: 0.000_001,
    };
    assert!(
        water_conductivity_enhanced(647.35, 322.0, &valid).unwrap()
            > water_conductivity(647.35, 322.0).unwrap()
    );
    assert_eq!(
        water_conductivity_enhanced(647.35, 0.0, &valid),
        water_conductivity(647.35, 0.0)
    );
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        for field in 0..5 {
            let mut c = valid;
            let name = match field {
                0 => {
                    c.cp = bad;
                    "cp"
                }
                1 => {
                    c.cv = bad;
                    "cv"
                }
                2 => {
                    c.viscosity = bad;
                    "viscosity"
                }
                3 => {
                    c.drho_dp = bad;
                    "drho_dp"
                }
                _ => {
                    c.drho_dp_ref = bad;
                    "drho_dp_ref"
                }
            };
            if field >= 3 && bad == 0.0 {
                continue;
            }
            assert!(
                matches!(water_conductivity_enhanced(647.35,322.0,&c),Err(Error::InvalidInput {name:n,..}) if n == name)
            );
        }
        assert!(matches!(
            water_conductivity_enhanced(bad, 322.0, &valid),
            Err(Error::InvalidInput { name: "t", .. })
        ));
    }
    let c = WaterConductivityCritical {
        cv: 20000.0,
        ..valid
    };
    assert!(matches!(
        water_conductivity_enhanced(647.35, 322.0, &c),
        Err(Error::InvalidInput { name: "cv", .. })
    ));
    assert!(water_conductivity(1e-300_f64, 1e300).is_err());
}

#[test]
fn small_correlation_length_cutoff() {
    // Given nonzero correlation lengths bracketing the release's cutoff, then the
    // lower case is exactly the base value and the upper case adds enhancement.
    let base = water_conductivity(647.35_f64, 322.0).unwrap();
    for (y, suppressed) in [(1.19e-7_f64, true), (1.21e-7, false)] {
        let xi = 0.40 * y;
        let derivative = 0.06 * (xi / 0.13).powf(1.239 / 0.630) / (22.064e6 / 322.0);
        let c = WaterConductivityCritical {
            cp: 10000.0,
            cv: 3000.0,
            viscosity: 1e-30,
            drho_dp: derivative,
            drho_dp_ref: 0.0,
        };
        let got = water_conductivity_enhanced(647.35, 322.0, &c).unwrap();
        if suppressed {
            assert_eq!(got, base);
        } else {
            assert!(got > base);
        }
    }
}
