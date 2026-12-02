//! Automatic saturation starts: independent reference replay and composition identities.
mod common;

use common::{ancillary_set, fluid_data, index};
use ricemath_helmholtz::saturation_p::{ancillary_temperature, saturation_p_from_ancillary};
use ricemath_helmholtz::{Error, Float, ancillary_pressure};

#[test]
fn pressure_round_trip() {
    let terms = ancillary_set::<f64>(1.0);
    let p = ancillary_pressure(&terms, 400.0, 1e6, 300.0).unwrap();
    let t = ancillary_temperature(&terms, 400.0, 1e6, 150.0, p).unwrap();
    assert!((t - 300.0).abs() <= 4.0 * f64::EPSILON * t);
}
