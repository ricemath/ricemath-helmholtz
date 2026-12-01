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

use crate::error::{Error, check_positive};
use crate::float::Float;
use crate::fluid::{Derivs, Ideal};

/// The ideal-gas part `alpha0` and its derivatives at `(delta, tau)`.
///
/// Input rules (checked in this order): [`Ideal::check`]; `delta` and `tau` finite and
/// greater than 0. The method is in the module doc.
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
