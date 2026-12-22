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
