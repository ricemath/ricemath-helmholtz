//! The ideal-gas part `alpha0(delta, tau)` of the reduced Helmholtz energy and its
//! derivatives.
//!
//! Status: implemented (seed). Spec `spec/ideal.yaml`, tests `tests/ideal.rs`.
//!
//! `alpha0 = ln(delta) + a1 + a2 tau + c ln(tau) + sum n tau^t + sum v ln(1 - exp(-theta tau))`.
//!
//! Method (the order of operations is the one that the fixture tolerances were measured for,
//! `tools/oracle/mirror.py`):
//!
//! ```text
//! a = ln(delta) + a1 + a2 tau + c ln(tau);  a_t = a2 + c / tau;  a_tt = -(c / (tau tau))
//! each power term:   p = n powf(tau, t);  a += p;  a_t += t p / tau;  a_tt += t (t - 1) p / (tau tau)
//! each Planck-Einstein term:  x = theta tau;  q = exp(-x);  m = exp_m1(-x)   (m = q - 1 < 0)
//!     l = ln(-m) when x <= ln 2, else ln_1p(-q)        (ln(1 - exp(-x)) without cancellation)
//!     a += v l;  a_t += v theta (q / -m);  a_tt -= v theta theta (q / (m m))
//! a_d = 1 / delta;  a_dd = -(1 / (delta delta));  a_dt = 0
//! ```
//!
//! The forms with `q` and `m` stay finite and accurate for every `x > 0`: for small `x`
//! (`theta tau` near 0) `exp_m1` keeps the digits that `1 - exp(-x)` loses, and for large `x`
//! no `exp(x)` is formed, so nothing overflows (`q` underflows to 0).

use crate::error::{Error, check_finite, check_positive};
use crate::float::Float;
use crate::fluid::{Derivs, Ideal, PlanckEinstein};

/// Finds the ideal-gas part of a substance model and how it changes. Use it when you need to
/// combine energy contributions yourself.
///
/// The ideal-gas part `alpha0` and its derivatives at `(delta, tau)`.
///
/// Input rules (checked in this order): [`Ideal::check`]; `delta` and `tau` finite and
/// greater than 0. The method is in the module doc.
///
/// # How it fits
///
/// Add [`crate::residual::alphar`] for molecular interactions, or call [`crate::state::state`] to
/// obtain physical properties directly. Add [`crate::ideal::sinh_cosh_terms`] separately if your
/// ideal model includes them. Background reading: [Planck-Einstein
/// terms](https://en.wikipedia.org/wiki/Einstein_solid).
///
/// # Usage
///
/// Use for the dimensionless ideal Helmholtz part and plain partial derivatives.
/// Use [`crate::alphar`] for the residual part or [`crate::state()`] for SI properties.
/// Supply dimensionless, finite `delta = rho / rho_red > 0` and `tau = t_red / T > 0`;
/// [`Ideal::check`] validates coefficients (finite, with Planck-Einstein `theta > 0`).
/// Do not pass temperature as `tau`; unlike the residual part, `delta = 0` is invalid.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a bad field of `ideal` or a bad `delta` or `tau`;
/// [`Error::NoValue`] when a result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::{Ideal, alpha0};
/// let ideal = Ideal { a1: 0.0_f64, a2: 0.0, c: 2.5, power: &[], planck: &[] };
/// let d = alpha0(&ideal, 1.0, 1.0).unwrap();
/// assert_eq!(d.a, 0.0); // ln 1 + 2.5 ln 1
/// assert_eq!(d.a_t, 2.5);
/// assert_eq!(d.a_dd, -1.0);
/// ```
///
/// # See also
///
/// [`crate::alphar`] evaluates the residual contribution.
/// [`crate::state()`] combines both parts into dimensional properties.
/// # References
///
/// - Method: `docs/methods/ideal.md#alpha0`.
/// - Status: gap, listed in `docs/missing-citations.txt`.
/// - Span (2000), role see-also: not read; the locator is missing.
pub fn alpha0<T: Float>(ideal: &Ideal<'_, T>, delta: T, tau: T) -> Result<Derivs<T>, Error> {
    ideal.check()?;
    check_positive("delta", delta)?;
    check_positive("tau", tau)?;
    let tau2 = tau * tau;
    let mut a = delta.ln() + ideal.a1 + ideal.a2 * tau + ideal.c * tau.ln();
    let mut a_t = ideal.a2 + ideal.c / tau;
    let mut a_tt = -(ideal.c / tau2);
    for term in ideal.power {
        let p = term.n * tau.powf(term.t);
        a = a + p;
        a_t = a_t + term.t * p / tau;
        a_tt = a_tt + term.t * (term.t - T::ONE) * p / tau2;
    }
    let ln2 = T::from_f64(core::f64::consts::LN_2);
    for term in ideal.planck {
        let x = term.theta * tau;
        let q = (-x).exp();
        let m = (-x).exp_m1();
        let l = if x <= ln2 { (-m).ln() } else { (-q).ln_1p() };
        a = a + term.v * l;
        a_t = a_t + term.v * term.theta * (q / -m);
        a_tt = a_tt - term.v * term.theta * term.theta * (q / (m * m));
    }
    Derivs {
        a,
        a_d: T::ONE / delta,
        a_t,
        a_dd: -(T::ONE / (delta * delta)),
        a_dt: T::ZERO,
        a_tt,
    }
    .finite()
}

/// Finds extra ideal-gas energy terms used by some substance models. Add the result to the usual
/// ideal-gas part when your model calls for these terms. Use it when the caller model specifies
/// these extra ideal terms.
///
/// Generalized ideal terms `sum v ln(sinh(theta tau)) - sum v ln(cosh(theta tau))`.
///
/// # How it fits
///
/// Add this to [`crate::ideal::alpha0`] with [`crate::fluid::Derivs::plus`] when the caller's
/// ideal model specifies these extra terms. Background reading: [hyperbolic
/// functions](https://en.wikipedia.org/wiki/Hyperbolic_functions).
///
/// # Usage
///
/// Supply dimensionless `tau > 0` and caller-owned coefficients. Checks sinh then cosh
/// in slice order (`v` finite, `theta` finite and positive), then finite positive `tau`.
/// Adds terms in that same order; density derivatives are zero.
/// For `x = theta tau`, use `q = exp(-2x)`, `m = exp_m1(-2x)`:
/// `ln sinh x = x + l - ln 2`, with `l = ln(-m)` for `2x <= ln 2`,
/// otherwise `ln_1p(-q)`; `ln cosh x = x + ln_1p(q) - ln 2`.
/// Slopes use `(1+q)/(-m)` and `(-m)/(1+q)`; curvatures use
/// `4q/(m*m)` and `4q/((1+q)*(1+q))`. No positive exponential is formed.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first bad `v`, `theta`, or `tau`;
/// [`Error::NoValue`] when a result is not finite in the selected type.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::ideal::sinh_cosh_terms;
/// let d = sinh_cosh_terms::<f64>(&[], &[], 1.0).unwrap();
/// assert_eq!(d.a, 0.0);
/// ```
///
/// # See also
///
/// [`alpha0`] evaluates the standard ideal contribution; add these plain derivatives
/// to it when the caller's ideal model contains generalized terms.
/// # References
///
/// - Method: `docs/methods/ideal.md#sinh_cosh_terms`.
/// - Status: complete (derived).
pub fn sinh_cosh_terms<T: Float>(
    sinh: &[PlanckEinstein<T>],
    cosh: &[PlanckEinstein<T>],
    tau: T,
) -> Result<Derivs<T>, Error> {
    for term in sinh.iter().chain(cosh) {
        check_finite("v", term.v)?;
        check_positive("theta", term.theta)?;
    }
    check_positive("tau", tau)?;
    let ln2 = T::from_f64(core::f64::consts::LN_2);
    let four = T::from_f64(4.0);
    let (mut a, mut a_t, mut a_tt) = (T::ZERO, T::ZERO, T::ZERO);
    for (terms, is_sinh) in [(sinh, true), (cosh, false)] {
        for term in terms {
            let x = term.theta * tau;
            let twice = T::TWO * x;
            let q = (-twice).exp();
            let m = (-twice).exp_m1();
            let p = T::ONE + q;
            if is_sinh {
                let l = if twice <= ln2 {
                    (-m).ln()
                } else {
                    (-q).ln_1p()
                };
                a = a + term.v * (x + l - ln2);
                a_t = a_t + term.v * term.theta * (p / -m);
                a_tt = a_tt - term.v * term.theta * term.theta * (four * q / (m * m));
            } else {
                a = a - term.v * (x + q.ln_1p() - ln2);
                a_t = a_t - term.v * term.theta * (-m / p);
                a_tt = a_tt - term.v * term.theta * term.theta * (four * q / (p * p));
            }
        }
    }
    Derivs {
        a,
        a_d: T::ZERO,
        a_t,
        a_dd: T::ZERO,
        a_dt: T::ZERO,
        a_tt,
    }
    .finite()
}

#[rustfmt::skip]
#[path = "generated/ideal.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::alpha0;
    use crate::float::Float;
    use crate::fluid::{Ideal, PlanckEinstein};

    /// The Planck-Einstein term at large `x` (q underflows) is finite and tends to 0; at
    /// small `x` the value is close to `v ln(x)`.
    #[test]
    fn planck_einstein_limits() {
        let pe = [PlanckEinstein {
            v: 1.0_f64,
            theta: 1.0,
        }];
        let ideal = Ideal {
            a1: 0.0,
            a2: 0.0,
            c: 0.0,
            power: &[],
            planck: &pe,
        };
        let far = alpha0(&ideal, 1.0, 2000.0).unwrap();
        assert!(
            Float::abs(far.a) <= f64::MIN_POSITIVE && Float::abs(far.a_tt) <= f64::MIN_POSITIVE
        );
        let near = alpha0(&ideal, 1.0, 1e-12).unwrap();
        assert!(Float::abs(near.a - Float::ln(1e-12_f64)) < 1e-11);
    }
}
