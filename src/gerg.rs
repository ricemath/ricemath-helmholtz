//! GERG-2008 exponential-Gaussian residual terms. Spec `spec/gerg_terms.yaml`, tests
//! `tests/gerg_terms.rs`. Rust crate only.

use crate::error::{Error, check_non_negative};
use crate::float::Float;
use crate::fluid::Derivs;
use crate::residual::{check_point, second_power};

/// A GERG-2008 exponential-Gaussian residual term
/// `n delta^d tau^t exp(-eta (delta - epsilon)^2 - beta (delta - gamma))`.
///
/// All fields are dimensionless. The second exponent is linear in `delta`; [`crate::GaussTerm`]
/// has a `tau` bell there instead.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::gerg::GergTerm;
/// let term = GergTerm { n: 1.0_f64, d: 1, t: 0.5, eta: 1.0, epsilon: 0.5, beta: 0.25, gamma: 0.5 };
/// assert_eq!(term.d, 1);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GergTerm<T> {
    /// Finite coefficient.
    pub n: T,
    /// Density power in `1..=64`.
    pub d: u32,
    /// Finite temperature power.
    pub t: T,
    /// Finite quadratic damping coefficient, at least 0.
    pub eta: T,
    /// Finite center of the quadratic part.
    pub epsilon: T,
    /// Finite linear damping coefficient, at least 0.
    pub beta: T,
    /// Finite offset of the linear part.
    pub gamma: T,
}

fn gerg_one<T: Float>(term: &GergTerm<T>, delta: T, tau: T) -> Derivs<T> {
    let de = delta - term.epsilon;
    let eta = term.eta;
    // w is the delta derivative of the exponent
    let w = -(T::TWO * eta * de) - term.beta;
    let c = term.n * tau.powf(term.t) * (-(eta * de * de) - term.beta * (delta - term.gamma)).exp();
    let d = T::from_u32(term.d);
    let dd = delta.powi(term.d);
    let dd1 = delta.powi(term.d - 1);
    let a = c * dd;
    let a_d = c * (d * dd1 + dd * w);
    let a_dd =
        c * (second_power(term.d, delta) + T::TWO * d * dd1 * w + dd * (w * w - T::TWO * eta));
    let t = term.t;
    Derivs {
        a,
        a_d,
        a_t: t * a / tau,
        a_dd,
        a_dt: t * a_d / tau,
        a_tt: t * (t - T::ONE) * a / (tau * tau),
    }
}

/// Finds the contribution of one special kind of bell-shaped term to energy and its rates of
/// change. Use it when your model has terms of this kind.
///
/// Sum GERG-2008 exponential-Gaussian terms: `alphar` and its `delta` and `tau` derivatives
/// up to second order, in slice order.
///
/// Each term is `n delta^d tau^t exp(-eta (delta - epsilon)^2 - beta (delta - gamma))`, the
/// form of the GERG-2008 departure functions.
///
/// Citation: O. Kunz and W. Wagner, J. Chem. Eng. Data 57 (2012) 3032 (GERG-2008). The form
/// is written from recall; the paper was not read and no locator is given.
///
/// # How it fits
///
/// [`crate::mixture::departure`] uses this term kind for pair interactions. Use
/// [`crate::residual::gauss_terms`] for the different bell form in the ordinary residual model.
/// Background reading: [product rule](https://en.wikipedia.org/wiki/Product_rule).
///
/// # Usage
///
/// Units: `alphar` and all derivatives are dimensionless; `tau = T_r / T`,
/// `delta = rho / rho_r`. Valid range: finite `delta >= 0`, finite `tau > 0`; finite
/// `n, t, epsilon, gamma`; finite `eta, beta >= 0`; `d` in `1..=64`. The crate ships no
/// coefficients. An empty slice gives zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first bad term field, then `delta` or `tau`.
/// [`Error::NoValue`] indicates a nonfinite result in the chosen precision.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::gerg::{GergTerm, gerg_terms};
/// // made-up term, evaluated where both parts of the exponent are 0
/// let term = GergTerm { n: 1.0_f64, d: 1, t: 0.0, eta: 1.0, epsilon: 0.5, beta: 1.0, gamma: 0.5 };
/// let r = gerg_terms(&[term], 0.5, 1.0).unwrap();
/// assert_eq!(r.a, 0.5);
/// assert_eq!(r.a_d, 0.5); // 1 - delta * beta
/// ```
///
/// # See also
///
/// [`crate::power_terms`] (GERG-2008 polynomial and exponential terms), [`crate::gauss_terms`].
pub fn gerg_terms<T: Float>(terms: &[GergTerm<T>], delta: T, tau: T) -> Result<Derivs<T>, Error> {
    for term in terms {
        crate::error::check_finite("n", term.n)?;
        crate::error::check_rule("d", (1..=64).contains(&term.d), "must be in 1..=64")?;
        crate::error::check_finite("t", term.t)?;
        check_non_negative("eta", term.eta)?;
        crate::error::check_finite("epsilon", term.epsilon)?;
        check_non_negative("beta", term.beta)?;
        crate::error::check_finite("gamma", term.gamma)?;
    }
    check_point(delta, tau)?;
    terms
        .iter()
        .fold(Derivs::zero(), |s, term| s.plus(gerg_one(term, delta, tau)))
        .finite()
}

#[rustfmt::skip]
#[path = "generated/gerg.rs"]
mod forms;
pub use forms::*;
