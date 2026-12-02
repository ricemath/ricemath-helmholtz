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

// Checks in the module-doc order, then `s = sum n powf(theta, term.t)`.
fn sum_of_powers<T: Float>(
    terms: &[AncillaryTerm<T>],
    t_crit: T,
    x_crit: T,
    x_name: &'static str,
    t: T,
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
        s = s + term.n * theta.powf(term.t);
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

/// The vapor pressure from the ancillary equation.
///
/// `ln(p / p_crit) = (t_crit / t) * sum n theta^t` with
/// `theta = (t_crit - t) / t_crit`, so `p = p_crit exp((t_crit / t) s)`.
///
/// Input rules (checked in this order): each term, `n` finite and `t` finite and greater
/// than 0; `t_crit` finite and greater than 0; `p_crit` finite and greater than 0; `t`
/// finite, greater than 0 and at most `t_crit`. The method is in the module doc.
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
    let s = sum_of_powers(terms, t_crit, p_crit, "p_crit", t)?;
    finite_value(p_crit * (t_crit / t * s).exp())
}

/// The saturated liquid density from the ancillary equation.
///
/// `rho_l / rho_crit = 1 + sum n theta^t` with `theta = (t_crit - t) / t_crit`.
///
/// Input rules (checked in this order): each term, `n` finite and `t` finite and greater
/// than 0; `t_crit` finite and greater than 0; `rho_crit` finite and greater than 0; `t`
/// finite, greater than 0 and at most `t_crit`. The method is in the module doc.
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
    let s = sum_of_powers(terms, t_crit, rho_crit, "rho_crit", t)?;
    finite_value(rho_crit * (T::ONE + s))
}

/// The saturated vapor density from the ancillary equation.
///
/// `ln(rho_v / rho_crit) = sum n theta^t` with `theta = (t_crit - t) / t_crit`, so
/// `rho_v = rho_crit exp(s)`.
///
/// Input rules (checked in this order): each term, `n` finite and `t` finite and greater
/// than 0; `t_crit` finite and greater than 0; `rho_crit` finite and greater than 0; `t`
/// finite, greater than 0 and at most `t_crit`. The method is in the module doc.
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
    let s = sum_of_powers(terms, t_crit, rho_crit, "rho_crit", t)?;
    finite_value(rho_crit * s.exp())
}

// Derivative with respect to theta; validation is performed by sum_of_powers first.
fn power_slope<T: Float>(terms: &[AncillaryTerm<T>], t_crit: T, t: T) -> T {
    let theta = (t_crit - t) / t_crit;
    let mut s1 = T::ZERO;
    for term in terms {
        s1 = s1 + term.n * term.t * theta.powf(term.t - T::ONE);
    }
    s1
}

/// Surface tension in N/m from a caller-supplied sum of powers.
///
/// # Usage
/// Use finite terms (`n` finite, exponent `t > 0`), positive finite critical
/// constants and temperature `0 < t <= t_crit`, checked in that order.
/// See `spec/ancillary_slopes.yaml` for the sum and derivative formulas.
///
/// # Errors
/// Returns [`Error::InvalidInput`] naming the first invalid field in module order,
/// or [`Error::NoValue`] for a non-finite result, including a singular critical slope.
///
/// # Examples
/// ```
/// use ricemath_helmholtz::{AncillaryTerm, ancillary::surface_tension};
/// let terms = [AncillaryTerm { n: 0.125_f64, t: 1.25 }];
/// let value = surface_tension(&terms, 400.0, 400.0).unwrap();
/// assert_eq!(value.to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # See also
/// [`ancillary_pressure`], [`ancillary_liquid_density`], [`ancillary_vapor_density`].
pub fn surface_tension<T: Float>(terms: &[AncillaryTerm<T>], t_crit: T, t: T) -> Result<T, Error> {
    finite_value(sum_of_powers(terms, t_crit, T::ONE, "t_crit", t)?)
}

/// Temperature slope of surface tension in N/(m K).
///
/// # Usage
/// Use finite terms (`n` finite, exponent `t > 0`), positive finite critical
/// constants and temperature `0 < t <= t_crit`, checked in that order.
/// See `spec/ancillary_slopes.yaml` for the sum and derivative formulas.
///
/// # Errors
/// Returns [`Error::InvalidInput`] naming the first invalid field in module order,
/// or [`Error::NoValue`] for a non-finite result, including a singular critical slope.
///
/// # Examples
/// ```
/// use ricemath_helmholtz::{AncillaryTerm, ancillary::surface_tension_dt};
/// let terms = [AncillaryTerm { n: 0.125_f64, t: 1.25 }];
/// let value = surface_tension_dt(&terms, 400.0, 300.0).unwrap();
/// assert!(value < 0.0);
/// ```
///
/// # See also
/// [`ancillary_pressure`], [`ancillary_liquid_density`], [`ancillary_vapor_density`].
pub fn surface_tension_dt<T: Float>(
    terms: &[AncillaryTerm<T>],
    t_crit: T,
    t: T,
) -> Result<T, Error> {
    sum_of_powers(terms, t_crit, T::ONE, "t_crit", t)?;
    finite_value(-power_slope(terms, t_crit, t) / t_crit)
}

/// Temperature slope of the ancillary pressure in Pa/K.
///
/// # Usage
/// Use finite terms (`n` finite, exponent `t > 0`), positive finite critical
/// constants and temperature `0 < t <= t_crit`, checked in that order.
/// See `spec/ancillary_slopes.yaml` for the sum and derivative formulas.
///
/// # Errors
/// Returns [`Error::InvalidInput`] naming the first invalid field in module order,
/// or [`Error::NoValue`] for a non-finite result, including a singular critical slope.
///
/// # Examples
/// ```
/// use ricemath_helmholtz::{AncillaryTerm, ancillary::ancillary_pressure_dt};
/// let terms = [AncillaryTerm { n: 0.125_f64, t: 1.25 }];
/// let value = ancillary_pressure_dt(&terms, 400.0, 5000.0, 300.0).unwrap();
/// assert!(value < 0.0);
/// ```
///
/// # See also
/// [`ancillary_pressure`], [`ancillary_liquid_density`], [`ancillary_vapor_density`].
pub fn ancillary_pressure_dt<T: Float>(
    terms: &[AncillaryTerm<T>],
    t_crit: T,
    p_crit: T,
    t: T,
) -> Result<T, Error> {
    let s = sum_of_powers(terms, t_crit, p_crit, "p_crit", t)?;
    let p = ancillary_pressure(terms, t_crit, p_crit, t)?;
    finite_value(p * (t_crit / t) * (-power_slope(terms, t_crit, t) / t_crit - s / t))
}

/// Temperature slope of ancillary liquid density in mol/(m^3 K).
///
/// # Usage
/// Use finite terms (`n` finite, exponent `t > 0`), positive finite critical
/// constants and temperature `0 < t <= t_crit`, checked in that order.
/// See `spec/ancillary_slopes.yaml` for the sum and derivative formulas.
///
/// # Errors
/// Returns [`Error::InvalidInput`] naming the first invalid field in module order,
/// or [`Error::NoValue`] for a non-finite result, including a singular critical slope.
///
/// # Examples
/// ```
/// use ricemath_helmholtz::{AncillaryTerm, ancillary::ancillary_liquid_density_dt};
/// let terms = [AncillaryTerm { n: 0.125_f64, t: 1.25 }];
/// let value = ancillary_liquid_density_dt(&terms, 400.0, 5000.0, 300.0).unwrap();
/// assert!(value < 0.0);
/// ```
///
/// # See also
/// [`ancillary_pressure`], [`ancillary_liquid_density`], [`ancillary_vapor_density`].
pub fn ancillary_liquid_density_dt<T: Float>(
    terms: &[AncillaryTerm<T>],
    t_crit: T,
    rho_crit: T,
    t: T,
) -> Result<T, Error> {
    sum_of_powers(terms, t_crit, rho_crit, "rho_crit", t)?;
    finite_value(-rho_crit * power_slope(terms, t_crit, t) / t_crit)
}

/// Temperature slope of ancillary vapor density in mol/(m^3 K).
///
/// # Usage
/// Use finite terms (`n` finite, exponent `t > 0`), positive finite critical
/// constants and temperature `0 < t <= t_crit`, checked in that order.
/// See `spec/ancillary_slopes.yaml` for the sum and derivative formulas.
///
/// # Errors
/// Returns [`Error::InvalidInput`] naming the first invalid field in module order,
/// or [`Error::NoValue`] for a non-finite result, including a singular critical slope.
///
/// # Examples
/// ```
/// use ricemath_helmholtz::{AncillaryTerm, ancillary::ancillary_vapor_density_dt};
/// let terms = [AncillaryTerm { n: 0.125_f64, t: 1.25 }];
/// let value = ancillary_vapor_density_dt(&terms, 400.0, 5000.0, 300.0).unwrap();
/// assert!(value < 0.0);
/// ```
///
/// # See also
/// [`ancillary_pressure`], [`ancillary_liquid_density`], [`ancillary_vapor_density`].
pub fn ancillary_vapor_density_dt<T: Float>(
    terms: &[AncillaryTerm<T>],
    t_crit: T,
    rho_crit: T,
    t: T,
) -> Result<T, Error> {
    let s = sum_of_powers(terms, t_crit, rho_crit, "rho_crit", t)?;
    finite_value(-rho_crit * s.exp() * power_slope(terms, t_crit, t) / t_crit)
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
        let s = sum_of_powers(&terms, 4.0, 2.0, "p_crit", 4.0).unwrap();
        assert_eq!(s.to_bits(), 0.0_f64.to_bits());
    }
}
