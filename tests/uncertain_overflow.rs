//! An overflow in the combined standard deviation gives the true value or an error, never 0.

use ricemath_helmholtz::uncertain::propagate;

#[test]
fn large_slope_with_zero_deviation_gives_the_true_value() {
    // The term for the first input is 1e200 * 0 * 1e200 * 0 = 0 and is skipped; the rest is 1.
    let s = propagate(&[1e200, 1.0], &[0.0, 1.0], None).unwrap_or(f64::NAN);
    assert_eq!(s, 1.0);
}

#[test]
fn two_large_slopes_with_negative_correlation_do_not_give_zero() {
    // Plain sum: inf + inf - inf = NaN. The scaled sum gives m * sqrt(1) = 1e200.
    let r = [[1.0, -0.5], [-0.5, 1.0]];
    let s = propagate(&[1e200, 1e200], &[1.0, 1.0], Some(&r)).unwrap_or(f64::NAN);
    assert_ne!(s, 0.0);
    assert!(((s - 1e200) / 1e200).abs() < 1e-12, "got {s}");
}

#[test]
fn ordinary_case_is_unchanged() {
    let s = propagate(&[3.0, 4.0], &[1.0, 1.0], None).unwrap_or(f64::NAN);
    assert!((s - 5.0).abs() < 1e-12);
}

#[test]
fn unrepresentable_overflow_is_an_error_not_zero() {
    // The largest |slope * deviation| is infinite, so the result is an error.
    let r = [[1.0, -0.5], [-0.5, 1.0]];
    let result = propagate(&[1e300, 1e300], &[1e300, 1e300], Some(&r));
    assert!(result.is_err());
}
