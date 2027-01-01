//! Shared measured inputs work across library boundaries without conversion.
#![cfg(test)]

use num_core::measured::Measured;
use ricemath_helmholtz::uncertain::{Fraction, UncertainError};
use ricemath_helmholtz::water_viscosity::{water_viscosity, water_viscosity_u};

#[test]
fn shared_input_needs_no_conversion() {
    let t = Measured::new(400.0_f64, 0.5).unwrap();
    let rho = Measured::new(900.0_f64, 2.0).unwrap();
    let result: num_core::measured::Uncertain<f64> = water_viscosity_u(t, rho).unwrap();
    assert_eq!(
        result.value.to_bits(),
        water_viscosity(400.0_f64, 900.0).unwrap().to_bits()
    );
    assert!(result.std_dev > 0.0);
    assert!(result.warning.is_none());
}

#[test]
fn fraction_has_no_measurement_uncertainty() {
    let t = Measured::<f64>::from_fraction(Fraction::new(1200, 3).unwrap()).unwrap();
    let rho = Measured::<f64>::from_fraction(Fraction::from_int(900)).unwrap();
    assert_eq!(t.value(), 400.0);
    assert_eq!(t.std_dev(), 0.0);
    let result = water_viscosity_u(t, rho).unwrap();
    assert_eq!(result.std_dev, 0.0);
    let third = Measured::<f32>::from_fraction(Fraction::new(1, 3).unwrap()).unwrap();
    assert_eq!(third.value().to_bits(), (1.0_f32 / 3.0).to_bits());
    assert_eq!(third.std_dev(), 0.0);
}

fn checked_input(std_dev: f64) -> Result<Measured<f64>, UncertainError> {
    Ok(Measured::new(1.0, std_dev)?)
}

#[test]
fn constructor_error_converts_with_original_text() {
    for bad in [-1.0, f64::NEG_INFINITY, f64::INFINITY, f64::NAN] {
        let error = checked_input(bad).unwrap_err();
        assert_eq!(error, UncertainError::BadStdDev { input: "" });
        assert_eq!(error.to_string(), "std_dev is negative, infinite or NaN");
    }
    assert_eq!(
        checked_input(-0.0).unwrap().std_dev().to_bits(),
        (-0.0_f64).to_bits()
    );
}

#[test]
fn shared_errors_keep_names_reasons_and_text() {
    use num_core::measured::UncertainError as Shared;
    let errors = [
        Shared::BadStdDev { input: "t" },
        Shared::BadCorrelation {
            reason: "is not symmetric",
        },
        Shared::Unavailable(num_core::measured::Unavailable { reason: "jump" }),
    ];
    for shared in errors {
        let local = UncertainError::from(shared);
        assert_eq!(local.to_string(), shared.to_string());
    }
}
