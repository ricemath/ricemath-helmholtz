//! The residual part `alphar(delta, tau)` of the reduced Helmholtz energy and its
//! derivatives: power (polynomial and exponential) terms, Gaussian bell-shaped terms and
//! non-analytic terms.
//!
//! Status: implemented (seed). Spec `spec/residual.yaml`, tests `tests/residual.rs`.
//!
//! Every function here accepts `delta = 0` (the limit values; the virial coefficients use
//! them) and needs `tau > 0`. A sum over a slice runs in slice order from 0; `alphar` is
//! `(power + gauss) + nonanalytic`, field by field. The order of operations below is the one
//! that the fixture tolerances were measured for (`tools/oracle/mirror.py`).
//!
//! Power term `(n, d, t, l, gamma)`, the expanded form that is valid at `delta = 0`:
//!
//! ```text
//! l = 0: g = 0, h = 0, e = 1;  l >= 1: dl = gamma powi(delta, l); g = l dl;
//!        h = l gamma powi(delta, l - 1); e = exp(-dl)
//! c = n powf(tau, t) e;  dd = powi(delta, d);  dd1 = powi(delta, d - 1)
//! a = c dd;  a_d = c (d dd1 - dd h)
//! a_dd = c (d2 + dd1 h (g - (2d - 1 + l)))   with d2 = d (d - 1) powi(delta, d - 2) for d >= 2, else 0
//! a_t = t a / tau;  a_dt = t a_d / tau;  a_tt = t (t - 1) a / (tau tau)
//! ```
//!
//! Gaussian term `(n, d, t, eta, beta, gamma, epsilon)`:
//!
//! ```text
//! de = delta - epsilon;  tg = tau - gamma;  c = n powf(tau, t) exp(-(eta de de) - beta tg tg)
//! dd = powi(delta, d);  dd1 = powi(delta, d - 1);  d2 as for the power term
//! a = c dd;  a_d = c (d dd1 - 2 eta de dd)
//! a_dd = c (d2 - 4 eta d de dd1 + (4 eta eta de de - 2 eta) dd)
//! f = t / tau - 2 beta tg;  a_t = a f;  a_dt = a_d f;  a_tt = a (f f - t / (tau tau) - 2 beta)
//! ```
//!
//! Non-analytic term `(n, a, b, beta, A, B, C, D)`; `u = (delta - 1)^2`, `e1 = 1 / (2 beta)`:
//!
//! ```text
//! dm = delta - 1; u = dm dm; tm = tau - 1; e1 = 0.5 / beta
//! ue1 = powf(u, e1); ue1m1 = powf(u, e1 - 1); ua1 = powf(u, a - 1)
//! theta = (1 - tau) + A ue1;  Dl = theta theta + B u ua1        (Dl = 0: Error::NoValue)
//! psi = exp(-(C u) - D tm tm)
//! P = A theta (2 / beta) ue1m1 + 2 B a ua1;  Dl_d = dm P
//! Dl_dd = P + 4 B a (a - 1) ua1 + 2 A A / (beta beta) powf(u, 2 e1 - 1) + A theta (4 / beta) (e1 - 1) ue1m1
//! db = powf(Dl, b); db1 = db / Dl; db2 = db1 / Dl
//! b_d = b db1 Dl_d;  b_dd = b (db1 Dl_dd + (b - 1) db2 Dl_d Dl_d)
//! b_t = -2 theta b db1;  b_tt = 2 b db1 + 4 theta theta b (b - 1) db2
//! b_dt = -(A b (2 / beta) db1 dm ue1m1) - 2 theta b (b - 1) db2 Dl_d
//! psi_d = -2 C dm psi;  psi_dd = (2 C u - 1) 2 C psi;  psi_t = -2 D tm psi
//! psi_tt = (2 D tm tm - 1) 2 D psi;  psi_mix = 4 C D dm tm psi
//! a    = n db delta psi
//! a_d  = n (db (psi + delta psi_d) + b_d delta psi)
//! a_t  = n delta (b_t psi + db psi_t)
//! a_dd = n (db (2 psi_d + delta psi_dd) + 2 b_d (psi + delta psi_d) + b_dd delta psi)
//! a_dt = n (db (psi_t + delta psi_mix) + delta b_d psi_t + b_t (psi + delta psi_d) + b_dt delta psi)
//! a_tt = n delta (b_tt psi + 2 b_t psi_t + db psi_tt)
//! ```
//!
//! The rules `a >= 1` and `beta <= 1/2` keep every power of `u` non-negative, so the forms are
//! finite at `delta = 1`. `Dl = 0` happens only at `delta = 1` and `tau = 1` exactly, where
//! the second derivatives are infinite: the term gives `Error::NoValue` there.

use crate::error::{Error, check_non_negative, check_positive};
use crate::float::Float;
use crate::fluid::{
    Derivs, GaussTerm, NonAnalyticTerm, PowerTerm, Residual, check_gauss_terms,
    check_nonanalytic_terms, check_power_terms,
};

fn check_point<T: Float>(delta: T, tau: T) -> Result<(), Error> {
    check_non_negative("delta", delta)?;
    check_positive("tau", tau)
}

/// `d (d - 1) delta^(d - 2)` for `d >= 2`, else 0.
fn second_power<T: Float>(d: u32, delta: T) -> T {
    if d >= 2 {
        T::from_u32(d) * T::from_u32(d - 1) * delta.powi(d - 2)
    } else {
        T::ZERO
    }
}

fn power_one<T: Float>(term: &PowerTerm<T>, delta: T, tau: T) -> Derivs<T> {
    let (g, h, e) = if term.l == 0 {
        (T::ZERO, T::ZERO, T::ONE)
    } else {
        let l = T::from_u32(term.l);
        let dl = term.gamma * delta.powi(term.l);
        (l * dl, l * term.gamma * delta.powi(term.l - 1), (-dl).exp())
    };
    let d = T::from_u32(term.d);
    let c = term.n * tau.powf(term.t) * e;
    let dd = delta.powi(term.d);
    let dd1 = delta.powi(term.d - 1);
    let a = c * dd;
    let a_d = c * (d * dd1 - dd * h);
    let shift = T::TWO * d - T::ONE + T::from_u32(term.l);
    let a_dd = c * (second_power(term.d, delta) + dd1 * h * (g - shift));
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

fn gauss_one<T: Float>(term: &GaussTerm<T>, delta: T, tau: T) -> Derivs<T> {
    let de = delta - term.epsilon;
    let tg = tau - term.gamma;
    let eta = term.eta;
    let c = term.n * tau.powf(term.t) * (-(eta * de * de) - term.beta * tg * tg).exp();
    let d = T::from_u32(term.d);
    let dd = delta.powi(term.d);
    let dd1 = delta.powi(term.d - 1);
    let two = T::TWO;
    let four = T::from_f64(4.0);
    let a = c * dd;
    let a_d = c * (d * dd1 - two * eta * de * dd);
    let a_dd = c
        * (second_power(term.d, delta) - four * eta * d * de * dd1
            + (four * eta * eta * de * de - two * eta) * dd);
    let f = term.t / tau - two * term.beta * tg;
    Derivs {
        a,
        a_d,
        a_t: a * f,
        a_dd,
        a_dt: a_d * f,
        a_tt: a * (f * f - term.t / (tau * tau) - two * term.beta),
    }
}

/// The derivatives of `Delta^b` of a non-analytic term.
struct DeltaB<T> {
    db: T,
    b_d: T,
    b_dd: T,
    b_t: T,
    b_tt: T,
    b_dt: T,
}

fn delta_b<T: Float>(term: &NonAnalyticTerm<T>, delta: T, tau: T) -> Result<DeltaB<T>, Error> {
    let (two, four) = (T::TWO, T::from_f64(4.0));
    let (a, b, beta, big_a, big_b) = (term.a, term.b, term.beta, term.big_a, term.big_b);
    let dm = delta - T::ONE;
    let u = dm * dm;
    let e1 = T::HALF / beta;
    let ue1 = u.powf(e1);
    let ue1m1 = u.powf(e1 - T::ONE);
    let ua1 = u.powf(a - T::ONE);
    let theta = (T::ONE - tau) + big_a * ue1;
    let dl = theta * theta + big_b * u * ua1;
    if dl <= T::ZERO {
        return Err(Error::NoValue {
            reason: "Delta = 0 (delta = 1 and tau = 1): the second derivatives are infinite",
        });
    }
    let p = big_a * theta * (two / beta) * ue1m1 + two * big_b * a * ua1;
    let dl_d = dm * p;
    let dl_dd = p
        + four * big_b * a * (a - T::ONE) * ua1
        + two * big_a * big_a / (beta * beta) * u.powf(two * e1 - T::ONE)
        + big_a * theta * (four / beta) * (e1 - T::ONE) * ue1m1;
    let db = dl.powf(b);
    let db1 = db / dl;
    let db2 = db1 / dl;
    let bm1 = b - T::ONE;
    Ok(DeltaB {
        db,
        b_d: b * db1 * dl_d,
        b_dd: b * (db1 * dl_dd + bm1 * db2 * dl_d * dl_d),
        b_t: -two * theta * b * db1,
        b_tt: two * b * db1 + four * theta * theta * b * bm1 * db2,
        b_dt: -(big_a * b * (two / beta) * db1 * dm * ue1m1) - two * theta * b * bm1 * db2 * dl_d,
    })
}

fn nonanalytic_one<T: Float>(
    term: &NonAnalyticTerm<T>,
    delta: T,
    tau: T,
) -> Result<Derivs<T>, Error> {
    let x = delta_b(term, delta, tau)?;
    let (two, four) = (T::TWO, T::from_f64(4.0));
    let (c, d, n) = (term.big_c, term.big_d, term.n);
    let dm = delta - T::ONE;
    let u = dm * dm;
    let tm = tau - T::ONE;
    let psi = (-(c * u) - d * tm * tm).exp();
    let psi_d = -two * c * dm * psi;
    let psi_dd = (two * c * u - T::ONE) * two * c * psi;
    let psi_t = -two * d * tm * psi;
    let psi_tt = (two * d * tm * tm - T::ONE) * two * d * psi;
    let psi_mix = four * c * d * dm * tm * psi;
    let db = x.db;
    Ok(Derivs {
        a: n * db * delta * psi,
        a_d: n * (db * (psi + delta * psi_d) + x.b_d * delta * psi),
        a_t: n * delta * (x.b_t * psi + db * psi_t),
        a_dd: n
            * (db * (two * psi_d + delta * psi_dd)
                + two * x.b_d * (psi + delta * psi_d)
                + x.b_dd * delta * psi),
        a_dt: n
            * (db * (psi_t + delta * psi_mix)
                + delta * x.b_d * psi_t
                + x.b_t * (psi + delta * psi_d)
                + x.b_dt * delta * psi),
        a_tt: n * delta * (x.b_tt * psi + two * x.b_t * psi_t + db * psi_tt),
    })
}

/// The sum of the power (polynomial and exponential) terms and its derivatives.
///
/// Input rules (in this order): the term rules of [`PowerTerm`]; `delta` finite and at least 0;
/// `tau` finite and greater than 0. The method is in the module doc.
///
/// # Usage
///
/// Use for this term kind alone and plain dimensionless partial derivatives.
/// Use [`alphar`] to include every residual term kind instead when needed.
/// Supply finite dimensionless `delta = rho / rho_red >= 0`, `tau = t_red / T > 0`.
/// Zero density gives the virial limit; do not substitute temperature for `tau`.
/// Power terms need finite `n, t`, `1 <= d <= 64`, `l <= 64`,
/// and finite `gamma > 0` when `l > 0` (unused when `l = 0`).
///
/// # Errors
///
/// [`Error::InvalidInput`] (the field name of the first bad term, or `delta`, `tau`);
/// [`Error::NoValue`] when a result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::{PowerTerm, power_terms};
/// let terms = [PowerTerm { n: 2.0_f64, d: 2, t: 1.0, l: 0, gamma: 0.0 }];
/// let r = power_terms(&terms, 0.5, 2.0).unwrap(); // 2 delta^2 tau
/// assert_eq!(r.a, 1.0);
/// assert_eq!(r.a_d, 4.0);
/// assert_eq!(r.a_dd, 8.0);
/// assert_eq!(r.a_tt, 0.0);
/// ```
///
/// # See also
///
/// [`gauss_terms`] evaluates bell-shaped terms; [`alphar`] sums all term kinds.
pub fn power_terms<T: Float>(terms: &[PowerTerm<T>], delta: T, tau: T) -> Result<Derivs<T>, Error> {
    check_power_terms(terms)?;
    check_point(delta, tau)?;
    terms
        .iter()
        .fold(Derivs::zero(), |s, term| {
            s.plus(power_one(term, delta, tau))
        })
        .finite()
}

/// The sum of the Gaussian bell-shaped terms and its derivatives.
///
/// Input rules (in this order): the term rules of [`GaussTerm`]; `delta` finite and at least
/// 0; `tau` finite and greater than 0. The method is in the module doc.
///
/// # Usage
///
/// Use for this term kind alone and plain dimensionless partial derivatives.
/// Use [`alphar`] to include every residual term kind instead when needed.
/// Supply finite dimensionless `delta = rho / rho_red >= 0`, `tau = t_red / T > 0`.
/// Zero density gives the virial limit; do not substitute temperature for `tau`.
/// Gaussian terms need finite fields, `1 <= d <= 64`, and `eta, beta >= 0`.
/// For very small bell tails, prefer `f64`: some `f32` reference rows underflow.
///
/// # Errors
///
/// [`Error::InvalidInput`] (the field name of the first bad term, or `delta`, `tau`);
/// [`Error::NoValue`] when a result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::{GaussTerm, gauss_terms};
/// let terms = [GaussTerm { n: 1.0_f64, d: 1, t: 0.0, eta: 1.0, beta: 1.0, gamma: 1.0, epsilon: 1.0 }];
/// let r = gauss_terms(&terms, 1.0, 1.0).unwrap(); // at the center of the bell
/// assert_eq!(r.a, 1.0);
/// assert_eq!(r.a_t, 0.0);
/// ```
///
/// # See also
///
/// [`power_terms`] evaluates polynomial/exponential terms; [`alphar`] sums all kinds.
pub fn gauss_terms<T: Float>(terms: &[GaussTerm<T>], delta: T, tau: T) -> Result<Derivs<T>, Error> {
    check_gauss_terms(terms)?;
    check_point(delta, tau)?;
    terms
        .iter()
        .fold(Derivs::zero(), |s, term| {
            s.plus(gauss_one(term, delta, tau))
        })
        .finite()
}

/// The sum of the non-analytic terms and its derivatives.
///
/// Input rules (in this order): the term rules of [`NonAnalyticTerm`]; `delta` finite and at
/// least 0; `tau` finite and greater than 0. The method is in the module doc.
///
/// # Usage
///
/// Use for this term kind alone and plain dimensionless partial derivatives.
/// Use [`alphar`] to include every residual term kind instead when needed.
/// Supply finite dimensionless `delta = rho / rho_red >= 0`, `tau = t_red / T > 0`.
/// Zero density gives the virial limit; do not substitute temperature for `tau`.
/// Terms need finite fields, `a >= 1`, `b > 0`, `0 < beta <= 1/2`, and `A,B,C,D > 0`.
/// Avoid `delta = tau = 1` (`Delta = 0`); prefer `f64` for small tails lost in `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] (the field name of the first bad term, or `delta`, `tau`);
/// [`Error::NoValue`] at `delta = 1` and `tau = 1` exactly (`Delta = 0`), or when a result
/// is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::{NonAnalyticTerm, nonanalytic_terms};
/// let terms = [NonAnalyticTerm {
///     n: -0.01_f64, a: 3.5, b: 0.9, beta: 0.3, big_a: 0.3, big_b: 0.2, big_c: 30.0, big_d: 600.0,
/// }];
/// assert!(nonanalytic_terms(&terms, 1.0, 1.0).is_err()); // the critical point of the term
/// let r = nonanalytic_terms(&terms, 0.0, 1.0).unwrap();
/// assert_eq!(r.a, 0.0); // the factor delta
/// ```
///
/// # See also
///
/// [`gauss_terms`] evaluates smooth bell terms; [`alphar`] sums all term kinds.
pub fn nonanalytic_terms<T: Float>(
    terms: &[NonAnalyticTerm<T>],
    delta: T,
    tau: T,
) -> Result<Derivs<T>, Error> {
    check_nonanalytic_terms(terms)?;
    check_point(delta, tau)?;
    let mut sum = Derivs::zero();
    for term in terms {
        sum = sum.plus(nonanalytic_one(term, delta, tau)?);
    }
    sum.finite()
}

/// The residual part `alphar` and its derivatives: `(power + gauss) + nonanalytic`.
///
/// Input rules (in this order): [`Residual::check`]; `delta` finite and at least 0; `tau`
/// finite and greater than 0.
///
/// # Usage
///
/// Use for the complete residual part and plain dimensionless partial derivatives.
/// Use [`crate::state()`] for dimensional thermodynamic properties instead when needed.
/// Supply finite dimensionless `delta = rho / rho_red >= 0`, `tau = t_red / T > 0`.
/// Zero density gives the virial limit; do not substitute temperature for `tau`.
/// Coefficients must pass [`Residual::check`]. With non-analytic terms, avoid
/// `delta = tau = 1`; prefer `f64` for small tails lost in `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a coefficient outside [`Residual::check`] rules,
/// non-finite or negative `delta`, or non-finite or non-positive `tau`.
/// [`Error::NoValue`] for non-finite results or `Delta = 0` in a non-analytic term.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::{PowerTerm, Residual, alphar};
/// let power = [PowerTerm { n: -1.0_f64, d: 1, t: 1.0, l: 0, gamma: 0.0 }];
/// let res = Residual { power: &power, gauss: &[], nonanalytic: &[] };
/// // the second virial coefficient times rho_red is alphar_delta at delta = 0
/// assert_eq!(alphar(&res, 0.0, 2.0).unwrap().a_d, -2.0);
/// ```
///
/// # See also
///
/// [`crate::alpha0`] supplies the ideal contribution; [`crate::state()`] gives SI properties.
pub fn alphar<T: Float>(res: &Residual<'_, T>, delta: T, tau: T) -> Result<Derivs<T>, Error> {
    res.check()?;
    check_point(delta, tau)?;
    let p = power_terms(res.power, delta, tau)?;
    let g = gauss_terms(res.gauss, delta, tau)?;
    let n = nonanalytic_terms(res.nonanalytic, delta, tau)?;
    p.plus(g).plus(n).finite()
}

/// A GERG-2008 exponential-Gaussian residual term
/// `n delta^d tau^t exp(-eta (delta - epsilon)^2 - beta (delta - gamma))`.
///
/// All fields are dimensionless. The second exponent is linear in `delta`; [`GaussTerm`]
/// has a `tau` bell there instead.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::residual::GergTerm;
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

/// Sum GERG-2008 exponential-Gaussian terms: `alphar` and its `delta` and `tau` derivatives
/// up to second order, in slice order.
///
/// Each term is `n delta^d tau^t exp(-eta (delta - epsilon)^2 - beta (delta - gamma))`, the
/// form of the GERG-2008 departure functions. With `w = -2 eta (delta - epsilon) - beta` and
/// `c` the term without `delta^d`: `a_d = c (d delta^(d-1) + delta^d w)` and
/// `a_dd = c (d (d-1) delta^(d-2) + 2 d delta^(d-1) w + delta^d (w^2 - 2 eta))`.
/// The polynomial and exponential GERG-2008 terms are [`PowerTerm`] (`gamma = 1`).
///
/// Citation: O. Kunz and W. Wagner, J. Chem. Eng. Data 57 (2012) 3032 (GERG-2008). The form
/// is written from recall; the paper was not read and no locator is given.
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
/// use ricemath_helmholtz::residual::{GergTerm, gerg_terms};
/// // made-up term, evaluated where both parts of the exponent are 0
/// let term = GergTerm { n: 1.0_f64, d: 1, t: 0.0, eta: 1.0, epsilon: 0.5, beta: 1.0, gamma: 0.5 };
/// let r = gerg_terms(&[term], 0.5, 1.0).unwrap();
/// assert_eq!(r.a, 0.5);
/// assert_eq!(r.a_d, 0.5); // 1 - delta * beta
/// ```
///
/// # See also
///
/// [`gauss_terms`] evaluates bell terms in `delta` and `tau`; [`power_terms`] the
/// polynomial and exponential terms.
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

/// A residual term `n delta^d tau^t exp(-gd delta^ld) exp(-gt tau^lt)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoubleExpTerm<T> {
    /// Finite coefficient.
    pub n: T,
    /// Density power in `1..=64`.
    pub d: u32,
    /// Finite temperature power.
    pub t: T,
    /// Density damping power in `1..=64`.
    pub ld: u32,
    /// Finite positive density damping coefficient.
    pub gd: T,
    /// Positive temperature damping power.
    pub lt: u32,
    /// Finite positive temperature damping coefficient.
    pub gt: T,
}

/// Sum double-exponential terms and their six plain partial derivatives in slice order.
///
/// The density factor uses the expanded power-term method with temperature power zero.
/// For `g = tau^t exp(-gt tau^lt)`, let `u = t/tau - gt lt tau^(lt-1)`;
/// then `g_t = g u` and `g_tt = g (u^2 - t/tau^2 - gt lt (lt-1) tau^(lt-2))`.
/// Multiply the independent factors to obtain each derivative, including at `delta = 0`.
///
/// # Usage
///
/// Supply finite `n, t`, `d, ld` in `1..=64`, positive `lt`, finite positive `gd, gt`,
/// finite `delta >= 0` and finite `tau > 0`. An empty slice gives zero derivatives.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first bad term field, then `delta` or `tau`.
/// [`Error::NoValue`] indicates a nonfinite result in the chosen precision.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::residual::{DoubleExpTerm, double_exp_terms};
/// let term = DoubleExpTerm { n: 1.0_f64, d: 1, t: 0.0, ld: 1, gd: 1.0, lt: 1, gt: 1.0 };
/// let r = double_exp_terms(&[term], 0.0, 1.0).unwrap();
/// assert_eq!(r.a, 0.0);
/// assert!(r.a_d > 0.0);
/// ```
///
/// # See also
///
/// [`power_terms`] evaluates density-damped terms. [`alphar`] sums the original term kinds.
pub fn double_exp_terms<T: Float>(
    terms: &[DoubleExpTerm<T>],
    delta: T,
    tau: T,
) -> Result<Derivs<T>, Error> {
    for term in terms {
        crate::error::check_finite("n", term.n)?;
        crate::error::check_rule("d", (1..=64).contains(&term.d), "must be in 1..=64")?;
        crate::error::check_finite("t", term.t)?;
        crate::error::check_rule("ld", (1..=64).contains(&term.ld), "must be in 1..=64")?;
        check_positive("gd", term.gd)?;
        crate::error::check_rule("lt", term.lt > 0, "must be greater than 0")?;
        check_positive("gt", term.gt)?;
    }
    check_point(delta, tau)?;
    let mut sum = Derivs::zero();
    for term in terms {
        let p = power_one(
            &PowerTerm {
                n: term.n,
                d: term.d,
                t: T::ZERO,
                l: term.ld,
                gamma: term.gd,
            },
            delta,
            tau,
        );
        let lt = T::from_u32(term.lt);
        let g = tau.powf(term.t) * (-term.gt * tau.powf(lt)).exp();
        let u = term.t / tau - term.gt * lt * tau.powf(lt - T::ONE);
        let g_t = g * u;
        let g_tt = g
            * (u * u - term.t / (tau * tau) - term.gt * lt * (lt - T::ONE) * tau.powf(lt - T::TWO));
        sum = sum.plus(Derivs {
            a: p.a * g,
            a_d: p.a_d * g,
            a_t: p.a * g_t,
            a_dd: p.a_dd * g,
            a_dt: p.a_d * g_t,
            a_tt: p.a * g_tt,
        });
    }
    sum.finite()
}
