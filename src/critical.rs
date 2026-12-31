//! Critical-point solver and saturation with automatic starts.

use crate::ancillary::{ancillary_liquid_density, ancillary_vapor_density};
use crate::density::{spinodal_densities, stiffness};
use crate::error::{Error, check_positive, check_rule};
use crate::float::Float;
use crate::fluid::{AncillaryTerm, Fluid};
use crate::residual::alphar;
use crate::saturation::{Saturation, saturation_t};

/// A critical point found by [`critical_point`].
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::critical::CriticalPoint;
/// let c = CriticalPoint { t: 1.0_f64, rho: 1.0, p: 0.3, iterations: 4 };
/// assert!(c.p < c.t * c.rho);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CriticalPoint<T> {
    /// Critical temperature in K.
    pub t: T,
    /// Critical molar density in mol/m^3.
    pub rho: T,
    /// Critical pressure in Pa.
    pub p: T,
    /// Number of Newton steps (1 through 100).
    pub iterations: u32,
}

const NO_CRITICAL: Error = Error::NoConvergence {
    reason: "critical point iteration failed",
};

/// Stiffness and its density slope (4th order central difference, step `h delta`).
fn critical_pair<T: Float>(fluid: &Fluid<'_, T>, d: T, tau: T, h: T) -> Result<[T; 2], Error> {
    let s = |x: T| stiffness(fluid, fluid.t_red / tau, x * fluid.rho_red);
    let step = h * d;
    let near = s(d + step)? - s(d - step)?;
    let far = s(d + T::TWO * step)? - s(d - T::TWO * step)?;
    let slope = (T::from_f64(8.0) * near - far) / (T::from_f64(12.0) * step);
    Ok([s(d)?, slope])
}

/// Finds the critical point, where liquid and vapor become the same. Use it to find or check the
/// critical values of your model.
///
/// The critical point, where `dp/drho = d2p/drho2 = 0`, from a start `(t0, rho0)`.
///
/// Newton iteration on `(delta, tau)` for the stiffness `1 + 2 delta a_d + delta^2 a_dd`
/// and its density slope. The third derivative and the Jacobian are finite differences,
/// so the accuracy is about `eps^0.8` relative (`f32`: about 1e-3 or better).
///
/// # How it fits
///
/// Compare this with the model's supplied critical constants before using
/// [`crate::saturation::saturation_t`]. [`crate::density::spinodal_densities`] follows the
/// stability limits below the critical point. Background reading: [Newton's
/// method](https://en.wikipedia.org/wiki/Newton%27s_method).
///
/// # Usage
///
/// Use to find or check the critical constants of a caller fluid. `t0` is in K and
/// `rho0` in mol/m^3, near the critical point (for example the reducing values).
/// Models with non-analytic terms are singular at `delta = 1` or `tau = 1` and can fail.
/// The result is one solution near the start; a model can have more than one.
///
/// # Errors
///
/// [`Error::InvalidInput`] follows `fluid.check()`, finite positive `t0`, then finite
/// `0 < rho0 <= rho_max`. [`Error::NoValue`] reports a non-finite evaluation.
/// [`Error::NoConvergence`] reports a singular step or 100 steps.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::{Fluid, Ideal, PowerTerm, Residual, critical::critical_point};
/// // Made-up fluid with the critical point delta = 1, tau = 1.
/// let power = [
///     PowerTerm { n: -1.0_f64, d: 1, t: 1.0, l: 0, gamma: 0.0 },
///     PowerTerm { n: 1.0 / 6.0, d: 2, t: 1.0, l: 0, gamma: 0.0 },
/// ];
/// let fluid = Fluid {
///     t_red: 1.0, rho_red: 1.0, r: 1.0, molar_mass: 1.0,
///     t_crit: 1.0, p_crit: 1.0 / 3.0, rho_crit: 1.0, rho_max: 4.0,
///     ideal: Ideal { a1: 0.0, a2: 0.0, c: 1.5, power: &[], planck: &[] },
///     residual: Residual { power: &power, gauss: &[], nonanalytic: &[] },
/// };
/// let c = critical_point(&fluid, 1.1, 0.9).unwrap();
/// assert!((c.t - 1.0).abs() < 1e-9 && (c.rho - 1.0).abs() < 1e-9);
/// assert!((c.p - 1.0 / 3.0).abs() < 1e-9);
/// ```
///
/// # See also
///
/// [`crate::density::spinodal_densities`] gives the two densities that merge at this point.
pub fn critical_point<T: Float>(
    fluid: &Fluid<'_, T>,
    t0: T,
    rho0: T,
) -> Result<CriticalPoint<T>, Error> {
    fluid.check()?;
    check_positive("t0", t0)?;
    check_positive("rho0", rho0)?;
    check_rule("rho0", rho0 <= fluid.rho_max, "must not exceed rho_max")?;
    let h = (T::EPSILON.ln() * T::from_f64(0.2)).exp();
    let (mut d, mut tau) = (rho0 / fluid.rho_red, fluid.t_red / t0);
    let mut prev = T::from_f64(f64::INFINITY);
    for iterations in 1..=100 {
        let [s, g] = critical_pair(fluid, d, tau, h)?;
        let (hd, ht) = (h * d, h * tau);
        let [sdp, gdp] = critical_pair(fluid, d + hd, tau, h)?;
        let [sdm, gdm] = critical_pair(fluid, d - hd, tau, h)?;
        let [stp, gtp] = critical_pair(fluid, d, tau + ht, h)?;
        let [stm, gtm] = critical_pair(fluid, d, tau - ht, h)?;
        let (s_d, g_d) = ((sdp - sdm) / (T::TWO * hd), (gdp - gdm) / (T::TWO * hd));
        let (s_t, g_t) = ((stp - stm) / (T::TWO * ht), (gtp - gtm) / (T::TWO * ht));
        let det = s_d * g_t - s_t * g_d;
        let step_d = (s_t * g - s * g_t) / det;
        let step_t = (s * g_d - s_d * g) / det;
        if !(step_d.is_finite() && step_t.is_finite()) {
            return Err(NO_CRITICAL);
        }
        // Limit each step to a quarter of the current value.
        let (rd, rt) = (step_d.abs() / d, step_t.abs() / tau);
        let size = if rd > rt { rd } else { rt };
        let quarter = T::HALF * T::HALF;
        let lam = if size > quarter {
            quarter / size
        } else {
            T::ONE
        };
        d = d + lam * step_d;
        tau = tau + lam * step_t;
        if d * fluid.rho_red > fluid.rho_max {
            return Err(NO_CRITICAL);
        }
        let e = lam * size;
        if e <= T::from_f64(4.0) * T::EPSILON || (e <= h * h && e >= prev) {
            let (t, rho) = (fluid.t_red / tau, d * fluid.rho_red);
            let r = alphar(&fluid.residual, d, tau)?;
            let p = rho * fluid.r * t * (T::ONE + d * r.a_d);
            if !p.is_finite() {
                return Err(Error::NoValue {
                    reason: "critical pressure is not finite",
                });
            }
            return Ok(CriticalPoint {
                t,
                rho,
                p,
                iterations,
            });
        }
        prev = e;
    }
    Err(NO_CRITICAL)
}

/// Finds the liquid and vapor that coexist at a temperature, with starts from your fitted curves.
/// Use it when you have density fits.
///
/// [`crate::saturation_t`] with start densities from two caller ancillary fits.
///
/// # How it fits
///
/// This connects [`crate::ancillary::ancillary_liquid_density`] and
/// [`crate::ancillary::ancillary_vapor_density`] to [`crate::saturation::saturation_t`]. Use
/// [`crate::critical::saturation_t_from_spinodal`] when no fits are available. Background
/// reading: [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method).
///
/// # Usage
///
/// Fits use `fluid.t_crit` and `fluid.rho_crit`; `t` is in K.
///
/// # Errors
///
/// Propagates the liquid fit, the vapor fit and [`crate::saturation_t`], in that order.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::{AncillaryTerm, Error, Float, Fluid};
/// use ricemath_helmholtz::critical::saturation_t_from_ancillary;
/// use ricemath_helmholtz::saturation::Saturation;
/// fn solve<T: Float>(f: &Fluid<'_, T>, fits: [&[AncillaryTerm<T>]; 2], t: T)
///     -> Result<Saturation<T>, Error> {
///     saturation_t_from_ancillary(f, fits[0], fits[1], t)
/// }
/// ```
///
/// # See also
///
/// [`saturation_t_from_spinodal`] needs no fit.
pub fn saturation_t_from_ancillary<T: Float>(
    fluid: &Fluid<'_, T>,
    liquid: &[AncillaryTerm<T>],
    vapor: &[AncillaryTerm<T>],
    t: T,
) -> Result<Saturation<T>, Error> {
    let rho_l0 = ancillary_liquid_density(liquid, fluid.t_crit, fluid.rho_crit, t)?;
    let vapor_start = ancillary_vapor_density(vapor, fluid.t_crit, fluid.rho_crit, t)?;
    saturation_t(fluid, t, rho_l0, vapor_start)
}

/// Bisect `p(rho) = p` on a branch where the pressure increases from `lo` to `hi`.
/// Returns the density and `delta a_d + a + ln(delta)`.
fn branch_root<T: Float>(
    fluid: &Fluid<'_, T>,
    t: T,
    p: T,
    (mut lo, mut hi): (T, T),
) -> Result<(T, T), Error> {
    let tau = fluid.t_red / t;
    for _ in 0..200 {
        let mid = lo + (hi - lo) * T::HALF;
        if hi - lo <= T::from_f64(4.0) * T::EPSILON * mid {
            break;
        }
        let d = mid / fluid.rho_red;
        let r = alphar(&fluid.residual, d, tau)?;
        if mid * fluid.r * t * (T::ONE + d * r.a_d) < p {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let rho = lo + (hi - lo) * T::HALF;
    let d = rho / fluid.rho_red;
    let r = alphar(&fluid.residual, d, tau)?;
    Ok((rho, d * r.a_d + r.a + d.ln()))
}

/// Finds the liquid and vapor that coexist at a temperature without any start from you. Use it
/// when you have no fitted curves.
///
/// Saturation at `t` with no caller start: the Maxwell construction between the spinodals.
///
/// Finds the two spinodals, bisects the pressure between them until the two stable
/// branches have nearly equal Gibbs energy, then polishes with [`crate::saturation_t`].
///
/// # How it fits
///
/// This starts with [`crate::density::spinodal_densities`] and finishes with
/// [`crate::saturation::saturation_t`]. Use [`crate::critical::saturation_t_from_ancillary`] when
/// suitable fitted starts are already available. Background reading:
/// [bisection](https://en.wikipedia.org/wiki/Bisection_method).
///
/// # Usage
///
/// Use when no ancillary fit or previous state exists. `t` is in K, `0 < t < t_crit`.
/// It costs a few thousand residual evaluations.
///
/// # Errors
///
/// [`Error::InvalidInput`] follows `fluid.check()` then `0 < t < t_crit`.
/// Other errors come from [`spinodal_densities`] and [`crate::saturation_t`];
/// [`Error::NoValue`] also reports an empty pressure interval. Very near `t_crit`
/// the spinodals can merge below the scan resolution.
///
/// # Examples
///
/// ```no_run
/// # fn example(fluid: &ricemath_helmholtz::Fluid<'_, f64>) -> Result<(), ricemath_helmholtz::Error> {
/// use ricemath_helmholtz::critical::saturation_t_from_spinodal;
/// let s = saturation_t_from_spinodal(fluid, 300.0)?;
/// assert!(s.rho_l > s.rho_v);
/// # Ok(()) }
/// ```
///
/// # See also
///
/// [`saturation_t_from_ancillary`] starts from fits.
pub fn saturation_t_from_spinodal<T: Float>(
    fluid: &Fluid<'_, T>,
    t: T,
) -> Result<Saturation<T>, Error> {
    fluid.check()?;
    check_positive("t", t)?;
    check_rule("t", t < fluid.t_crit, "must be less than t_crit")?;
    let [vapor_spinodal, liquid_spinodal] = spinodal_densities(fluid, t)?;
    let pressure = |rho: T| -> Result<T, Error> {
        let d = rho / fluid.rho_red;
        let r = alphar(&fluid.residual, d, fluid.t_red / t)?;
        Ok(rho * fluid.r * t * (T::ONE + d * r.a_d))
    };
    let bottom = pressure(liquid_spinodal)?;
    let mut lo = if bottom > T::ZERO { bottom } else { T::ZERO };
    let mut hi = pressure(vapor_spinodal)?;
    if !(vapor_spinodal < liquid_spinodal && lo < hi) {
        return Err(Error::NoValue {
            reason: "no pressure interval between the spinodals",
        });
    }
    let mut start = (fluid.rho_max, T::ZERO);
    for _ in 0..40 {
        let p = lo + (hi - lo) * T::HALF;
        let (rv, kv) = branch_root(fluid, t, p, (T::ZERO, vapor_spinodal))?;
        let (rl, kl) = branch_root(fluid, t, p, (liquid_spinodal, fluid.rho_max))?;
        start = (rl, rv);
        if kl > kv {
            lo = p;
        } else {
            hi = p;
        }
    }
    saturation_t(fluid, t, start.0, start.1)
}

#[rustfmt::skip]
#[path = "generated/critical.rs"]
mod forms;
pub use forms::*;
