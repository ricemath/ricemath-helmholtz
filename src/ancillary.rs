//! Ancillary equations: the vapor pressure and the saturated liquid and vapor densities as
//! sums of powers of `theta = 1 - T / t_crit`. They give start values for the saturation
//! solvers; they are fits, not the equation of state.
//!
//! Status: implemented. Row `ANCILLARY-EQUATIONS`. Spec `spec/ancillary.yaml`, tests
//! `tests/ancillary.rs`. `t`, `t_crit` in K; `p_crit` in Pa; `rho_crit` in mol/m^3.
//!
//! ```text
//! pub fn ancillary_pressure<T: Float>(terms: &[AncillaryTerm<T>], t_crit: T, p_crit: T, t: T) -> Result<T, Error>
//! pub fn ancillary_liquid_density<T: Float>(terms: &[AncillaryTerm<T>], t_crit: T, rho_crit: T, t: T) -> Result<T, Error>
//! pub fn ancillary_vapor_density<T: Float>(terms: &[AncillaryTerm<T>], t_crit: T, rho_crit: T, t: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture (arguments; output) |
//! |---|---|---|
//! | `spec/ancillary.yaml` | the three | `<function> (set, t_crit, x_crit, t)`: the value (`x_crit` is `p_crit` or `rho_crit`) |
//!
//! Input rules (checked first, in this order): each term: `n` finite (name `n`), `t` finite
//! and greater than 0 (name `t`); `t_crit` finite and greater than 0 (`t_crit`); `p_crit` or
//! `rho_crit` finite and greater than 0 (its name); `t` finite, greater than 0 and at most
//! `t_crit` (`t`). A result that is not finite: `Error::NoValue`.
//!
//! Method (keep it and its order of operations: the tolerance factors were measured for it
//! with a float mirror, `tools/oracle/mirror.py`):
//!
//! ```text
//! theta = (t_crit - t) / t_crit       (not 1 - t / t_crit: near t_crit it keeps the digits)
//! s = 0; for each term in slice order: s = s + n powf(theta, term.t)
//! ancillary_pressure:        p_crit exp(t_crit / t s)
//! ancillary_liquid_density:  rho_crit (1 + s)
//! ancillary_vapor_density:   rho_crit exp(s)
//! ```

use crate::error::{Error, check_finite, check_positive, check_rule};
use crate::float::Float;
use crate::fluid::AncillaryTerm;
use crate::uncertain::{
    Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning, WarningKind, propagate,
};

// Checks in module-doc order, then sums powers or their theta derivatives.
fn sum_of_powers<T: Float>(
    terms: &[AncillaryTerm<T>],
    t_crit: T,
    x_crit: T,
    x_name: &'static str,
    t: T,
    derivative: bool,
) -> Result<T, Error> {
    for term in terms {
        check_finite("n", term.n)?;
        check_positive("t", term.t)?;
    }
    check_positive("t_crit", t_crit)?;
    check_positive(x_name, x_crit)?;
    check_rule(
        "t",
        t.is_finite() && t > T::ZERO && t <= t_crit,
        "must be finite, greater than 0 and at most t_crit",
    )?;
    let theta = (t_crit - t) / t_crit;
    let mut s = T::ZERO;
    for term in terms {
        s = s + if derivative {
            term.n * term.t * theta.powf(term.t - T::ONE)
        } else {
            term.n * theta.powf(term.t)
        };
    }
    Ok(s)
}

fn finite_value<T: Float>(value: T) -> Result<T, Error> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(Error::NoValue {
            reason: "the ancillary value is not a finite value of the type",
        })
    }
}

/// Estimates boiling pressure from your fitted coefficients. Use it for a quick estimate or a
/// starting value for a saturation solver.
///
/// The vapor pressure from the ancillary equation.
///
/// `ln(p / p_crit) = (t_crit / t) * sum n theta^t` with
/// `theta = (t_crit - t) / t_crit`, so `p = p_crit exp((t_crit / t) s)`.
///
/// Input rules (checked in this order): each term, `n` finite and `t` finite and greater
/// than 0; `t_crit` finite and greater than 0; `p_crit` finite and greater than 0; `t`
/// finite, greater than 0 and at most `t_crit`. The method is in the module doc.
///
/// # How it fits
///
/// Use this for an estimate, or combine it with density fits through
/// [`crate::saturation_p::saturation_p_from_ancillary`].
/// [`crate::ancillary::ancillary_pressure_dt`] gives the fit's temperature slope. Background
/// reading: [exponential function](https://en.wikipedia.org/wiki/Exponential_function).
///
/// # Usage
///
/// Use a caller-supplied fit for pressure in Pa, often as a saturation start.
/// Use [`crate::saturation_t`] for equilibrium from the equation of state instead.
/// Temperatures are in K: finite `0 < t <= t_crit`; finite `p_crit > 0`
/// is in Pa. Each dimensionless term has finite `n` and finite exponent `t > 0`.
/// Do not confuse a term's exponent `t` with temperature; do not extrapolate above `t_crit`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first bad field (`n`, `t`, `t_crit` or `p_crit`);
/// [`Error::NoValue`] when the pressure is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::{AncillaryTerm, ancillary_pressure};
/// // a made-up one-term fit (no real fluid)
/// let terms = [AncillaryTerm { n: -4.0_f64, t: 1.5 }];
/// let p = ancillary_pressure(&terms, 250.0, 2.0e6, 250.0).unwrap();
/// assert_eq!(p.to_bits(), 2.0e6_f64.to_bits());
/// let below = ancillary_pressure(&terms, 250.0, 2.0e6, 180.0).unwrap();
/// assert!(below > 0.0 && below < 2.0e6);
/// ```
///
/// # See also
///
/// [`crate::saturation_t`] solves the EOS for pressure and both densities.
/// # References
///
/// - Method: `docs/methods/ancillary.md#ancillary_pressure`.
/// - Status: complete (definition).
pub fn ancillary_pressure<T: Float>(
    terms: &[AncillaryTerm<T>],
    t_crit: T,
    p_crit: T,
    t: T,
) -> Result<T, Error> {
    let s = sum_of_powers(terms, t_crit, p_crit, "p_crit", t, false)?;
    finite_value(p_crit * (t_crit / t * s).exp())
}

/// Estimates boiling liquid density from your fitted coefficients. Use it for a quick estimate or
/// a starting value for a saturation solver.
///
/// The saturated liquid density from the ancillary equation.
///
/// `rho_l / rho_crit = 1 + sum n theta^t` with `theta = (t_crit - t) / t_crit`.
///
/// Input rules (checked in this order): each term, `n` finite and `t` finite and greater
/// than 0; `t_crit` finite and greater than 0; `rho_crit` finite and greater than 0; `t`
/// finite, greater than 0 and at most `t_crit`. The method is in the module doc.
///
/// # How it fits
///
/// Use it with [`crate::ancillary::ancillary_vapor_density`] to start
/// [`crate::critical::saturation_t_from_ancillary`].
/// [`crate::ancillary::ancillary_liquid_density_dt`] gives the fitted slope. Background reading:
/// [addition](https://en.wikipedia.org/wiki/Addition).
///
/// # Usage
///
/// Use a caller-supplied fit for liquid density in mol/m^3, often as a saturation start.
/// Use [`crate::saturation_t`] for equilibrium from the equation of state instead.
/// Temperatures are in K: finite `0 < t <= t_crit`; finite `rho_crit > 0`
/// is in mol/m^3. Each dimensionless term has finite `n` and finite exponent `t > 0`.
/// Do not confuse a term's exponent `t` with temperature; do not extrapolate above `t_crit`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first bad field (`n`, `t`, `t_crit` or `rho_crit`);
/// [`Error::NoValue`] when the density is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::{AncillaryTerm, ancillary_liquid_density};
/// // a made-up one-term fit (no real fluid): n = 1, t = 1 is rho_crit * (2 - t / t_crit)
/// let terms = [AncillaryTerm { n: 1.0_f64, t: 1.0 }];
/// let rho = ancillary_liquid_density(&terms, 250.0, 800.0, 125.0).unwrap();
/// let want = 800.0_f64 * (2.0 - 125.0 / 250.0);
/// assert!((rho - want).abs() <= 4.0 * f64::EPSILON * want);
/// ```
///
/// # See also
///
/// [`crate::ancillary_vapor_density`] fits the vapor density.
/// # References
///
/// - Method: `docs/methods/ancillary.md#ancillary_liquid_density`.
/// - Status: complete (definition).
pub fn ancillary_liquid_density<T: Float>(
    terms: &[AncillaryTerm<T>],
    t_crit: T,
    rho_crit: T,
    t: T,
) -> Result<T, Error> {
    let s = sum_of_powers(terms, t_crit, rho_crit, "rho_crit", t, false)?;
    finite_value(rho_crit * (T::ONE + s))
}

/// Estimates boiling vapor density from your fitted coefficients. Use it for a quick estimate or
/// a starting value for a saturation solver.
///
/// The saturated vapor density from the ancillary equation.
///
/// `ln(rho_v / rho_crit) = sum n theta^t` with `theta = (t_crit - t) / t_crit`, so
/// `rho_v = rho_crit exp(s)`.
///
/// Input rules (checked in this order): each term, `n` finite and `t` finite and greater
/// than 0; `t_crit` finite and greater than 0; `rho_crit` finite and greater than 0; `t`
/// finite, greater than 0 and at most `t_crit`. The method is in the module doc.
///
/// # How it fits
///
/// Pair this with [`crate::ancillary::ancillary_liquid_density`] for starting densities.
/// [`crate::critical::saturation_t_from_ancillary`] refines them into a coexistence solution.
/// Background reading: [exponential
/// function](https://en.wikipedia.org/wiki/Exponential_function).
///
/// # Usage
///
/// Use a caller-supplied fit for vapor density in mol/m^3, often as a saturation start.
/// Use [`crate::saturation_t`] for equilibrium from the equation of state instead.
/// Temperatures are in K: finite `0 < t <= t_crit`; finite `rho_crit > 0`
/// is in mol/m^3. Each dimensionless term has finite `n` and finite exponent `t > 0`.
/// Do not confuse a term's exponent `t` with temperature; do not extrapolate above `t_crit`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first bad field (`n`, `t`, `t_crit` or `rho_crit`);
/// [`Error::NoValue`] when the density is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::{AncillaryTerm, ancillary_vapor_density};
/// // a made-up one-term fit (no real fluid)
/// let terms = [AncillaryTerm { n: -2.0_f64, t: 1.0 }];
/// let rho = ancillary_vapor_density(&terms, 250.0, 800.0, 250.0).unwrap();
/// assert_eq!(rho.to_bits(), 800.0_f64.to_bits());
/// let below = ancillary_vapor_density(&terms, 250.0, 800.0, 180.0).unwrap();
/// assert!(below > 0.0 && below < 800.0);
/// ```
///
/// # See also
///
/// [`crate::ancillary_liquid_density`] fits the liquid density.
/// # References
///
/// - Method: `docs/methods/ancillary.md#ancillary_vapor_density`.
/// - Status: complete (definition).
pub fn ancillary_vapor_density<T: Float>(
    terms: &[AncillaryTerm<T>],
    t_crit: T,
    rho_crit: T,
    t: T,
) -> Result<T, Error> {
    let s = sum_of_powers(terms, t_crit, rho_crit, "rho_crit", t, false)?;
    finite_value(rho_crit * s.exp())
}

/// Estimates the force along a liquid surface from your fitted data. Use it when you need the
/// surface tension at a given temperature.
///
/// Surface tension in N/m from a caller-supplied sum of powers.
/// # How it fits
///
/// Use [`crate::ancillary::surface_tension_dt`] for its temperature slope, or
/// [`crate::batch::surface_tension_batch`] for many temperatures. Background reading:
/// [addition](https://en.wikipedia.org/wiki/Addition).
///
/// # Usage
/// Inputs follow module order; see `spec/ancillary_slopes.yaml` for formulas.
/// # Errors
/// [`Error::InvalidInput`] for invalid inputs; [`Error::NoValue`] for non-finite results.
/// # Examples
/// ```
/// use ricemath_helmholtz::{AncillaryTerm, ancillary::surface_tension};
/// let terms = [AncillaryTerm { n: 0.125_f64, t: 1.25 }];
/// assert_eq!(surface_tension(&terms, 400.0, 400.0).unwrap().to_bits(), 0.0_f64.to_bits());
/// ```
/// # See also
/// [`ancillary_pressure`], [`ancillary_liquid_density`], [`ancillary_vapor_density`].
/// # References
///
/// - Method: `docs/methods/ancillary.md#surface_tension`.
/// - Status: complete (definition).
pub fn surface_tension<T: Float>(terms: &[AncillaryTerm<T>], t_crit: T, t: T) -> Result<T, Error> {
    finite_value(sum_of_powers(terms, t_crit, T::ONE, "t_crit", t, false)?)
}
/// Finds how surface tension changes as temperature rises. Use it to find the slope of your
/// surface-tension fit.
///
/// Temperature slope of surface tension in N/(m K).
/// # How it fits
///
/// Use [`crate::ancillary::surface_tension`] for the fitted force per length.
/// [`crate::ancillary::ancillary_pressure_dt`] applies similar differentiation to a different
/// fitted property. Background reading: [chain rule](https://en.wikipedia.org/wiki/Chain_rule).
///
/// # Usage
/// Inputs follow module order; see `spec/ancillary_slopes.yaml` for formulas.
/// # Errors
/// [`Error::InvalidInput`] for invalid inputs; [`Error::NoValue`] for non-finite results.
/// # Examples
/// ```
/// use ricemath_helmholtz::{AncillaryTerm, ancillary::surface_tension_dt};
/// let terms = [AncillaryTerm { n: 0.125_f64, t: 1.25 }];
/// assert!(surface_tension_dt(&terms, 400.0, 300.0).unwrap() < 0.0);
/// ```
/// # See also
/// [`ancillary_pressure`], [`ancillary_liquid_density`], [`ancillary_vapor_density`].
/// # References
///
/// - Method: `docs/methods/ancillary.md#surface_tension_dt`.
/// - Status: complete (derived).
pub fn surface_tension_dt<T: Float>(
    terms: &[AncillaryTerm<T>],
    t_crit: T,
    t: T,
) -> Result<T, Error> {
    let s1 = sum_of_powers(terms, t_crit, T::ONE, "t_crit", t, true)?;
    finite_value(-s1 / t_crit)
}
/// Finds how a fitted boiling pressure changes with temperature. Use it when you need the slope
/// of your fit.
///
/// Temperature slope of the ancillary pressure in Pa/K.
/// # How it fits
///
/// Use [`crate::ancillary::ancillary_pressure`] for the fitted value. Use
/// [`crate::saturation::vaporization`] for a pressure slope derived from phase balance instead of
/// a fit. Background reading: [chain rule](https://en.wikipedia.org/wiki/Chain_rule).
///
/// # Usage
/// Inputs follow module order; see `spec/ancillary_slopes.yaml` for formulas.
/// # Errors
/// [`Error::InvalidInput`] for invalid inputs; [`Error::NoValue`] for non-finite results.
/// # Examples
/// ```
/// use ricemath_helmholtz::{AncillaryTerm, ancillary::ancillary_pressure_dt};
/// let terms = [AncillaryTerm { n: 0.125_f64, t: 1.25 }];
/// assert!(ancillary_pressure_dt(&terms, 400.0, 5000.0, 300.0).unwrap() < 0.0);
/// ```
/// # See also
/// [`ancillary_pressure`], [`ancillary_liquid_density`], [`ancillary_vapor_density`].
/// # References
///
/// - Method: `docs/methods/ancillary.md#ancillary_pressure_dt`.
/// - Status: complete (derived).
pub fn ancillary_pressure_dt<T: Float>(
    terms: &[AncillaryTerm<T>],
    t_crit: T,
    p_crit: T,
    t: T,
) -> Result<T, Error> {
    let s = sum_of_powers(terms, t_crit, p_crit, "p_crit", t, false)?;
    let p = ancillary_pressure(terms, t_crit, p_crit, t)?;
    let s1 = sum_of_powers(terms, t_crit, p_crit, "p_crit", t, true)?;
    finite_value(p * (t_crit / t) * (-s1 / t_crit - s / t))
}
/// Finds how a fitted boiling liquid density changes with temperature. Use it when you need the
/// slope of your fit.
///
/// Temperature slope of ancillary liquid density in mol/(m^3 K).
/// # How it fits
///
/// Use [`crate::ancillary::ancillary_liquid_density`] for the value. Use
/// [`crate::saturation::saturation_slopes`] for the slope of a solved coexistence curve.
/// Background reading: [chain rule](https://en.wikipedia.org/wiki/Chain_rule).
///
/// # Usage
/// Inputs follow module order; see `spec/ancillary_slopes.yaml` for formulas.
/// # Errors
/// [`Error::InvalidInput`] for invalid inputs; [`Error::NoValue`] for non-finite results.
/// # Examples
/// ```
/// use ricemath_helmholtz::{AncillaryTerm, ancillary::ancillary_liquid_density_dt};
/// let terms = [AncillaryTerm { n: 0.125_f64, t: 1.25 }];
/// assert!(ancillary_liquid_density_dt(&terms, 400.0, 5000.0, 300.0).unwrap() < 0.0);
/// ```
/// # See also
/// [`ancillary_pressure`], [`ancillary_liquid_density`], [`ancillary_vapor_density`].
/// # References
///
/// - Method: `docs/methods/ancillary.md#ancillary_liquid_density_dt`.
/// - Status: complete (derived).
pub fn ancillary_liquid_density_dt<T: Float>(
    terms: &[AncillaryTerm<T>],
    t_crit: T,
    rho_crit: T,
    t: T,
) -> Result<T, Error> {
    let s1 = sum_of_powers(terms, t_crit, rho_crit, "rho_crit", t, true)?;
    finite_value(-rho_crit * s1 / t_crit)
}
/// Finds how a fitted boiling vapor density changes with temperature. Use it when you need the
/// slope of your fit.
///
/// Temperature slope of ancillary vapor density in mol/(m^3 K).
/// # How it fits
///
/// Use [`crate::ancillary::ancillary_vapor_density`] for the value, or
/// [`crate::saturation::saturation_slopes`] for a slope obtained from phase balance. Background
/// reading: [chain rule](https://en.wikipedia.org/wiki/Chain_rule).
///
/// # Usage
/// Inputs follow module order; see `spec/ancillary_slopes.yaml` for formulas.
/// # Errors
/// [`Error::InvalidInput`] for invalid inputs; [`Error::NoValue`] for non-finite results.
/// # Examples
/// ```
/// use ricemath_helmholtz::{AncillaryTerm, ancillary::ancillary_vapor_density_dt};
/// let terms = [AncillaryTerm { n: 0.125_f64, t: 1.25 }];
/// assert!(ancillary_vapor_density_dt(&terms, 400.0, 5000.0, 300.0).unwrap() < 0.0);
/// ```
/// # See also
/// [`ancillary_pressure`], [`ancillary_liquid_density`], [`ancillary_vapor_density`].
/// # References
///
/// - Method: `docs/methods/ancillary.md#ancillary_vapor_density_dt`.
/// - Status: complete (derived).
pub fn ancillary_vapor_density_dt<T: Float>(
    terms: &[AncillaryTerm<T>],
    t_crit: T,
    rho_crit: T,
    t: T,
) -> Result<T, Error> {
    let s = sum_of_powers(terms, t_crit, rho_crit, "rho_crit", t, false)?;
    let s1 = sum_of_powers(terms, t_crit, rho_crit, "rho_crit", t, true)?;
    finite_value(-rho_crit * s.exp() * s1 / t_crit)
}
// ---- Uncertain forms: `_u`, `_u_f32` and `_propagate` ------------------------------------
// The only measured input is the temperature `t`; the terms and the critical constants stay
// plain. The slope of each function with respect to `t` is exact (sums of powers of theta).

/// Which function a shared routine works for.
#[derive(Clone, Copy)]
enum Kind {
    Pressure,
    PressureDt,
    Liquid,
    LiquidDt,
    Vapor,
    VaporDt,
    Tension,
    TensionDt,
}

/// The plain value of the function `kind`.
fn plain_value<T: Float>(
    kind: Kind,
    terms: &[AncillaryTerm<T>],
    t_crit: T,
    x_crit: T,
    t: T,
) -> Result<T, Error> {
    match kind {
        Kind::Pressure => ancillary_pressure(terms, t_crit, x_crit, t),
        Kind::PressureDt => ancillary_pressure_dt(terms, t_crit, x_crit, t),
        Kind::Liquid => ancillary_liquid_density(terms, t_crit, x_crit, t),
        Kind::LiquidDt => ancillary_liquid_density_dt(terms, t_crit, x_crit, t),
        Kind::Vapor => ancillary_vapor_density(terms, t_crit, x_crit, t),
        Kind::VaporDt => ancillary_vapor_density_dt(terms, t_crit, x_crit, t),
        Kind::Tension => surface_tension(terms, t_crit, t),
        Kind::TensionDt => surface_tension_dt(terms, t_crit, t),
    }
}

/// The derivative of the function `kind` with respect to `t`, in `f64`. It is infinite or
/// NaN where a term has an infinite slope (at `t = t_crit`). The inputs are already checked.
fn slope<T: Float>(kind: Kind, terms: &[AncillaryTerm<T>], t_crit: T, x_crit: T, t: T) -> f64 {
    let (tc, xc, tt) = (t_crit.to_f64(), x_crit.to_f64(), t.to_f64());
    let theta = (tc - tt) / tc;
    let (mut s, mut s1, mut s2) = (0.0_f64, 0.0_f64, 0.0_f64);
    for term in terms {
        let (n, e) = (term.n.to_f64(), term.t.to_f64());
        if n.abs() <= 0.0 {
            continue;
        }
        s += n * libm::pow(theta, e);
        s1 += n * e * libm::pow(theta, e - 1.0);
        if (e - 1.0).abs() > 0.0 {
            s2 += n * e * (e - 1.0) * libm::pow(theta, e - 2.0);
        }
    }
    // a = tc s / t and its derivatives with respect to t
    let a1 = -s1 / tt - tc * s / (tt * tt);
    let a2 = s2 / (tc * tt) + 2.0 * s1 / (tt * tt) + 2.0 * tc * s / (tt * tt * tt);
    match kind {
        Kind::Pressure => xc * libm::exp(tc * s / tt) * a1,
        Kind::PressureDt => xc * libm::exp(tc * s / tt) * (a1 * a1 + a2),
        Kind::Liquid => -xc * s1 / tc,
        Kind::LiquidDt => xc * s2 / (tc * tc),
        Kind::Vapor => -xc * libm::exp(s) * s1 / tc,
        Kind::VaporDt => xc * libm::exp(s) * (s1 * s1 + s2) / (tc * tc),
        Kind::Tension => -s1 / tc,
        Kind::TensionDt => s2 / (tc * tc),
    }
}

/// The shared routine of the uncertain forms. `strict` is the `_propagate` rule: a slope that
/// is infinite gives `Unavailable` also for an exact `t`. Gives the result and the slope.
fn run<T: Float>(
    kind: Kind,
    terms: &[AncillaryTerm<T>],
    t_crit: T,
    x_crit: T,
    t: T,
    std_dev: T,
    corr: Option<&[[f64; 1]; 1]>,
    strict: bool,
) -> Result<(Uncertain<T>, f64), UncertainError> {
    let u = std_dev.to_f64();
    if !(0.0..=f64::MAX).contains(&u) {
        return Err(UncertainError::BadStdDev { input: "t" });
    }
    // checks the correlation table
    propagate(&[0.0], &[u], corr)?;
    let value = plain_value(kind, terms, t_crit, x_crit, t)?;
    let g = slope(kind, terms, t_crit, x_crit, t);
    let unavailable = || {
        UncertainError::Unavailable(Unavailable {
            reason: "the slope with respect to t is infinite at t = t_crit",
        })
    };
    let sd = if g.is_finite() {
        propagate(&[g], &[u], corr)?
    } else if strict || u > 0.0 {
        return Err(unavailable());
    } else {
        0.0
    };
    let sd_t = T::from_f64(sd);
    if !sd_t.is_finite() {
        return Err(unavailable());
    }
    let (tt, tc) = (t.to_f64(), t_crit.to_f64());
    let warning = if u > 0.0 && (tt - 2.0 * u <= 0.0 || tt + 2.0 * u > tc) {
        Some(Warning {
            kind: WarningKind::NearLimit,
            input: "t",
        })
    } else {
        None
    };
    let g = if g.is_finite() { g } else { 0.0 };
    Ok((
        Uncertain {
            value,
            std_dev: sd_t,
            warning,
        },
        g,
    ))
}

/// Gives the pressure in Pa with its standard deviation, from a measured temperature `t`. The value has
/// the bits of [`ancillary_pressure`].
/// Use it when the temperature has an uncertainty.
///
/// # Errors
///
/// `BadStdDev`; `Plain` for the plain input errors; `Unavailable` when the slope is infinite at `t = t_crit` and `t` has a standard deviation above 0.
///
/// # Usage
///
/// Use it for a measured `t`; `terms`, `t_crit` and `p_crit` stay plain. A warning `near_limit` names `t`
/// when `t` plus or minus 2 standard deviations leaves `0 < t <= t_crit`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::AncillaryTerm;
/// use ricemath_helmholtz::ancillary::{ancillary_pressure, ancillary_pressure_u};
/// use ricemath_helmholtz::uncertain::Measured;
/// let terms = [AncillaryTerm { n: -4.0_f64, t: 1.5 }];
/// let t = Measured::new(200.0_f64, 0.5).unwrap();
/// let r = ancillary_pressure_u(&terms, 250.0, 2.0e6, t).unwrap();
/// assert_eq!(r.value.to_bits(), ancillary_pressure(&terms, 250.0, 2.0e6, 200.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`ancillary_pressure`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`ancillary_pressure`]. The slope is exact (sums of powers of `theta`). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// # References
///
/// Same method as `ancillary_pressure`; its entry holds the sources.
pub fn ancillary_pressure_u(
    terms: &[AncillaryTerm<f64>],
    t_crit: f64,
    p_crit: f64,
    t: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    run(
        Kind::Pressure,
        terms,
        t_crit,
        p_crit,
        t.value(),
        t.std_dev(),
        None,
        false,
    )
    .map(|(r, _)| r)
}

/// Gives the pressure in Pa with its standard deviation, from a measured temperature `t`. The value has
/// the bits of [`ancillary_pressure`].
/// It calculates in `f64` and rounds once at the end.
/// Use it when the temperature has an uncertainty.
///
/// # Errors
///
/// `BadStdDev`; `Plain` for the plain input errors; `Unavailable` when the slope is infinite at `t = t_crit` and `t` has a standard deviation above 0.
///
/// # Usage
///
/// Use it for a measured `t`; `terms`, `t_crit` and `p_crit` stay plain. A warning `near_limit` names `t`
/// when `t` plus or minus 2 standard deviations leaves `0 < t <= t_crit`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::AncillaryTerm;
/// use ricemath_helmholtz::ancillary::{ancillary_pressure, ancillary_pressure_u_f32};
/// use ricemath_helmholtz::uncertain::Measured;
/// let terms = [AncillaryTerm { n: -4.0_f32, t: 1.5 }];
/// let t = Measured::new(200.0_f32, 0.5).unwrap();
/// let r = ancillary_pressure_u_f32(&terms, 250.0, 2.0e6, t).unwrap();
/// assert_eq!(r.value.to_bits(), ancillary_pressure(&terms, 250.0, 2.0e6, 200.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`ancillary_pressure`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`ancillary_pressure`]. The slope is exact (sums of powers of `theta`). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// # References
///
/// Same method as `ancillary_pressure`; its entry holds the sources.
pub fn ancillary_pressure_u_f32(
    terms: &[AncillaryTerm<f32>],
    t_crit: f32,
    p_crit: f32,
    t: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    run(
        Kind::Pressure,
        terms,
        t_crit,
        p_crit,
        t.value(),
        t.std_dev(),
        None,
        false,
    )
    .map(|(r, _)| r)
}

/// Gives the pressure in Pa with its standard deviation and the full gradient, from arrays of
/// value and standard deviation of `t` and an optional 1 by 1 correlation table.
/// Use it when the temperature has an uncertainty.
///
/// # Errors
///
/// `BadStdDev`, `BadCorrelation`, `Plain` for the plain input errors, and `Unavailable` when the slope is infinite at `t = t_crit`, also for an exact `t`.
///
/// # Usage
///
/// Use it for a measured `t`; `terms`, `t_crit` and `p_crit` stay plain. A warning `near_limit` names `t`
/// when `t` plus or minus 2 standard deviations leaves `0 < t <= t_crit`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::AncillaryTerm;
/// use ricemath_helmholtz::ancillary::ancillary_pressure_propagate;
/// let terms = [AncillaryTerm { n: -4.0_f64, t: 1.5 }];
/// let r = ancillary_pressure_propagate(&terms, 250.0, 2.0e6, [200.0], [0.5], None).unwrap();
/// assert!(r.output.std_dev > 0.0 && r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// [`ancillary_pressure`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`ancillary_pressure`]. The slope is exact (sums of powers of `theta`). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// # References
///
/// Same method as `ancillary_pressure`; its entry holds the sources.
pub fn ancillary_pressure_propagate(
    terms: &[AncillaryTerm<f64>],
    t_crit: f64,
    p_crit: f64,
    t: [f64; 1],
    std_dev: [f64; 1],
    corr: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    let (output, g) = run(
        Kind::Pressure,
        terms,
        t_crit,
        p_crit,
        t[0],
        std_dev[0],
        corr,
        true,
    )?;
    Ok(Propagated {
        output,
        gradient: [g],
    })
}

/// Gives the temperature slope of the pressure in Pa/K with its standard deviation, from a measured temperature `t`. The value has
/// the bits of [`ancillary_pressure_dt`].
/// Use it when the temperature has an uncertainty.
///
/// # Errors
///
/// `BadStdDev`; `Plain` for the plain input errors; `Unavailable` when the slope is infinite at `t = t_crit` and `t` has a standard deviation above 0.
///
/// # Usage
///
/// Use it for a measured `t`; `terms`, `t_crit` and `p_crit` stay plain. A warning `near_limit` names `t`
/// when `t` plus or minus 2 standard deviations leaves `0 < t <= t_crit`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::AncillaryTerm;
/// use ricemath_helmholtz::ancillary::{ancillary_pressure_dt, ancillary_pressure_dt_u};
/// use ricemath_helmholtz::uncertain::Measured;
/// let terms = [AncillaryTerm { n: -4.0_f64, t: 1.5 }];
/// let t = Measured::new(200.0_f64, 0.5).unwrap();
/// let r = ancillary_pressure_dt_u(&terms, 250.0, 2.0e6, t).unwrap();
/// assert_eq!(r.value.to_bits(), ancillary_pressure_dt(&terms, 250.0, 2.0e6, 200.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`ancillary_pressure_dt`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`ancillary_pressure_dt`]. The slope is exact (sums of powers of `theta`). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// # References
///
/// Same method as `ancillary_pressure_dt`; its entry holds the sources.
pub fn ancillary_pressure_dt_u(
    terms: &[AncillaryTerm<f64>],
    t_crit: f64,
    p_crit: f64,
    t: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    run(
        Kind::PressureDt,
        terms,
        t_crit,
        p_crit,
        t.value(),
        t.std_dev(),
        None,
        false,
    )
    .map(|(r, _)| r)
}

/// Gives the temperature slope of the pressure in Pa/K with its standard deviation, from a measured temperature `t`. The value has
/// the bits of [`ancillary_pressure_dt`].
/// It calculates in `f64` and rounds once at the end.
/// Use it when the temperature has an uncertainty.
///
/// # Errors
///
/// `BadStdDev`; `Plain` for the plain input errors; `Unavailable` when the slope is infinite at `t = t_crit` and `t` has a standard deviation above 0.
///
/// # Usage
///
/// Use it for a measured `t`; `terms`, `t_crit` and `p_crit` stay plain. A warning `near_limit` names `t`
/// when `t` plus or minus 2 standard deviations leaves `0 < t <= t_crit`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::AncillaryTerm;
/// use ricemath_helmholtz::ancillary::{ancillary_pressure_dt, ancillary_pressure_dt_u_f32};
/// use ricemath_helmholtz::uncertain::Measured;
/// let terms = [AncillaryTerm { n: -4.0_f32, t: 1.5 }];
/// let t = Measured::new(200.0_f32, 0.5).unwrap();
/// let r = ancillary_pressure_dt_u_f32(&terms, 250.0, 2.0e6, t).unwrap();
/// assert_eq!(r.value.to_bits(), ancillary_pressure_dt(&terms, 250.0, 2.0e6, 200.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`ancillary_pressure_dt`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`ancillary_pressure_dt`]. The slope is exact (sums of powers of `theta`). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// # References
///
/// Same method as `ancillary_pressure_dt`; its entry holds the sources.
pub fn ancillary_pressure_dt_u_f32(
    terms: &[AncillaryTerm<f32>],
    t_crit: f32,
    p_crit: f32,
    t: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    run(
        Kind::PressureDt,
        terms,
        t_crit,
        p_crit,
        t.value(),
        t.std_dev(),
        None,
        false,
    )
    .map(|(r, _)| r)
}

/// Gives the temperature slope of the pressure in Pa/K with its standard deviation and the full gradient, from arrays of
/// value and standard deviation of `t` and an optional 1 by 1 correlation table.
/// Use it when the temperature has an uncertainty.
///
/// # Errors
///
/// `BadStdDev`, `BadCorrelation`, `Plain` for the plain input errors, and `Unavailable` when the slope is infinite at `t = t_crit`, also for an exact `t`.
///
/// # Usage
///
/// Use it for a measured `t`; `terms`, `t_crit` and `p_crit` stay plain. A warning `near_limit` names `t`
/// when `t` plus or minus 2 standard deviations leaves `0 < t <= t_crit`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::AncillaryTerm;
/// use ricemath_helmholtz::ancillary::ancillary_pressure_dt_propagate;
/// let terms = [AncillaryTerm { n: -4.0_f64, t: 1.5 }];
/// let r = ancillary_pressure_dt_propagate(&terms, 250.0, 2.0e6, [200.0], [0.5], None).unwrap();
/// assert!(r.output.std_dev > 0.0 && r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// [`ancillary_pressure_dt`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`ancillary_pressure_dt`]. The slope is exact (sums of powers of `theta`). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// # References
///
/// Same method as `ancillary_pressure_dt`; its entry holds the sources.
pub fn ancillary_pressure_dt_propagate(
    terms: &[AncillaryTerm<f64>],
    t_crit: f64,
    p_crit: f64,
    t: [f64; 1],
    std_dev: [f64; 1],
    corr: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    let (output, g) = run(
        Kind::PressureDt,
        terms,
        t_crit,
        p_crit,
        t[0],
        std_dev[0],
        corr,
        true,
    )?;
    Ok(Propagated {
        output,
        gradient: [g],
    })
}

/// Gives the saturated liquid density in mol/m^3 with its standard deviation, from a measured temperature `t`. The value has
/// the bits of [`ancillary_liquid_density`].
/// Use it when the temperature has an uncertainty.
///
/// # Errors
///
/// `BadStdDev`; `Plain` for the plain input errors; `Unavailable` when the slope is infinite at `t = t_crit` and `t` has a standard deviation above 0.
///
/// # Usage
///
/// Use it for a measured `t`; `terms`, `t_crit` and `rho_crit` stay plain. A warning `near_limit` names `t`
/// when `t` plus or minus 2 standard deviations leaves `0 < t <= t_crit`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::AncillaryTerm;
/// use ricemath_helmholtz::ancillary::{ancillary_liquid_density, ancillary_liquid_density_u};
/// use ricemath_helmholtz::uncertain::Measured;
/// let terms = [AncillaryTerm { n: -4.0_f64, t: 1.5 }];
/// let t = Measured::new(200.0_f64, 0.5).unwrap();
/// let r = ancillary_liquid_density_u(&terms, 250.0, 2.0e6, t).unwrap();
/// assert_eq!(r.value.to_bits(), ancillary_liquid_density(&terms, 250.0, 2.0e6, 200.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`ancillary_liquid_density`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`ancillary_liquid_density`]. The slope is exact (sums of powers of `theta`). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// # References
///
/// Same method as `ancillary_liquid_density`; its entry holds the sources.
pub fn ancillary_liquid_density_u(
    terms: &[AncillaryTerm<f64>],
    t_crit: f64,
    rho_crit: f64,
    t: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    run(
        Kind::Liquid,
        terms,
        t_crit,
        rho_crit,
        t.value(),
        t.std_dev(),
        None,
        false,
    )
    .map(|(r, _)| r)
}

/// Gives the saturated liquid density in mol/m^3 with its standard deviation, from a measured temperature `t`. The value has
/// the bits of [`ancillary_liquid_density`].
/// It calculates in `f64` and rounds once at the end.
/// Use it when the temperature has an uncertainty.
///
/// # Errors
///
/// `BadStdDev`; `Plain` for the plain input errors; `Unavailable` when the slope is infinite at `t = t_crit` and `t` has a standard deviation above 0.
///
/// # Usage
///
/// Use it for a measured `t`; `terms`, `t_crit` and `rho_crit` stay plain. A warning `near_limit` names `t`
/// when `t` plus or minus 2 standard deviations leaves `0 < t <= t_crit`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::AncillaryTerm;
/// use ricemath_helmholtz::ancillary::{ancillary_liquid_density, ancillary_liquid_density_u_f32};
/// use ricemath_helmholtz::uncertain::Measured;
/// let terms = [AncillaryTerm { n: -4.0_f32, t: 1.5 }];
/// let t = Measured::new(200.0_f32, 0.5).unwrap();
/// let r = ancillary_liquid_density_u_f32(&terms, 250.0, 2.0e6, t).unwrap();
/// assert_eq!(r.value.to_bits(), ancillary_liquid_density(&terms, 250.0, 2.0e6, 200.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`ancillary_liquid_density`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`ancillary_liquid_density`]. The slope is exact (sums of powers of `theta`). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// # References
///
/// Same method as `ancillary_liquid_density`; its entry holds the sources.
pub fn ancillary_liquid_density_u_f32(
    terms: &[AncillaryTerm<f32>],
    t_crit: f32,
    rho_crit: f32,
    t: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    run(
        Kind::Liquid,
        terms,
        t_crit,
        rho_crit,
        t.value(),
        t.std_dev(),
        None,
        false,
    )
    .map(|(r, _)| r)
}

/// Gives the saturated liquid density in mol/m^3 with its standard deviation and the full gradient, from arrays of
/// value and standard deviation of `t` and an optional 1 by 1 correlation table.
/// Use it when the temperature has an uncertainty.
///
/// # Errors
///
/// `BadStdDev`, `BadCorrelation`, `Plain` for the plain input errors, and `Unavailable` when the slope is infinite at `t = t_crit`, also for an exact `t`.
///
/// # Usage
///
/// Use it for a measured `t`; `terms`, `t_crit` and `rho_crit` stay plain. A warning `near_limit` names `t`
/// when `t` plus or minus 2 standard deviations leaves `0 < t <= t_crit`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::AncillaryTerm;
/// use ricemath_helmholtz::ancillary::ancillary_liquid_density_propagate;
/// let terms = [AncillaryTerm { n: -4.0_f64, t: 1.5 }];
/// let r = ancillary_liquid_density_propagate(&terms, 250.0, 2.0e6, [200.0], [0.5], None).unwrap();
/// assert!(r.output.std_dev > 0.0 && r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// [`ancillary_liquid_density`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`ancillary_liquid_density`]. The slope is exact (sums of powers of `theta`). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// # References
///
/// Same method as `ancillary_liquid_density`; its entry holds the sources.
pub fn ancillary_liquid_density_propagate(
    terms: &[AncillaryTerm<f64>],
    t_crit: f64,
    rho_crit: f64,
    t: [f64; 1],
    std_dev: [f64; 1],
    corr: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    let (output, g) = run(
        Kind::Liquid,
        terms,
        t_crit,
        rho_crit,
        t[0],
        std_dev[0],
        corr,
        true,
    )?;
    Ok(Propagated {
        output,
        gradient: [g],
    })
}

/// Gives the temperature slope of the liquid density in mol/(m^3 K) with its standard deviation, from a measured temperature `t`. The value has
/// the bits of [`ancillary_liquid_density_dt`].
/// Use it when the temperature has an uncertainty.
///
/// # Errors
///
/// `BadStdDev`; `Plain` for the plain input errors; `Unavailable` when the slope is infinite at `t = t_crit` and `t` has a standard deviation above 0.
///
/// # Usage
///
/// Use it for a measured `t`; `terms`, `t_crit` and `rho_crit` stay plain. A warning `near_limit` names `t`
/// when `t` plus or minus 2 standard deviations leaves `0 < t <= t_crit`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::AncillaryTerm;
/// use ricemath_helmholtz::ancillary::{ancillary_liquid_density_dt, ancillary_liquid_density_dt_u};
/// use ricemath_helmholtz::uncertain::Measured;
/// let terms = [AncillaryTerm { n: -4.0_f64, t: 1.5 }];
/// let t = Measured::new(200.0_f64, 0.5).unwrap();
/// let r = ancillary_liquid_density_dt_u(&terms, 250.0, 2.0e6, t).unwrap();
/// assert_eq!(r.value.to_bits(), ancillary_liquid_density_dt(&terms, 250.0, 2.0e6, 200.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`ancillary_liquid_density_dt`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`ancillary_liquid_density_dt`]. The slope is exact (sums of powers of `theta`). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// # References
///
/// Same method as `ancillary_liquid_density_dt`; its entry holds the sources.
pub fn ancillary_liquid_density_dt_u(
    terms: &[AncillaryTerm<f64>],
    t_crit: f64,
    rho_crit: f64,
    t: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    run(
        Kind::LiquidDt,
        terms,
        t_crit,
        rho_crit,
        t.value(),
        t.std_dev(),
        None,
        false,
    )
    .map(|(r, _)| r)
}

/// Gives the temperature slope of the liquid density in mol/(m^3 K) with its standard deviation, from a measured temperature `t`. The value has
/// the bits of [`ancillary_liquid_density_dt`].
/// It calculates in `f64` and rounds once at the end.
/// Use it when the temperature has an uncertainty.
///
/// # Errors
///
/// `BadStdDev`; `Plain` for the plain input errors; `Unavailable` when the slope is infinite at `t = t_crit` and `t` has a standard deviation above 0.
///
/// # Usage
///
/// Use it for a measured `t`; `terms`, `t_crit` and `rho_crit` stay plain. A warning `near_limit` names `t`
/// when `t` plus or minus 2 standard deviations leaves `0 < t <= t_crit`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::AncillaryTerm;
/// use ricemath_helmholtz::ancillary::{ancillary_liquid_density_dt, ancillary_liquid_density_dt_u_f32};
/// use ricemath_helmholtz::uncertain::Measured;
/// let terms = [AncillaryTerm { n: -4.0_f32, t: 1.5 }];
/// let t = Measured::new(200.0_f32, 0.5).unwrap();
/// let r = ancillary_liquid_density_dt_u_f32(&terms, 250.0, 2.0e6, t).unwrap();
/// assert_eq!(r.value.to_bits(), ancillary_liquid_density_dt(&terms, 250.0, 2.0e6, 200.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`ancillary_liquid_density_dt`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`ancillary_liquid_density_dt`]. The slope is exact (sums of powers of `theta`). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// # References
///
/// Same method as `ancillary_liquid_density_dt`; its entry holds the sources.
pub fn ancillary_liquid_density_dt_u_f32(
    terms: &[AncillaryTerm<f32>],
    t_crit: f32,
    rho_crit: f32,
    t: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    run(
        Kind::LiquidDt,
        terms,
        t_crit,
        rho_crit,
        t.value(),
        t.std_dev(),
        None,
        false,
    )
    .map(|(r, _)| r)
}

/// Gives the temperature slope of the liquid density in mol/(m^3 K) with its standard deviation and the full gradient, from arrays of
/// value and standard deviation of `t` and an optional 1 by 1 correlation table.
/// Use it when the temperature has an uncertainty.
///
/// # Errors
///
/// `BadStdDev`, `BadCorrelation`, `Plain` for the plain input errors, and `Unavailable` when the slope is infinite at `t = t_crit`, also for an exact `t`.
///
/// # Usage
///
/// Use it for a measured `t`; `terms`, `t_crit` and `rho_crit` stay plain. A warning `near_limit` names `t`
/// when `t` plus or minus 2 standard deviations leaves `0 < t <= t_crit`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::AncillaryTerm;
/// use ricemath_helmholtz::ancillary::ancillary_liquid_density_dt_propagate;
/// let terms = [AncillaryTerm { n: -4.0_f64, t: 1.5 }];
/// let r = ancillary_liquid_density_dt_propagate(&terms, 250.0, 2.0e6, [200.0], [0.5], None).unwrap();
/// assert!(r.output.std_dev > 0.0 && r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// [`ancillary_liquid_density_dt`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`ancillary_liquid_density_dt`]. The slope is exact (sums of powers of `theta`). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// # References
///
/// Same method as `ancillary_liquid_density_dt`; its entry holds the sources.
pub fn ancillary_liquid_density_dt_propagate(
    terms: &[AncillaryTerm<f64>],
    t_crit: f64,
    rho_crit: f64,
    t: [f64; 1],
    std_dev: [f64; 1],
    corr: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    let (output, g) = run(
        Kind::LiquidDt,
        terms,
        t_crit,
        rho_crit,
        t[0],
        std_dev[0],
        corr,
        true,
    )?;
    Ok(Propagated {
        output,
        gradient: [g],
    })
}

/// Gives the saturated vapor density in mol/m^3 with its standard deviation, from a measured temperature `t`. The value has
/// the bits of [`ancillary_vapor_density`].
/// Use it when the temperature has an uncertainty.
///
/// # Errors
///
/// `BadStdDev`; `Plain` for the plain input errors; `Unavailable` when the slope is infinite at `t = t_crit` and `t` has a standard deviation above 0.
///
/// # Usage
///
/// Use it for a measured `t`; `terms`, `t_crit` and `rho_crit` stay plain. A warning `near_limit` names `t`
/// when `t` plus or minus 2 standard deviations leaves `0 < t <= t_crit`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::AncillaryTerm;
/// use ricemath_helmholtz::ancillary::{ancillary_vapor_density, ancillary_vapor_density_u};
/// use ricemath_helmholtz::uncertain::Measured;
/// let terms = [AncillaryTerm { n: -4.0_f64, t: 1.5 }];
/// let t = Measured::new(200.0_f64, 0.5).unwrap();
/// let r = ancillary_vapor_density_u(&terms, 250.0, 2.0e6, t).unwrap();
/// assert_eq!(r.value.to_bits(), ancillary_vapor_density(&terms, 250.0, 2.0e6, 200.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`ancillary_vapor_density`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`ancillary_vapor_density`]. The slope is exact (sums of powers of `theta`). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// # References
///
/// Same method as `ancillary_vapor_density`; its entry holds the sources.
pub fn ancillary_vapor_density_u(
    terms: &[AncillaryTerm<f64>],
    t_crit: f64,
    rho_crit: f64,
    t: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    run(
        Kind::Vapor,
        terms,
        t_crit,
        rho_crit,
        t.value(),
        t.std_dev(),
        None,
        false,
    )
    .map(|(r, _)| r)
}

/// Gives the saturated vapor density in mol/m^3 with its standard deviation, from a measured temperature `t`. The value has
/// the bits of [`ancillary_vapor_density`].
/// It calculates in `f64` and rounds once at the end.
/// Use it when the temperature has an uncertainty.
///
/// # Errors
///
/// `BadStdDev`; `Plain` for the plain input errors; `Unavailable` when the slope is infinite at `t = t_crit` and `t` has a standard deviation above 0.
///
/// # Usage
///
/// Use it for a measured `t`; `terms`, `t_crit` and `rho_crit` stay plain. A warning `near_limit` names `t`
/// when `t` plus or minus 2 standard deviations leaves `0 < t <= t_crit`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::AncillaryTerm;
/// use ricemath_helmholtz::ancillary::{ancillary_vapor_density, ancillary_vapor_density_u_f32};
/// use ricemath_helmholtz::uncertain::Measured;
/// let terms = [AncillaryTerm { n: -4.0_f32, t: 1.5 }];
/// let t = Measured::new(200.0_f32, 0.5).unwrap();
/// let r = ancillary_vapor_density_u_f32(&terms, 250.0, 2.0e6, t).unwrap();
/// assert_eq!(r.value.to_bits(), ancillary_vapor_density(&terms, 250.0, 2.0e6, 200.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`ancillary_vapor_density`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`ancillary_vapor_density`]. The slope is exact (sums of powers of `theta`). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// # References
///
/// Same method as `ancillary_vapor_density`; its entry holds the sources.
pub fn ancillary_vapor_density_u_f32(
    terms: &[AncillaryTerm<f32>],
    t_crit: f32,
    rho_crit: f32,
    t: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    run(
        Kind::Vapor,
        terms,
        t_crit,
        rho_crit,
        t.value(),
        t.std_dev(),
        None,
        false,
    )
    .map(|(r, _)| r)
}

/// Gives the saturated vapor density in mol/m^3 with its standard deviation and the full gradient, from arrays of
/// value and standard deviation of `t` and an optional 1 by 1 correlation table.
/// Use it when the temperature has an uncertainty.
///
/// # Errors
///
/// `BadStdDev`, `BadCorrelation`, `Plain` for the plain input errors, and `Unavailable` when the slope is infinite at `t = t_crit`, also for an exact `t`.
///
/// # Usage
///
/// Use it for a measured `t`; `terms`, `t_crit` and `rho_crit` stay plain. A warning `near_limit` names `t`
/// when `t` plus or minus 2 standard deviations leaves `0 < t <= t_crit`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::AncillaryTerm;
/// use ricemath_helmholtz::ancillary::ancillary_vapor_density_propagate;
/// let terms = [AncillaryTerm { n: -4.0_f64, t: 1.5 }];
/// let r = ancillary_vapor_density_propagate(&terms, 250.0, 2.0e6, [200.0], [0.5], None).unwrap();
/// assert!(r.output.std_dev > 0.0 && r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// [`ancillary_vapor_density`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`ancillary_vapor_density`]. The slope is exact (sums of powers of `theta`). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// # References
///
/// Same method as `ancillary_vapor_density`; its entry holds the sources.
pub fn ancillary_vapor_density_propagate(
    terms: &[AncillaryTerm<f64>],
    t_crit: f64,
    rho_crit: f64,
    t: [f64; 1],
    std_dev: [f64; 1],
    corr: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    let (output, g) = run(
        Kind::Vapor,
        terms,
        t_crit,
        rho_crit,
        t[0],
        std_dev[0],
        corr,
        true,
    )?;
    Ok(Propagated {
        output,
        gradient: [g],
    })
}

/// Gives the temperature slope of the vapor density in mol/(m^3 K) with its standard deviation, from a measured temperature `t`. The value has
/// the bits of [`ancillary_vapor_density_dt`].
/// Use it when the temperature has an uncertainty.
///
/// # Errors
///
/// `BadStdDev`; `Plain` for the plain input errors; `Unavailable` when the slope is infinite at `t = t_crit` and `t` has a standard deviation above 0.
///
/// # Usage
///
/// Use it for a measured `t`; `terms`, `t_crit` and `rho_crit` stay plain. A warning `near_limit` names `t`
/// when `t` plus or minus 2 standard deviations leaves `0 < t <= t_crit`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::AncillaryTerm;
/// use ricemath_helmholtz::ancillary::{ancillary_vapor_density_dt, ancillary_vapor_density_dt_u};
/// use ricemath_helmholtz::uncertain::Measured;
/// let terms = [AncillaryTerm { n: -4.0_f64, t: 1.5 }];
/// let t = Measured::new(200.0_f64, 0.5).unwrap();
/// let r = ancillary_vapor_density_dt_u(&terms, 250.0, 2.0e6, t).unwrap();
/// assert_eq!(r.value.to_bits(), ancillary_vapor_density_dt(&terms, 250.0, 2.0e6, 200.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`ancillary_vapor_density_dt`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`ancillary_vapor_density_dt`]. The slope is exact (sums of powers of `theta`). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// # References
///
/// Same method as `ancillary_vapor_density_dt`; its entry holds the sources.
pub fn ancillary_vapor_density_dt_u(
    terms: &[AncillaryTerm<f64>],
    t_crit: f64,
    rho_crit: f64,
    t: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    run(
        Kind::VaporDt,
        terms,
        t_crit,
        rho_crit,
        t.value(),
        t.std_dev(),
        None,
        false,
    )
    .map(|(r, _)| r)
}

/// Gives the temperature slope of the vapor density in mol/(m^3 K) with its standard deviation, from a measured temperature `t`. The value has
/// the bits of [`ancillary_vapor_density_dt`].
/// It calculates in `f64` and rounds once at the end.
/// Use it when the temperature has an uncertainty.
///
/// # Errors
///
/// `BadStdDev`; `Plain` for the plain input errors; `Unavailable` when the slope is infinite at `t = t_crit` and `t` has a standard deviation above 0.
///
/// # Usage
///
/// Use it for a measured `t`; `terms`, `t_crit` and `rho_crit` stay plain. A warning `near_limit` names `t`
/// when `t` plus or minus 2 standard deviations leaves `0 < t <= t_crit`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::AncillaryTerm;
/// use ricemath_helmholtz::ancillary::{ancillary_vapor_density_dt, ancillary_vapor_density_dt_u_f32};
/// use ricemath_helmholtz::uncertain::Measured;
/// let terms = [AncillaryTerm { n: -4.0_f32, t: 1.5 }];
/// let t = Measured::new(200.0_f32, 0.5).unwrap();
/// let r = ancillary_vapor_density_dt_u_f32(&terms, 250.0, 2.0e6, t).unwrap();
/// assert_eq!(r.value.to_bits(), ancillary_vapor_density_dt(&terms, 250.0, 2.0e6, 200.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`ancillary_vapor_density_dt`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`ancillary_vapor_density_dt`]. The slope is exact (sums of powers of `theta`). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// # References
///
/// Same method as `ancillary_vapor_density_dt`; its entry holds the sources.
pub fn ancillary_vapor_density_dt_u_f32(
    terms: &[AncillaryTerm<f32>],
    t_crit: f32,
    rho_crit: f32,
    t: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    run(
        Kind::VaporDt,
        terms,
        t_crit,
        rho_crit,
        t.value(),
        t.std_dev(),
        None,
        false,
    )
    .map(|(r, _)| r)
}

/// Gives the temperature slope of the vapor density in mol/(m^3 K) with its standard deviation and the full gradient, from arrays of
/// value and standard deviation of `t` and an optional 1 by 1 correlation table.
/// Use it when the temperature has an uncertainty.
///
/// # Errors
///
/// `BadStdDev`, `BadCorrelation`, `Plain` for the plain input errors, and `Unavailable` when the slope is infinite at `t = t_crit`, also for an exact `t`.
///
/// # Usage
///
/// Use it for a measured `t`; `terms`, `t_crit` and `rho_crit` stay plain. A warning `near_limit` names `t`
/// when `t` plus or minus 2 standard deviations leaves `0 < t <= t_crit`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::AncillaryTerm;
/// use ricemath_helmholtz::ancillary::ancillary_vapor_density_dt_propagate;
/// let terms = [AncillaryTerm { n: -4.0_f64, t: 1.5 }];
/// let r = ancillary_vapor_density_dt_propagate(&terms, 250.0, 2.0e6, [200.0], [0.5], None).unwrap();
/// assert!(r.output.std_dev > 0.0 && r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// [`ancillary_vapor_density_dt`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`ancillary_vapor_density_dt`]. The slope is exact (sums of powers of `theta`). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// # References
///
/// Same method as `ancillary_vapor_density_dt`; its entry holds the sources.
pub fn ancillary_vapor_density_dt_propagate(
    terms: &[AncillaryTerm<f64>],
    t_crit: f64,
    rho_crit: f64,
    t: [f64; 1],
    std_dev: [f64; 1],
    corr: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    let (output, g) = run(
        Kind::VaporDt,
        terms,
        t_crit,
        rho_crit,
        t[0],
        std_dev[0],
        corr,
        true,
    )?;
    Ok(Propagated {
        output,
        gradient: [g],
    })
}

/// Gives the surface tension with its standard deviation, from a measured temperature `t`. The value has
/// the bits of [`surface_tension`].
/// Use it when the temperature has an uncertainty.
///
/// # Errors
///
/// `BadStdDev`; `Plain` for the plain input errors; `Unavailable` when the slope is infinite at `t = t_crit` and `t` has a standard deviation above 0.
///
/// # Usage
///
/// Use it for a measured `t`; `terms`, `t_crit` and `t_crit` stay plain. A warning `near_limit` names `t`
/// when `t` plus or minus 2 standard deviations leaves `0 < t <= t_crit`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::AncillaryTerm;
/// use ricemath_helmholtz::ancillary::{surface_tension, surface_tension_u};
/// use ricemath_helmholtz::uncertain::Measured;
/// let terms = [AncillaryTerm { n: -4.0_f64, t: 1.5 }];
/// let t = Measured::new(200.0_f64, 0.5).unwrap();
/// let r = surface_tension_u(&terms, 250.0, t).unwrap();
/// assert_eq!(r.value.to_bits(), surface_tension(&terms, 250.0, 200.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`surface_tension`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`surface_tension`]. The slope is exact (sums of powers of `theta`). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// # References
///
/// Same method as `surface_tension`; its entry holds the sources.
pub fn surface_tension_u(
    terms: &[AncillaryTerm<f64>],
    t_crit: f64,
    t: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    run(
        Kind::Tension,
        terms,
        t_crit,
        1.0,
        t.value(),
        t.std_dev(),
        None,
        false,
    )
    .map(|(r, _)| r)
}

/// Gives the surface tension with its standard deviation, from a measured temperature `t`. The value has
/// the bits of [`surface_tension`].
/// It calculates in `f64` and rounds once at the end.
/// Use it when the temperature has an uncertainty.
///
/// # Errors
///
/// `BadStdDev`; `Plain` for the plain input errors; `Unavailable` when the slope is infinite at `t = t_crit` and `t` has a standard deviation above 0.
///
/// # Usage
///
/// Use it for a measured `t`; `terms`, `t_crit` and `t_crit` stay plain. A warning `near_limit` names `t`
/// when `t` plus or minus 2 standard deviations leaves `0 < t <= t_crit`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::AncillaryTerm;
/// use ricemath_helmholtz::ancillary::{surface_tension, surface_tension_u_f32};
/// use ricemath_helmholtz::uncertain::Measured;
/// let terms = [AncillaryTerm { n: -4.0_f32, t: 1.5 }];
/// let t = Measured::new(200.0_f32, 0.5).unwrap();
/// let r = surface_tension_u_f32(&terms, 250.0, t).unwrap();
/// assert_eq!(r.value.to_bits(), surface_tension(&terms, 250.0, 200.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`surface_tension`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`surface_tension`]. The slope is exact (sums of powers of `theta`). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// # References
///
/// Same method as `surface_tension`; its entry holds the sources.
pub fn surface_tension_u_f32(
    terms: &[AncillaryTerm<f32>],
    t_crit: f32,
    t: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    run(
        Kind::Tension,
        terms,
        t_crit,
        1.0,
        t.value(),
        t.std_dev(),
        None,
        false,
    )
    .map(|(r, _)| r)
}

/// Gives the surface tension with its standard deviation and the full gradient, from arrays of
/// value and standard deviation of `t` and an optional 1 by 1 correlation table.
/// Use it when the temperature has an uncertainty.
///
/// # Errors
///
/// `BadStdDev`, `BadCorrelation`, `Plain` for the plain input errors, and `Unavailable` when the slope is infinite at `t = t_crit`, also for an exact `t`.
///
/// # Usage
///
/// Use it for a measured `t`; `terms`, `t_crit` and `t_crit` stay plain. A warning `near_limit` names `t`
/// when `t` plus or minus 2 standard deviations leaves `0 < t <= t_crit`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::AncillaryTerm;
/// use ricemath_helmholtz::ancillary::surface_tension_propagate;
/// let terms = [AncillaryTerm { n: -4.0_f64, t: 1.5 }];
/// let r = surface_tension_propagate(&terms, 250.0, [200.0], [0.5], None).unwrap();
/// assert!(r.output.std_dev > 0.0 && r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// [`surface_tension`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`surface_tension`]. The slope is exact (sums of powers of `theta`). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// # References
///
/// Same method as `surface_tension`; its entry holds the sources.
pub fn surface_tension_propagate(
    terms: &[AncillaryTerm<f64>],
    t_crit: f64,
    t: [f64; 1],
    std_dev: [f64; 1],
    corr: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    let (output, g) = run(
        Kind::Tension,
        terms,
        t_crit,
        1.0,
        t[0],
        std_dev[0],
        corr,
        true,
    )?;
    Ok(Propagated {
        output,
        gradient: [g],
    })
}

/// Gives the temperature slope of the surface tension with its standard deviation, from a measured temperature `t`. The value has
/// the bits of [`surface_tension_dt`].
/// Use it when the temperature has an uncertainty.
///
/// # Errors
///
/// `BadStdDev`; `Plain` for the plain input errors; `Unavailable` when the slope is infinite at `t = t_crit` and `t` has a standard deviation above 0.
///
/// # Usage
///
/// Use it for a measured `t`; `terms`, `t_crit` and `t_crit` stay plain. A warning `near_limit` names `t`
/// when `t` plus or minus 2 standard deviations leaves `0 < t <= t_crit`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::AncillaryTerm;
/// use ricemath_helmholtz::ancillary::{surface_tension_dt, surface_tension_dt_u};
/// use ricemath_helmholtz::uncertain::Measured;
/// let terms = [AncillaryTerm { n: -4.0_f64, t: 1.5 }];
/// let t = Measured::new(200.0_f64, 0.5).unwrap();
/// let r = surface_tension_dt_u(&terms, 250.0, t).unwrap();
/// assert_eq!(r.value.to_bits(), surface_tension_dt(&terms, 250.0, 200.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`surface_tension_dt`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`surface_tension_dt`]. The slope is exact (sums of powers of `theta`). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// # References
///
/// Same method as `surface_tension_dt`; its entry holds the sources.
pub fn surface_tension_dt_u(
    terms: &[AncillaryTerm<f64>],
    t_crit: f64,
    t: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    run(
        Kind::TensionDt,
        terms,
        t_crit,
        1.0,
        t.value(),
        t.std_dev(),
        None,
        false,
    )
    .map(|(r, _)| r)
}

/// Gives the temperature slope of the surface tension with its standard deviation, from a measured temperature `t`. The value has
/// the bits of [`surface_tension_dt`].
/// It calculates in `f64` and rounds once at the end.
/// Use it when the temperature has an uncertainty.
///
/// # Errors
///
/// `BadStdDev`; `Plain` for the plain input errors; `Unavailable` when the slope is infinite at `t = t_crit` and `t` has a standard deviation above 0.
///
/// # Usage
///
/// Use it for a measured `t`; `terms`, `t_crit` and `t_crit` stay plain. A warning `near_limit` names `t`
/// when `t` plus or minus 2 standard deviations leaves `0 < t <= t_crit`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::AncillaryTerm;
/// use ricemath_helmholtz::ancillary::{surface_tension_dt, surface_tension_dt_u_f32};
/// use ricemath_helmholtz::uncertain::Measured;
/// let terms = [AncillaryTerm { n: -4.0_f32, t: 1.5 }];
/// let t = Measured::new(200.0_f32, 0.5).unwrap();
/// let r = surface_tension_dt_u_f32(&terms, 250.0, t).unwrap();
/// assert_eq!(r.value.to_bits(), surface_tension_dt(&terms, 250.0, 200.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`surface_tension_dt`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`surface_tension_dt`]. The slope is exact (sums of powers of `theta`). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// # References
///
/// Same method as `surface_tension_dt`; its entry holds the sources.
pub fn surface_tension_dt_u_f32(
    terms: &[AncillaryTerm<f32>],
    t_crit: f32,
    t: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    run(
        Kind::TensionDt,
        terms,
        t_crit,
        1.0,
        t.value(),
        t.std_dev(),
        None,
        false,
    )
    .map(|(r, _)| r)
}

/// Gives the temperature slope of the surface tension with its standard deviation and the full gradient, from arrays of
/// value and standard deviation of `t` and an optional 1 by 1 correlation table.
/// Use it when the temperature has an uncertainty.
///
/// # Errors
///
/// `BadStdDev`, `BadCorrelation`, `Plain` for the plain input errors, and `Unavailable` when the slope is infinite at `t = t_crit`, also for an exact `t`.
///
/// # Usage
///
/// Use it for a measured `t`; `terms`, `t_crit` and `t_crit` stay plain. A warning `near_limit` names `t`
/// when `t` plus or minus 2 standard deviations leaves `0 < t <= t_crit`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::AncillaryTerm;
/// use ricemath_helmholtz::ancillary::surface_tension_dt_propagate;
/// let terms = [AncillaryTerm { n: -4.0_f64, t: 1.5 }];
/// let r = surface_tension_dt_propagate(&terms, 250.0, [200.0], [0.5], None).unwrap();
/// assert!(r.output.std_dev > 0.0 && r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// [`surface_tension_dt`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`surface_tension_dt`]. The slope is exact (sums of powers of `theta`). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
/// # References
///
/// Same method as `surface_tension_dt`; its entry holds the sources.
pub fn surface_tension_dt_propagate(
    terms: &[AncillaryTerm<f64>],
    t_crit: f64,
    t: [f64; 1],
    std_dev: [f64; 1],
    corr: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    let (output, g) = run(
        Kind::TensionDt,
        terms,
        t_crit,
        1.0,
        t[0],
        std_dev[0],
        corr,
        true,
    )?;
    Ok(Propagated {
        output,
        gradient: [g],
    })
}

#[rustfmt::skip]
#[path = "generated/ancillary.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::sum_of_powers;
    use crate::fluid::AncillaryTerm;

    /// At `t = t_crit`, `theta` is 0, so each positive power is 0 and the sum is 0.
    #[test]
    fn sum_at_the_critical_temperature_is_zero() {
        let terms = [
            AncillaryTerm {
                n: 1.5_f64,
                t: 1.25,
            },
            AncillaryTerm { n: -0.4, t: 2.5 },
        ];
        let s = sum_of_powers(&terms, 4.0, 2.0, "p_crit", 4.0, false).unwrap();
        assert_eq!(s.to_bits(), 0.0_f64.to_bits());
    }
}
