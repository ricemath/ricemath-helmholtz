//! The second and third virial coefficients, Boyle temperature and dilute-gas JT functions.
//!
//! Status: implemented. Row `VIRIAL-COEFFICIENTS` writes this module and its test file
//! `tests/virial.rs`, and sets `status: implemented` in `spec/virial.yaml`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes). `t` in K; `B` in m^3/mol; `C` in m^6/mol^2.
//!
//! ```text
//! pub fn virial_b<T: Float>(fluid: &Fluid<'_, T>, t: T) -> Result<T, Error>
//! pub fn virial_c<T: Float>(fluid: &Fluid<'_, T>, t: T) -> Result<T, Error>
//! pub fn boyle_temperature<T: Float>(fluid: &Fluid<'_, T>, t_lo: T, t_hi: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture (arguments; output) |
//! |---|---|---|
//! | `spec/virial.yaml` | the three | `virial_b (fluid, t)`, `virial_c (fluid, t)`, `boyle_temperature (fluid, t_lo, t_hi)` |
//!
//! Input rules (checked first, in this order): `fluid.check()`; `virial_b`, `virial_c`: `t`
//! finite and greater than 0 (`t`); `boyle_temperature`: `t_lo` finite and greater than 0
//! (`t_lo`), `t_hi` finite and greater than `t_lo` (`t_hi`).
//!
//! Method (keep it: the tolerance factors were measured for it with a float mirror,
//! `tools/oracle/mirror.py`). The seed function `alphar` accepts `delta = 0` and gives the
//! limits there:
//!
//! ```text
//! r = alphar(&fluid.residual, 0, t_red / t)?
//! virial_b = r.a_d / rho_red;   virial_c = r.a_dd / (rho_red rho_red)
//! boyle_temperature: b_lo = B(t_lo); b_hi = B(t_hi); b_lo = 0: t_lo; b_hi = 0: t_hi
//!     (b_lo > 0) == (b_hi > 0): Error::NoValue (no sign change)
//!     lo = t_lo; hi = t_hi; up to 200 times: m = lo + (hi - lo) / 2   (as lo + HALF (hi - lo))
//!         m <= lo or m >= hi: return m;  bm = B(m); bm = 0: return m
//!         (bm > 0) == (b_lo > 0): lo = m, b_lo = bm; else hi = m
//!     return m
//! ```
//!
//! For the temperature derivative and zero-density Joule-Thomson coefficient:
//!
//! ```text
//! tau = t_red / t; r = alphar(residual, 0, tau)
//! dB/dT = -(tau / t) r.a_dt / rho_red
//! cp0 = R (1 - tau tau alpha0(ideal, 1, tau).a_tt)
//! mu_jt0 = (t dB/dT - B) / cp0
//! inversion temperature: bisect t dB/dT - B over (t_lo, t_hi]
//! ```

use crate::error::{Error, check_positive, check_rule};
use crate::float::Float;
use crate::fluid::Fluid;
use crate::ideal::alpha0;
use crate::residual::alphar;

/// `B` and `C` from the limits of [`alphar`] at `delta = 0`, before the finite check.
fn coefficients<T: Float>(fluid: &Fluid<'_, T>, t: T) -> Result<(T, T), Error> {
    fluid.check()?;
    check_positive("t", t)?;
    let r = alphar(&fluid.residual, T::ZERO, fluid.t_red / t)?;
    let rho = fluid.rho_red;
    Ok((r.a_d / rho, r.a_dd / (rho * rho)))
}

/// `Ok(value)` when it is finite, otherwise [`Error::NoValue`].
fn finite_value<T: Float>(value: T) -> Result<T, Error> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(Error::NoValue {
            reason: "the result is not a finite value of the type",
        })
    }
}

/// Finds the first correction to ideal-gas behavior as density rises. Use it for a gas at low
/// density.
///
/// The second virial coefficient `B = alphar_delta(0, tau) / rho_red`, in m^3/mol.
///
/// `tau = t_red / t`. Input rules (checked in this order): [`Fluid::check`]; `t` finite and
/// greater than 0. The value is the limit of [`alphar`] at `delta = 0`. The method is in
/// the module doc.
///
/// # How it fits
///
/// Use [`crate::virial::virial_c`] for the next correction, [`crate::virial::virial_b_dt`] for
/// temperature dependence, or [`crate::state::state`] for properties at a finite density.
/// Background reading: [virial expansion](https://en.wikipedia.org/wiki/Virial_expansion).
///
/// # Usage
///
/// Use it for the first density correction to the ideal gas, `z = 1 + B rho + ...`. For a
/// finite density, use [`state`](crate::state()); for the next term, [`virial_c`].
/// Input: `t` in K, finite and greater than 0 (fixtures: 100 K to 4000 K), `f32` or `f64`.
/// The result is molar, in m^3/mol, and is often negative.
/// Common mistakes: a temperature in °C, or reading the result as cm^3/mol or m^3/kg.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: a bad field of `fluid` (named); `t` not finite or not greater
///   than 0 (named `t`); or `t_red / t` leaves the range of the type (named `tau`).
/// - [`Error::NoValue`]: [`alphar`] has no finite value, or `B` is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::virial_b;
/// use ricemath_helmholtz::{Fluid, Ideal, PowerTerm, Residual};
/// // one made-up term: at delta = 0, alphar_delta = n, so B = n / rho_red = -1/8
/// let power = [PowerTerm { n: -1.0_f64, d: 1, t: 0.0, l: 0, gamma: 0.0 }];
/// let fluid = Fluid {
///     t_red: 100.0, rho_red: 8.0, r: 1.0, molar_mass: 0.125,
///     t_crit: 100.0, p_crit: 1.0, rho_crit: 4.0, rho_max: 20.0,
///     ideal: Ideal { a1: 0.0, a2: 0.0, c: 1.5, power: &[], planck: &[] },
///     residual: Residual { power: &power, gauss: &[], nonanalytic: &[] },
/// };
/// let b = virial_b(&fluid, 250.0).unwrap();
/// assert!((b + 0.125).abs() <= 1e-12);
/// ```
///
/// # See also
///
/// - [`virial_c`]: the third virial coefficient, the next term in density.
/// - [`boyle_temperature`]: the temperature at which `B` is 0.
/// - [`state`](crate::state()): `z` and the other properties at a finite density.
/// - [`alphar`]: the residual derivatives whose limit at `delta = 0` gives `B`.
/// # References
///
/// - Method: `docs/methods/virial.md#virial_b`.
/// - Status: complete (derived).
pub fn virial_b<T: Float>(fluid: &Fluid<'_, T>, t: T) -> Result<T, Error> {
    finite_value(coefficients(fluid, t)?.0)
}

/// Finds the next correction to ideal-gas behavior at low density. Use it when the first
/// correction alone is not enough.
///
/// The third virial coefficient `C = alphar_delta_delta(0, tau) / rho_red^2`, in m^6/mol^2.
///
/// `tau = t_red / t`. Input rules (checked in this order): [`Fluid::check`]; `t` finite and
/// greater than 0. The value is the second derivative limit of [`alphar`] at `delta = 0`.
/// The method is in the module doc.
///
/// # How it fits
///
/// Combine it with [`crate::virial::virial_b`] for a longer low-density expansion. Use
/// [`crate::state::state`] when the full model at a specified density is needed. Background
/// reading: [virial expansion](https://en.wikipedia.org/wiki/Virial_expansion).
///
/// # Usage
///
/// Use it with [`virial_b`] for the second density correction, `z = 1 + B rho + C rho^2`.
/// The series is for low density; at a finite density, use [`state`](crate::state()).
/// Input: `t` in K, finite and greater than 0 (fixtures: 100 K to 4000 K), `f32` or `f64`.
/// The result is molar, in m^6/mol^2.
/// Common mistakes: a temperature in °C, or reading the result as cm^6/mol^2.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: a bad field of `fluid` (named); `t` not finite or not greater
///   than 0 (named `t`); or `t_red / t` leaves the range of the type (named `tau`).
/// - [`Error::NoValue`]: [`alphar`] has no finite value, or `C` is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::virial_c;
/// use ricemath_helmholtz::{Fluid, Ideal, PowerTerm, Residual};
/// // one made-up term with d = 2: at delta = 0, alphar_delta_delta = 2 n, so C = 2/64
/// let power = [PowerTerm { n: 1.0_f64, d: 2, t: 0.0, l: 0, gamma: 0.0 }];
/// let fluid = Fluid {
///     t_red: 100.0, rho_red: 8.0, r: 1.0, molar_mass: 0.125,
///     t_crit: 100.0, p_crit: 1.0, rho_crit: 4.0, rho_max: 20.0,
///     ideal: Ideal { a1: 0.0, a2: 0.0, c: 1.5, power: &[], planck: &[] },
///     residual: Residual { power: &power, gauss: &[], nonanalytic: &[] },
/// };
/// let c = virial_c(&fluid, 250.0).unwrap();
/// assert!((c - 0.03125).abs() <= 1e-12);
/// ```
///
/// # See also
///
/// - [`virial_b`]: the second virial coefficient, the first term in density.
/// - [`boyle_temperature`]: the temperature at which `B` (not `C`) is 0.
/// - [`state`](crate::state()): `z` and the other properties at a finite density.
/// - [`alphar`]: the residual derivatives whose limit at `delta = 0` gives `C`.
/// # References
///
/// - Method: `docs/methods/virial.md#virial_c`.
/// - Status: complete (derived).
pub fn virial_c<T: Float>(fluid: &Fluid<'_, T>, t: T) -> Result<T, Error> {
    finite_value(coefficients(fluid, t)?.1)
}

/// Finds a temperature where the first low-density correction to ideal-gas behavior is zero. Use
/// it to locate a Boyle temperature within your chosen limits.
///
/// The Boyle temperature in `(t_lo, t_hi]`: the root of [`virial_b`] by bisection, in K.
///
/// Input rules (checked in this order): [`Fluid::check`]; `t_lo` finite and greater than 0;
/// `t_hi` finite and greater than `t_lo`. Up to 200 steps, `m = lo + (1/2) (hi - lo)`. A
/// zero of `B` at an end or at `m` returns that temperature. The same sign at both ends is
/// [`Error::NoValue`]. The method is in the module doc.
///
/// # How it fits
///
/// Use [`crate::virial::virial_b`] to inspect the correction directly.
/// [`crate::virial::joule_thomson_inversion_zero_density`] finds a different zero related to
/// cooling during a pressure drop. Background reading:
/// [Bisection](https://en.wikipedia.org/wiki/Bisection_method).
///
/// # Usage
///
/// Use it to find where a gas is closest to ideal at low density (`B = 0`). For `B` at a
/// known temperature, use [`virial_b`].
/// Inputs: `t_lo` and `t_hi` in K, finite, with `0 < t_lo < t_hi`; `f32` or `f64`.
/// The interval must bracket the root: `B` needs opposite signs at the two ends (or a zero
/// at an end). With two roots inside, the signs can agree and the call fails.
/// Common mistakes: limits in °C, or `t_lo` and `t_hi` swapped.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: a bad field of `fluid` (named); `t_lo` not finite or not
///   greater than 0; `t_hi` not finite or not greater than `t_lo`; or `t_red / T` leaves
///   the range of the type (named `tau`).
/// - [`Error::NoValue`]: `B` does not change sign on the interval, or [`virial_b`] has no
///   finite value at a temperature that the search evaluates.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::boyle_temperature;
/// use ricemath_helmholtz::{Fluid, Ideal, PowerTerm, Residual};
/// // made-up terms: B is 0 when tau = 1/2, so T = 2 t_red = 200 K
/// let power = [
///     PowerTerm { n: -1.0_f64, d: 1, t: 1.0, l: 0, gamma: 0.0 },
///     PowerTerm { n: 0.5, d: 1, t: 0.0, l: 0, gamma: 0.0 },
/// ];
/// let fluid = Fluid {
///     t_red: 100.0, rho_red: 8.0, r: 1.0, molar_mass: 0.125,
///     t_crit: 100.0, p_crit: 1.0, rho_crit: 4.0, rho_max: 20.0,
///     ideal: Ideal { a1: 0.0, a2: 0.0, c: 1.5, power: &[], planck: &[] },
///     residual: Residual { power: &power, gauss: &[], nonanalytic: &[] },
/// };
/// let t = boyle_temperature(&fluid, 100.0, 300.0).unwrap();
/// assert!((t - 200.0).abs() <= 1e-6);
/// ```
///
/// # See also
///
/// - [`virial_b`]: the function whose root this finds.
/// - [`virial_c`]: the third virial coefficient, which can be non-zero at this temperature.
/// - [`state`](crate::state()): `z` at a finite density and this temperature.
/// # References
///
/// - Method: `docs/methods/virial.md#boyle_temperature`.
/// - Status: complete (definition).
pub fn boyle_temperature<T: Float>(fluid: &Fluid<'_, T>, t_lo: T, t_hi: T) -> Result<T, Error> {
    fluid.check()?;
    check_positive("t_lo", t_lo)?;
    check_rule(
        "t_hi",
        t_hi.is_finite() && t_hi > t_lo,
        "must be finite and greater than t_lo",
    )?;
    let mut lo = t_lo;
    let mut hi = t_hi;
    let mut b_lo = virial_b(fluid, lo)?;
    let b_hi = virial_b(fluid, hi)?;
    if b_lo.abs() <= T::ZERO {
        return Ok(lo);
    }
    if b_hi.abs() <= T::ZERO {
        return Ok(hi);
    }
    if (b_lo > T::ZERO) == (b_hi > T::ZERO) {
        return Err(Error::NoValue {
            reason: "B does not change sign on the interval",
        });
    }
    // Separate multiply and add: the fixture mirror uses `lo + HALF * (hi - lo)`, not `fma`.
    let mut mid = lo;
    for _ in 0..200 {
        let span = hi - lo;
        let half_span = T::HALF * span;
        mid = lo + half_span;
        if mid <= lo || mid >= hi {
            return Ok(mid);
        }
        let b_mid = virial_b(fluid, mid)?;
        if b_mid.abs() <= T::ZERO {
            return Ok(mid);
        }
        if (b_mid > T::ZERO) == (b_lo > T::ZERO) {
            lo = mid;
            b_lo = b_mid;
        } else {
            hi = mid;
        }
    }
    Ok(mid)
}

/// Finds how the first low-density gas correction changes with temperature. Use it to study
/// temperature effects in a dilute gas.
///
/// Temperature derivative of the second virial coefficient, in m^3/(mol K).
///
/// Input rules match [`virial_b`]. The method uses the mixed derivative of `alphar` at
/// zero density. See the module doc.
///
/// # How it fits
///
/// This differentiates [`crate::virial::virial_b`] and supplies the temperature term used by
/// [`crate::virial::joule_thomson_zero_density`]. Background reading: [chain
/// rule](https://en.wikipedia.org/wiki/Chain_rule).
///
/// # Usage
///
/// Use it to measure how the low-density correction changes with temperature, or to
/// form the zero-density Joule-Thomson numerator `t * B'(t) - B(t)`.
/// Supply `t` in K, finite and positive, in either `f32` or `f64`. The result uses
/// molar units, m^3/(mol K).
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid fluid data or `t`, and [`Error::NoValue`]
/// when the derivative is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::virial::virial_b_dt;
/// use ricemath_helmholtz::{Fluid, Ideal, PowerTerm, Residual};
/// // Made-up terms: B = (0.5 - tau) / rho_red.
/// let power = [
///     PowerTerm { n: -1.0_f64, d: 1, t: 1.0, l: 0, gamma: 0.0 },
///     PowerTerm { n: 0.5, d: 1, t: 0.0, l: 0, gamma: 0.0 },
/// ];
/// let fluid = Fluid {
///     t_red: 100.0, rho_red: 8.0, r: 1.0, molar_mass: 0.125,
///     t_crit: 100.0, p_crit: 1.0, rho_crit: 4.0, rho_max: 20.0,
///     ideal: Ideal { a1: 0.0, a2: 0.0, c: 1.5, power: &[], planck: &[] },
///     residual: Residual { power: &power, gauss: &[], nonanalytic: &[] },
/// };
/// let derivative = virial_b_dt(&fluid, 200.0).unwrap();
/// assert!((derivative - 0.0003125).abs() <= 1e-12);
/// ```
///
/// # See also
///
/// - [`virial_b`]: the second virial coefficient being differentiated.
/// - [`joule_thomson_zero_density`]: the coefficient computed from `B` and its derivative.
/// # References
///
/// - Method: `docs/methods/virial.md#virial_b_dt`.
/// - Status: complete (derived).
pub fn virial_b_dt<T: Float>(fluid: &Fluid<'_, T>, t: T) -> Result<T, Error> {
    fluid.check()?;
    check_positive("t", t)?;
    let tau = fluid.t_red / t;
    let r = alphar(&fluid.residual, T::ZERO, tau)?;
    finite_value(-(tau / t) * r.a_dt / fluid.rho_red)
}

/// Finds whether a very dilute gas cools or warms during a pressure drop at fixed enthalpy. Use
/// it for the limit as gas density approaches zero.
///
/// Zero-density Joule-Thomson coefficient, in K/Pa.
///
/// Input rules match [`virial_b`]. The ideal isobaric heat capacity is
/// `R (1 - tau^2 alpha0_tt)`. See the module doc.
///
/// # How it fits
///
/// This uses [`crate::virial::virial_b`] and [`crate::virial::virial_b_dt`]. Use
/// [`crate::state::state_derived`] for the response at a specified finite density. Background
/// reading: [Joule-Thomson relation](https://en.wikipedia.org/wiki/Joule%E2%80%93Thomson_effect).
///
/// # Usage
///
/// Use it for the limiting temperature response to an isenthalpic pressure change
/// as density tends to zero. Supply `t` in K, finite and positive, in either `f32`
/// or `f64`; the result is in K/Pa. This limit does not describe a finite-density
/// state. The caller's ideal terms determine the ideal isobaric heat capacity.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid fluid data or `t`, and [`Error::NoValue`]
/// when a required value is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::virial::joule_thomson_zero_density;
/// use ricemath_helmholtz::{Fluid, Ideal, PowerTerm, Residual};
/// // Made-up terms: B = (0.5 - tau) / rho_red.
/// let power = [
///     PowerTerm { n: -1.0_f64, d: 1, t: 1.0, l: 0, gamma: 0.0 },
///     PowerTerm { n: 0.5, d: 1, t: 0.0, l: 0, gamma: 0.0 },
/// ];
/// let fluid = Fluid {
///     t_red: 100.0, rho_red: 8.0, r: 1.0, molar_mass: 0.125,
///     t_crit: 100.0, p_crit: 1.0, rho_crit: 4.0, rho_max: 20.0,
///     ideal: Ideal { a1: 0.0, a2: 0.0, c: 1.5, power: &[], planck: &[] },
///     residual: Residual { power: &power, gauss: &[], nonanalytic: &[] },
/// };
/// let mu = joule_thomson_zero_density(&fluid, 200.0).unwrap();
/// assert!((mu - 0.025).abs() <= 1e-12);
/// ```
///
/// # See also
///
/// - [`virial_b_dt`]: the temperature derivative used in the numerator.
/// - [`joule_thomson_inversion_zero_density`]: a temperature where the numerator is zero.
/// # References
///
/// - Method: `docs/methods/virial.md#joule_thomson_zero_density`.
/// - Status: complete (derived).
pub fn joule_thomson_zero_density<T: Float>(fluid: &Fluid<'_, T>, t: T) -> Result<T, Error> {
    fluid.check()?;
    check_positive("t", t)?;
    let tau = fluid.t_red / t;
    let b = virial_b(fluid, t)?;
    let db = virial_b_dt(fluid, t)?;
    let ideal = alpha0(&fluid.ideal, T::ONE, tau)?;
    let cp0 = fluid.r * (T::ONE - tau * tau * ideal.a_tt);
    finite_value((t * db - b) / cp0)
}

/// Finds where a very dilute gas changes between cooling and warming during a pressure drop. Use
/// it to locate this change within a temperature interval.
///
/// Temperature where the zero-density Joule-Thomson coefficient is zero, by bisection.
///
/// Input rules and stopping method match [`boyle_temperature`]. A bracket without a sign
/// change returns [`Error::NoValue`].
///
/// # How it fits
///
/// Use [`crate::virial::joule_thomson_zero_density`] to evaluate the limiting response. Use
/// [`crate::virial::boyle_temperature`] to locate a zero of the second virial coefficient
/// instead. Background reading: [Bisection](https://en.wikipedia.org/wiki/Bisection_method).
///
/// # Usage
///
/// Use it to locate a zero of `t * B'(t) - B(t)` in a caller-supplied bracket.
/// Supply finite temperatures in K with `0 < t_lo < t_hi`, in either `f32` or
/// `f64`. The numerator must change sign across the interval or be zero at an
/// endpoint. The result is a temperature in K; a bracket can contain multiple roots.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid fluid data or bracket endpoints, and
/// [`Error::NoValue`] when the root is not bracketed or a required value is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::virial::joule_thomson_inversion_zero_density;
/// use ricemath_helmholtz::{Fluid, Ideal, PowerTerm, Residual};
/// // Made-up terms: B = (0.5 - tau) / rho_red.
/// let power = [
///     PowerTerm { n: -1.0_f64, d: 1, t: 1.0, l: 0, gamma: 0.0 },
///     PowerTerm { n: 0.5, d: 1, t: 0.0, l: 0, gamma: 0.0 },
/// ];
/// let fluid = Fluid {
///     t_red: 100.0, rho_red: 8.0, r: 1.0, molar_mass: 0.125,
///     t_crit: 100.0, p_crit: 1.0, rho_crit: 4.0, rho_max: 20.0,
///     ideal: Ideal { a1: 0.0, a2: 0.0, c: 1.5, power: &[], planck: &[] },
///     residual: Residual { power: &power, gauss: &[], nonanalytic: &[] },
/// };
/// let t = joule_thomson_inversion_zero_density(&fluid, 200.0, 600.0).unwrap();
/// assert!((t - 400.0).abs() <= 1e-10);
/// ```
///
/// # See also
///
/// - [`joule_thomson_zero_density`]: evaluate the limiting coefficient at a known temperature.
/// - [`boyle_temperature`]: find a zero of `B`, rather than of `t * B'(t) - B(t)`.
/// # References
///
/// - Method: `docs/methods/virial.md#joule_thomson_inversion_zero_density`.
/// - Status: complete (definition).
pub fn joule_thomson_inversion_zero_density<T: Float>(
    fluid: &Fluid<'_, T>,
    t_lo: T,
    t_hi: T,
) -> Result<T, Error> {
    fluid.check()?;
    check_positive("t_lo", t_lo)?;
    check_rule(
        "t_hi",
        t_hi.is_finite() && t_hi > t_lo,
        "must be finite and greater than t_lo",
    )?;
    let residual = |t: T| -> Result<T, Error> {
        finite_value(t * virial_b_dt(fluid, t)? - virial_b(fluid, t)?)
    };
    let mut lo = t_lo;
    let mut hi = t_hi;
    let mut f_lo = residual(lo)?;
    let f_hi = residual(hi)?;
    if f_lo == T::ZERO {
        return Ok(lo);
    }
    if f_hi == T::ZERO {
        return Ok(hi);
    }
    if (f_lo > T::ZERO) == (f_hi > T::ZERO) {
        return Err(Error::NoValue {
            reason: "zero-density Joule-Thomson numerator does not change sign on interval",
        });
    }
    let mut mid = lo;
    for _ in 0..200 {
        mid = lo + T::HALF * (hi - lo);
        if mid <= lo || mid >= hi {
            return Ok(mid);
        }
        let f_mid = residual(mid)?;
        if f_mid == T::ZERO {
            return Ok(mid);
        }
        if (f_mid > T::ZERO) == (f_lo > T::ZERO) {
            lo = mid;
            f_lo = f_mid;
        } else {
            hi = mid;
        }
    }
    Ok(mid)
}

#[rustfmt::skip]
#[path = "generated/virial.rs"]
mod forms;
pub use forms::*;

use num_core::measured::{Measured, Uncertain, UncertainError};

/// Finds [`virial_b`] and its standard deviation from a measured temperature with fixed fluid coefficients.
/// Use it to propagate independent measurement standard deviations through this calculation.
///
/// Precision: f64; the value retains the bits of the plain call.
/// The standard deviation uses the independent first-order rule.
///
/// # Errors
///
/// Returns `Unavailable` if the plain call fails or no single finite slope exists.
///
/// # Examples
///
/// ```
/// # use ricemath_helmholtz::Fluid;
/// # use num_core::measured::Measured;
/// # fn example(fluid: &Fluid<'_, f64>) {
/// let result = ricemath_helmholtz::virial::virial_b_u(
///     fluid, Measured::new(300.0, 0.1).unwrap());
/// # }
/// ```
/// # Usage
///
/// Pass measured inputs in the same SI units as [`virial_b`].
///
/// # See also
///
/// [`virial_b`] evaluates exact input values.
///
/// # How it fits
///
/// It wraps [`virial_b`] using [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # References
///
/// Same method as `virial_b`; its entry holds the sources.
pub fn virial_b_u(
    fluid: &Fluid<'_, f64>,
    t: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    use num_core::measured::{Unavailable, Warning, WarningKind};
    let unavailable = |_| {
        UncertainError::Unavailable(Unavailable {
            reason: "plain function or analytic slope is unavailable",
        })
    };
    let value = virial_b(fluid, t.value()).map_err(unavailable)?;
    let std_dev = if t.std_dev() == 0.0 {
        0.0
    } else {
        (virial_b_dt(fluid, t.value()).map_err(unavailable)? * t.std_dev()).abs()
    };
    if !std_dev.is_finite() {
        return Err(unavailable(Error::NoValue {
            reason: "uncertainty overflow",
        }));
    }
    let warning = (t.std_dev() > 0.0 && t.value() <= 2.0 * t.std_dev()).then_some(Warning {
        kind: WarningKind::NearLimit,
        input: "t",
    });
    Ok(Uncertain {
        value,
        std_dev,
        warning,
    })
}

/// [`virial_c`] with a measured temperature and fixed fluid coefficients.
/// Use it to propagate independent measurement standard deviations through this calculation.
///
/// Precision: f64; the value retains the bits of the plain call.
/// The standard deviation uses the independent first-order rule.
///
/// # Errors
///
/// Returns `Unavailable` if the plain call fails or no single finite slope exists.
///
/// # Examples
///
/// ```
/// # use ricemath_helmholtz::Fluid;
/// # use num_core::measured::Measured;
/// # fn example(fluid: &Fluid<'_, f64>) {
/// let result = ricemath_helmholtz::virial::virial_c_u(
///     fluid, Measured::new(300.0, 0.1).unwrap());
/// # }
/// ```
/// # Usage
///
/// Pass measured inputs in the same SI units as [`virial_c`].
///
/// # See also
///
/// [`virial_c`] evaluates exact input values.
///
/// # How it fits
///
/// It wraps [`virial_c`] using [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # References
///
/// Same method as `virial_c`; its entry holds the sources.
pub fn virial_c_u(
    fluid: &Fluid<'_, f64>,
    t: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    crate::numeric_slope::scalar(|&[t]| virial_c(fluid, t), &["t"], &[t])
}

/// [`joule_thomson_zero_density`] with a measured temperature and fixed fluid coefficients.
/// Use it to propagate independent measurement standard deviations through this calculation.
///
/// Precision: f64; the value retains the bits of the plain call.
/// The standard deviation uses the independent first-order rule.
///
/// # Errors
///
/// Returns `Unavailable` if the plain call fails or no single finite slope exists.
///
/// # Examples
///
/// ```
/// # use ricemath_helmholtz::Fluid;
/// # use num_core::measured::Measured;
/// # fn example(fluid: &Fluid<'_, f64>) {
/// let result = ricemath_helmholtz::virial::joule_thomson_zero_density_u(
///     fluid, Measured::new(300.0, 0.1).unwrap());
/// # }
/// ```
/// # Usage
///
/// Pass measured inputs in the same SI units as [`joule_thomson_zero_density`].
///
/// # See also
///
/// [`joule_thomson_zero_density`] evaluates exact input values.
///
/// # How it fits
///
/// It wraps [`joule_thomson_zero_density`] using [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # References
///
/// Same method as `joule_thomson_zero_density`; its entry holds the sources.
pub fn joule_thomson_zero_density_u(
    fluid: &Fluid<'_, f64>,
    t: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    crate::numeric_slope::scalar(|&[t]| joule_thomson_zero_density(fluid, t), &["t"], &[t])
}

#[cfg(test)]
mod tests {
    use super::finite_value;
    use crate::error::Error;
    use crate::float::Float;

    /// Overflow and NaN are not a coefficient. No fixture row hits this branch.
    #[test]
    fn a_non_finite_coefficient_is_no_value() {
        assert!(matches!(
            finite_value(f64::MAX * 2.0),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            finite_value(f32::MAX * 2.0),
            Err(Error::NoValue { .. })
        ));
        assert!(finite_value(f64::NAN).is_err());
        let zero = finite_value(-0.0_f64).unwrap();
        assert!(Float::abs(zero) <= Float::ZERO);
    }
}
