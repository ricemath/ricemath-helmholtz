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
