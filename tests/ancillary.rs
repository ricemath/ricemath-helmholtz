//! Replay and property tests of the ancillary equations (vapor pressure, saturated densities).

mod common;

use common::ancillary_set;
use ricemath_helmholtz::ancillary::{
    ancillary_liquid_density, ancillary_pressure, ancillary_vapor_density,
};
use ricemath_helmholtz::{AncillaryTerm, Error, Float};

fn pressure<T: Float>(a: &[T]) -> Result<T, Error> {
    let terms = ancillary_set::<T>(a[0].to_f64());
    ancillary_pressure(&terms, a[1], a[2], a[3])
}

fn liquid<T: Float>(a: &[T]) -> Result<T, Error> {
    let terms = ancillary_set::<T>(a[0].to_f64());
    ancillary_liquid_density(&terms, a[1], a[2], a[3])
}

fn vapor<T: Float>(a: &[T]) -> Result<T, Error> {
    let terms = ancillary_set::<T>(a[0].to_f64());
    ancillary_vapor_density(&terms, a[1], a[2], a[3])
}

#[test]
fn replay_f64() {
    assert_eq!(
        common::replay::<f64, _>("ancillary_pressure", pressure).counts(),
        (11, 3, 8)
    );
    assert_eq!(
        common::replay::<f64, _>("ancillary_liquid_density", liquid).counts(),
        (11, 3, 8)
    );
    assert_eq!(
        common::replay::<f64, _>("ancillary_vapor_density", vapor).counts(),
        (11, 3, 8)
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        common::replay::<f32, _>("ancillary_pressure", pressure).counts(),
        (11, 3, 8)
    );
    assert_eq!(
        common::replay::<f32, _>("ancillary_liquid_density", liquid).counts(),
        (11, 3, 8)
    );
    assert_eq!(
        common::replay::<f32, _>("ancillary_vapor_density", vapor).counts(),
        (11, 3, 8)
    );
}

/// Route P: at `t = t_crit` each function returns the critical value, bit for bit.
#[test]
fn at_critical_temperature_the_value_is_the_critical_value() {
    let terms = [
        AncillaryTerm {
            n: 1.5_f64,
            t: 1.25,
        },
        AncillaryTerm {
            n: -0.4,
            t: 2.5,
        },
    ];
    let t_crit = 400.0_f64;
    let p_crit = 4.0e6_f64;
    let rho_crit = 5_000.0_f64;
    assert_eq!(
        ancillary_pressure(&terms, t_crit, p_crit, t_crit)
            .unwrap()
            .to_bits(),
        p_crit.to_bits()
    );
    assert_eq!(
        ancillary_liquid_density(&terms, t_crit, rho_crit, t_crit)
            .unwrap()
            .to_bits(),
        rho_crit.to_bits()
    );
    assert_eq!(
        ancillary_vapor_density(&terms, t_crit, rho_crit, t_crit)
            .unwrap()
            .to_bits(),
        rho_crit.to_bits()
    );
}

/// Route P: one term `n = 1`, `t = 1` makes the liquid density `rho_crit (2 - t / t_crit)`.
#[test]
fn one_term_liquid_density_is_the_linear_form() {
    let terms = [AncillaryTerm {
        n: 1.0_f64,
        t: 1.0,
    }];
    let t_crit = 400.0_f64;
    let rho_crit = 5_000.0_f64;
    let t = 300.0_f64;
    let got = ancillary_liquid_density(&terms, t_crit, rho_crit, t).unwrap();
    let want = rho_crit * (2.0 - t / t_crit);
    assert!(
        (got - want).abs() <= 4.0 * f64::EPSILON * (1.0 + want.abs()),
        "{got} {want}"
    );
}

/// The input checks name the first bad argument, in the order of the module doc.
#[test]
fn input_checks() {
    let bad_t = [AncillaryTerm {
        n: 1.0_f64,
        t: 0.0,
    }];
    assert!(matches!(
        ancillary_pressure(&bad_t, 400.0, 1.0e6, 300.0),
        Err(Error::InvalidInput { name: "t", .. })
    ));
    let bad_n = [AncillaryTerm {
        n: f64::NAN,
        t: 1.0,
    }];
    assert!(matches!(
        ancillary_liquid_density(&bad_n, 400.0, 5_000.0, 300.0),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    let terms = [AncillaryTerm {
        n: 1.0_f64,
        t: 1.0,
    }];
    assert!(matches!(
        ancillary_vapor_density(&terms, 400.0, 5_000.0, 401.0),
        Err(Error::InvalidInput { name: "t", .. })
    ));
    assert!(matches!(
        ancillary_pressure(&terms, 400.0, 0.0, 300.0),
        Err(Error::InvalidInput { name: "p_crit", .. })
    ));
    assert!(matches!(
        ancillary_liquid_density(&terms, 400.0, -1.0, 300.0),
        Err(Error::InvalidInput { name: "rho_crit", .. })
    ));
    assert!(matches!(
        ancillary_vapor_density(&terms, 400.0, -1.0, 300.0),
        Err(Error::InvalidInput { name: "rho_crit", .. })
    ));
}
