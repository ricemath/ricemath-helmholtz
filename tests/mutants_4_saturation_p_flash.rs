//! Boundary regressions for saturation-pressure and property flashes.
use ricemath_helmholtz::saturation_p::ancillary_temperature;
use ricemath_helmholtz::{AncillaryTerm, ancillary_pressure};

/// Given pressure at the lower fit endpoint, when inverted, then the exact endpoint is returned.
#[test]
fn ancillary_lower_endpoint_is_included() {
    let terms = [AncillaryTerm {
        n: -4.0_f64,
        t: 1.0,
    }];
    let p = ancillary_pressure(&terms, 4.0, 8.0, 2.0).unwrap();
    let t = ancillary_temperature(&terms, 4.0, 8.0, 2.0, p).unwrap();
    assert_eq!(t.to_bits(), 2.0_f64.to_bits());
}
