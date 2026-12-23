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
