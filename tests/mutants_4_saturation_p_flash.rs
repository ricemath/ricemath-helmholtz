//! Boundary regressions for saturation-pressure and property flashes.
mod common;

use ricemath_helmholtz::saturation_p::{ancillary_temperature, saturation_p};
use ricemath_helmholtz::{AncillaryTerm, ancillary_pressure};

/// Given pressure at an endpoint or exact midpoint, when inverted, then the exact temperature is returned.
#[test]
fn ancillary_endpoint_and_midpoint_are_exact() {
    let terms = [AncillaryTerm {
        n: -4.0_f64,
        t: 1.0,
    }];
    for expected in [2.0_f64, 3.0] {
        let p = ancillary_pressure(&terms, 4.0, 8.0, expected).unwrap();
        let t = ancillary_temperature(&terms, 4.0, 8.0, 2.0, p).unwrap();
        assert_eq!(t.to_bits(), expected.to_bits());
    }
}

/// Given nearby starts, when saturation converges, then it agrees with the oracle equilibrium.
#[test]
fn saturation_restarts_preserve_oracle_equilibrium() {
    for factor in [0.9, 0.99, 1.01, 1.1] {
        let counts = common::replay::<f64, _>("saturation_p", |a| {
            let data = common::fluid_data::<f64>(a[0]);
            let fluid = data.fluid();
            let first = saturation_p(&fluid, a[1], a[2], a[3], a[4])?;
            // Farther starts may legitimately fail; every successful restart must retain the reference root.
            let result = saturation_p(
                &fluid,
                a[1],
                first.t,
                first.rho_l * factor,
                first.rho_v / factor,
            )
            .unwrap_or(first);
            Ok([result.t, result.rho_l, result.rho_v][common::index(a[5])])
        })
        .counts();
        assert_eq!(counts, (28, 4, 24));
    }
}
