//! Display forms and errors of the uncertain types.
use ricemath_helmholtz::Error;
use ricemath_helmholtz::uncertain::{
    Measured, Unavailable, Uncertain, UncertainError, Warning, WarningKind,
};

#[test]
fn display_forms() {
    let u = Uncertain {
        value: 1.5_f64,
        std_dev: 0.25,
        warning: None,
    };
    assert_eq!(u.to_string(), "1.5 +/- 0.25");
    let w = Uncertain {
        warning: Some(Warning {
            kind: WarningKind::NearLimit,
            input: "t",
        }),
        ..u
    };
    assert_eq!(w.to_string(), "1.5 +/- 0.25 (warning: near_limit: t)");
    assert_eq!(
        UncertainError::BadStdDev { input: "t" }.to_string(),
        "std_dev of input `t` is negative, infinite or NaN"
    );
    assert_eq!(
        UncertainError::BadStdDev { input: "" }.to_string(),
        "std_dev is negative, infinite or NaN"
    );
    assert_eq!(
        Unavailable { reason: "jump" }.to_string(),
        "unavailable: jump"
    );
    assert_eq!(
        UncertainError::BadCorrelation {
            reason: "is not symmetric"
        }
        .to_string(),
        "correlation matrix is not symmetric"
    );
}

#[test]
fn plain_error_converts_with_same_text() {
    let e = Error::NoValue { reason: "x" };
    let u: UncertainError = e.into();
    assert_eq!(u.to_string(), e.to_string());
    assert!(Measured::new(1.0_f32, f32::NAN).is_err());
}
