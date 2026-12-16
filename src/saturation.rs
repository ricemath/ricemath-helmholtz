//! The saturation state at a given temperature (vapor-liquid equilibrium of a pure fluid).
//!
//! Status: implemented. Row `SATURATION-AT-T`, spec `spec/saturation.yaml`, tests
//! `tests/saturation.rs`.
//!
//! Type and function to write (keep each signature exactly; the spec file holds the formula,
//! the input rules, the citations and the routes). `t` in K; the start densities and the
//! results in mol/m^3, `p` in Pa.
//!
//! ```text
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub struct Saturation<T> { pub p: T, pub rho_l: T, pub rho_v: T, pub iterations: u32 }
//! pub fn saturation_t<T: Float>(fluid: &Fluid<'_, T>, t: T, rho_l0: T, rho_v0: T) -> Result<Saturation<T>, Error>
//! ```
//!
//! | Spec | Functions | Fixture (arguments; output) |
//! |---|---|---|
//! | `spec/saturation.yaml` | `saturation_t` | `saturation_t (fluid, t, rho_l0, rho_v0, out)`: out 0 `p`, 1 `rho_l`, 2 `rho_v` |
//!
//! Input rules (checked first, in this order): `fluid.check()`; `t` finite, greater than 0
//! and less than `fluid.t_crit` (name `t`); `rho_l0` finite and greater than 0 (`rho_l0`);
//! `rho_v0` finite, greater than 0 and less than `rho_l0` (`rho_v0`).
//!
//! Method: Newton on the reduced densities for equal pressure and equal Gibbs energy in the
//! form of Akasaka (2008) (keep it: the tolerance factors of the fixture rows were measured
//! for it with a float mirror, `tools/oracle/mirror.py`). `eps = T::EPSILON`:
//!
//! ```text
//! tau = t_red / t;  dl = rho_l0 / rho_red;  dv = rho_v0 / rho_red;  prev = +infinity
//! at a delta: r = alphar(&fluid.residual, delta, tau)?; x1 = delta r.a_d
//!     J = delta (1 + x1);  K = x1 + r.a + ln(delta)
//!     Jd = 1 + 2 x1 + delta delta r.a_dd;  Kd = 2 r.a_d + delta r.a_dd + 1 / delta
//! up to 100 steps (iterations = the step count):
//!     det = Jd_v Kd_l - Jd_l Kd_v;  dk = K_v - K_l;  dj = J_v - J_l
//!     sl = (dk Jd_v - dj Kd_v) / det;  sv = (dk Jd_l - dj Kd_l) / det
//!     dl = dl + sl;  dv = dv + sv
//!     not (dl > dv > 0) or not finite: Error::NoConvergence
//!     e = max(|sl| / dl, |sv| / dv)
//!     e <= 4 eps, or (e <= 1024 eps and e >= prev): stop;  prev = e
//! 100 steps: Error::NoConvergence
//! dl - dv <= 2^-20 dl: Error::NoConvergence (the trivial solution)
//! p = rho_v R t (1 + x1 at dv);  rho_l = dl rho_red;  rho_v = dv rho_red
//! ```
//!
//! The start densities come from the caller (for example from the ancillary equations of the
//! module `ancillary`). Near the critical temperature the start must be close: the fixture
//! starts are 5 % of the density gap outside the solution.

use crate::ancillary::{ancillary_liquid_density, ancillary_vapor_density};
use crate::density::spinodal_densities;
use crate::error::{Error, check_positive, check_rule};
use crate::float::Float;
use crate::fluid::{AncillaryTerm, Fluid, Residual};
use crate::residual::alphar;
use crate::state::state;

/// Saturated liquid-to-vapor enthalpy and entropy changes and pressure slope.
///
/// Construct with [`vaporization`]. The embedded saturation state is computed first.
/// The fields use J/mol, J/(mol K), and Pa/K, respectively.
///
/// # Errors
///
/// This type stores fields without validation. [`vaporization`] returns `NoValue` for
/// non-finite property calculations.
///
/// # Examples
///
/// A made-up polynomial fluid:
/// ```
/// use ricemath_helmholtz::{Fluid, Ideal, PowerTerm, Residual};
/// use ricemath_helmholtz::saturation::vaporization;
/// let power = [
///     PowerTerm { n: -1.0_f64, d: 1, t: 1.0, l: 0, gamma: 0.0 },
///     PowerTerm { n: 1.0 / 6.0, d: 2, t: 0.0, l: 0, gamma: 0.0 },
/// ];
/// let fluid = Fluid {
///     t_red: 1.0, rho_red: 1.0, r: 1.0, molar_mass: 1.0,
///     t_crit: 1.0, p_crit: 1.0 / 3.0, rho_crit: 1.0, rho_max: 4.0,
///     ideal: Ideal { a1: 0.0, a2: 0.0, c: 1.5, power: &[], planck: &[] },
///     residual: Residual { power: &power, gauss: &[], nonanalytic: &[] },
/// };
/// let v = vaporization(&fluid, 0.9, 1.9, 0.3).unwrap();
/// assert!(v.dh > 0.0 && v.dp_dt > 0.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vaporization<T> {
    /// Saturation state used for the properties.
    pub sat: Saturation<T>,
    /// Enthalpy of vaporization, in J/mol.
    pub dh: T,
    /// Entropy of vaporization, in J/(mol K).
    pub ds: T,
    /// Clapeyron slope, in Pa/K.
    pub dp_dt: T,
}

/// Computes vaporization properties at saturation, using the saturation solver first.
///
/// Input checks and errors follow [`saturation_t`]. Any non-finite property is `NoValue`.
/// Uses `dh = h_v - h_l`, `ds = s_v - s_l`, and
/// `dp_dt = dh / (t (1/rho_v - 1/rho_l))`.
///
/// # Usage
///
/// Use it to compute latent heat, entropy change and the saturation pressure slope
/// at a given temperature. Supply finite `0 < t < fluid.t_crit` in K and finite
/// starting densities `0 < rho_v0 < rho_l0` in mol/m^3, in either `f32` or `f64`.
/// The caller supplies starts close enough for [`saturation_t`] to converge to
/// distinct phases. Results include the saturation state, `dh` in J/mol, `ds` in
/// J/(mol K), and `dp_dt` in Pa/K.
///
/// # Errors
///
/// Returns the input or convergence errors of [`saturation_t`], state calculation errors,
/// or `NoValue` when an output is not finite.
///
/// # Examples
///
/// See [`Vaporization`] for a made-up fluid example.
///
/// # See also
///
/// - [`saturation_t`]: the coexistence solver used before evaluating properties.
/// - [`Vaporization`]: the returned properties and a runnable example.
/// - [`state`]: the phase enthalpy and entropy calculations.
pub fn vaporization<T: Float>(
    fluid: &Fluid<'_, T>,
    t: T,
    rho_l0: T,
    vapor_start: T,
) -> Result<Vaporization<T>, Error> {
    let sat = saturation_t(fluid, t, rho_l0, vapor_start)?;
    let l = state(fluid, t, sat.rho_l)?;
    let v = state(fluid, t, sat.rho_v)?;
    let dh = v.h - l.h;
    let ds = v.s - l.s;
    let dp_dt = dh / (t * (T::ONE / sat.rho_v - T::ONE / sat.rho_l));
    if !(dh.is_finite() && ds.is_finite() && dp_dt.is_finite()) {
        return Err(Error::NoValue {
            reason: "vaporization output is not finite",
        });
    }
    Ok(Vaporization { sat, dh, ds, dp_dt })
}

/// Slopes of the saturated properties along the saturation line.
///
/// `drho_*_dt` are in mol/(m^3 K), `dh_*_dt` in J/(mol K), `c_sat_*` (`t ds/dT` along the
/// line) in J/(mol K). `vap` holds the vaporization properties used.
///
/// # Errors
///
/// This type stores fields without validation; [`saturation_slopes`] reports errors.
///
/// # Examples
///
/// See [`saturation_slopes`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SaturationSlopes<T> {
    /// Vaporization properties at the saturation state.
    pub vap: Vaporization<T>,
    /// Slope of the saturated liquid density.
    pub drho_l_dt: T,
    /// Slope of the saturated vapor density.
    pub drho_v_dt: T,
    /// Slope of the saturated liquid enthalpy.
    pub dh_l_dt: T,
    /// Slope of the saturated vapor enthalpy.
    pub dh_v_dt: T,
    /// Saturated heat capacity of the liquid, `t ds/dT` along the line.
    pub c_sat_l: T,
    /// Saturated heat capacity of the vapor, `t ds/dT` along the line.
    pub c_sat_v: T,
}

/// Slope of density, enthalpy and entropy along one saturated branch: `(drho, dh, c_sat)`.
fn branch_slopes<T: Float>(fluid: &Fluid<'_, T>, t: T, rho: T, d: T) -> Result<(T, T, T), Error> {
    let st = state(fluid, t, rho)?;
    let drho = (d - st.dp_dt) / st.dp_drho;
    let dh = st.cv + st.dp_dt / rho + (st.dp_drho / rho - t * st.dp_dt / (rho * rho)) * drho;
    let c_sat = st.cv - t * st.dp_dt / (rho * rho) * drho;
    Ok((drho, dh, c_sat))
}

/// Computes the slopes of the saturated densities, enthalpies and entropies along the
/// saturation line.
///
/// Input checks and errors follow [`vaporization`], which it calls. With
/// `D = dp_sat/dT` and the state at each saturated density, `drho/dT = (D - dp_dt) / dp_drho`,
/// `dh/dT = cv + dp_dt/rho + (dp_drho/rho - t dp_dt/rho^2) drho/dT` and
/// `c_sat = cv - t dp_dt/rho^2 drho/dT`. A non-finite output is `NoValue`.
///
/// # Usage
///
/// Supply finite `0 < t < fluid.t_crit` in K and start densities as for [`vaporization`], in
/// `f32` or `f64`. Results are per kelvin along the saturation line, in molar units.
///
/// # Errors
///
/// Returns the errors of [`vaporization`] and [`state`], or `NoValue`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::{Fluid, Ideal, PowerTerm, Residual};
/// use ricemath_helmholtz::saturation::saturation_slopes;
/// let power = [
///     PowerTerm { n: -1.0_f64, d: 1, t: 1.0, l: 0, gamma: 0.0 },
///     PowerTerm { n: 1.0 / 6.0, d: 2, t: 0.0, l: 0, gamma: 0.0 },
/// ];
/// let fluid = Fluid {
///     t_red: 1.0, rho_red: 1.0, r: 1.0, molar_mass: 1.0,
///     t_crit: 1.0, p_crit: 1.0 / 3.0, rho_crit: 1.0, rho_max: 4.0,
///     ideal: Ideal { a1: 0.0, a2: 0.0, c: 1.5, power: &[], planck: &[] },
///     residual: Residual { power: &power, gauss: &[], nonanalytic: &[] },
/// };
/// let s = saturation_slopes(&fluid, 0.9, 1.9, 0.3).unwrap();
/// assert!(s.drho_l_dt < 0.0 && s.drho_v_dt > 0.0);
/// ```
///
/// # See also
///
/// - [`vaporization`]: supplies the Clapeyron slope.
/// - [`state`]: the phase derivatives.
pub fn saturation_slopes<T: Float>(
    fluid: &Fluid<'_, T>,
    t: T,
    liquid0: T,
    vapor0: T,
) -> Result<SaturationSlopes<T>, Error> {
    let vap = vaporization(fluid, t, liquid0, vapor0)?;
    let liquid = branch_slopes(fluid, t, vap.sat.rho_l, vap.dp_dt)?;
    let vapor = branch_slopes(fluid, t, vap.sat.rho_v, vap.dp_dt)?;
    let all = [liquid.0, liquid.1, liquid.2, vapor.0, vapor.1, vapor.2];
    if !all.iter().all(|x| x.is_finite()) {
        return Err(Error::NoValue {
            reason: "saturation slope is not finite",
        });
    }
    Ok(SaturationSlopes {
        vap,
        drho_l_dt: liquid.0,
        drho_v_dt: vapor.0,
        dh_l_dt: liquid.1,
        dh_v_dt: vapor.1,
        c_sat_l: liquid.2,
        c_sat_v: vapor.2,
    })
}

/// A saturation state with equal phase pressures and Gibbs energies.
///
/// The pressure is `rho_v R t (1 + delta_v alphar_d)`; densities satisfy
/// `rho_l > rho_v > 0`. The solver takes valid fluid data and `0 < t < t_crit`.
///
/// # Errors
///
/// Construction does not validate fields. [`saturation_t`] reports invalid inputs,
/// non-finite evaluations, and failure to converge to distinct densities.
///
/// # Examples
///
/// The example of [`saturation_t`] constructs this type from a made-up fluid and
/// checks the density ordering and a positive pressure bound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Saturation<T> {
    /// Saturation pressure in Pa.
    pub p: T,
    /// Saturated liquid molar density in mol/m^3.
    pub rho_l: T,
    /// Saturated vapor molar density in mol/m^3.
    pub rho_v: T,
    /// Number of Newton steps (1 through 100).
    pub iterations: u32,
}

struct Equilibrium<T> {
    j: T,
    k: T,
    jd: T,
    kd: T,
}

fn equilibrium<T: Float>(
    residual: &Residual<'_, T>,
    delta: T,
    tau: T,
) -> Result<Equilibrium<T>, Error> {
    let r = alphar(residual, delta, tau)?;
    let x1 = delta * r.a_d;
    Ok(Equilibrium {
        j: delta * (T::ONE + x1),
        k: x1 + r.a + delta.ln(),
        jd: T::ONE + T::TWO * x1 + delta * delta * r.a_dd,
        kd: T::TWO * r.a_d + delta * r.a_dd + T::ONE / delta,
    })
}

/// Finds equal pressure and Gibbs energy by Newton iteration on reduced densities.
///
/// Uses `J = delta (1 + delta alphar_d)` and
/// `K = delta alphar_d + alphar + ln(delta)`, with the steps in the module doc.
/// Input checks, in order: [`Fluid::check`]; finite `0 < t < t_crit`;
/// finite `rho_l0 > 0`; finite `0 < rho_v0 < rho_l0`.
/// Caller starts must be close enough to reach distinct phases.
///
/// # Usage
///
/// Use for EOS coexistence pressure (Pa) and liquid/vapor densities (mol/m^3).
/// Use [`crate::saturation_p()`] when pressure, rather than temperature, is known.
/// Fluid data must pass [`Fluid::check`]; finite temperature satisfies `0 < t < t_crit` K.
/// Supply finite starts `0 < rho_v0 < rho_l0` in mol/m^3, close to coexistence.
/// Ancillary fits or a previous solution can supply starts; equal starts are invalid.
/// Near criticality convergence is sensitive to starts; `t = t_crit` is excluded.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid field or argument.
/// [`Error::NoValue`] reports non-finite residual evaluations or output.
/// [`Error::NoConvergence`] reports invalid Newton densities, a trivial solution
/// (`delta_l - delta_v <= 2^-20 delta_l`), or failure within 100 steps.
///
/// # Examples
///
/// A made-up polynomial fluid (no real fluid coefficients):
/// ```
/// use ricemath_helmholtz::{Fluid, Ideal, PowerTerm, Residual};
/// use ricemath_helmholtz::{Saturation, saturation_t};
/// let power = [
///     PowerTerm { n: -1.0_f64, d: 1, t: 1.0, l: 0, gamma: 0.0 },
///     PowerTerm { n: 1.0 / 6.0, d: 2, t: 0.0, l: 0, gamma: 0.0 },
/// ];
/// let fluid = Fluid {
///     t_red: 1.0, rho_red: 1.0, r: 1.0, molar_mass: 1.0,
///     t_crit: 1.0, p_crit: 1.0 / 3.0, rho_crit: 1.0, rho_max: 4.0,
///     ideal: Ideal { a1: 0.0, a2: 0.0, c: 1.5, power: &[], planck: &[] },
///     residual: Residual { power: &power, gauss: &[], nonanalytic: &[] },
/// };
/// let s: Saturation<f64> = saturation_t(&fluid, 0.9, 1.9, 0.3).unwrap();
/// assert!(s.p > 0.0 && s.rho_l > s.rho_v && s.rho_v > 0.0);
/// ```
///
/// # See also
///
/// [`crate::saturation_p()`] solves at fixed pressure.
/// [`crate::ancillary_liquid_density`] and [`crate::ancillary_vapor_density`] give fitted starts.
pub fn saturation_t<T: Float>(
    fluid: &Fluid<'_, T>,
    t: T,
    rho_l0: T,
    vapor_start: T,
) -> Result<Saturation<T>, Error> {
    fluid.check()?;
    check_positive("t", t)?;
    check_rule("t", t < fluid.t_crit, "must be less than t_crit")?;
    check_positive("rho_l0", rho_l0)?;
    check_positive("rho_v0", vapor_start)?;
    check_rule("rho_v0", vapor_start < rho_l0, "must be less than rho_l0")?;
    let tau = fluid.t_red / t;
    let mut dl = rho_l0 / fluid.rho_red;
    let mut dv = vapor_start / fluid.rho_red;
    let mut prev = T::from_f64(f64::INFINITY);
    for iterations in 1..=100 {
        let l = equilibrium(&fluid.residual, dl, tau)?;
        let vapor = equilibrium(&fluid.residual, dv, tau)?;
        let det = vapor.jd * l.kd - l.jd * vapor.kd;
        let dk = vapor.k - l.k;
        let dj = vapor.j - l.j;
        let sl = (dk * vapor.jd - dj * vapor.kd) / det;
        let sv = (dk * l.jd - dj * l.kd) / det;
        dl = dl + sl;
        dv = dv + sv;
        if !(dl.is_finite() && dv.is_finite() && dl > dv && dv > T::ZERO) {
            return Err(Error::NoConvergence {
                reason: "Newton densities must be finite and satisfy delta_l > delta_v > 0",
            });
        }
        let el = sl.abs() / dl;
        let ev = sv.abs() / dv;
        let e = if el > ev { el } else { ev };
        if e <= T::from_f64(4.0) * T::EPSILON
            || (e <= T::from_f64(1024.0) * T::EPSILON && e >= prev)
        {
            if dl - dv <= T::from_f64(0.000_000_953_674_316_406_25) * dl {
                return Err(Error::NoConvergence {
                    reason: "saturation iteration reached the trivial solution",
                });
            }
            let rho_l = dl * fluid.rho_red;
            let rho_v = dv * fluid.rho_red;
            let r = alphar(&fluid.residual, dv, tau)?;
            let p = rho_v * fluid.r * t * (T::ONE + dv * r.a_d);
            if !(p.is_finite() && rho_l.is_finite() && rho_v.is_finite()) {
                return Err(Error::NoValue {
                    reason: "saturation output is not finite",
                });
            }
            return Ok(Saturation {
                p,
                rho_l,
                rho_v,
                iterations,
            });
        }
        prev = e;
    }
    Err(Error::NoConvergence {
        reason: "saturation iteration exceeded 100 steps",
    })
}
/// [`saturation_t`] with start densities from two caller ancillary fits.
///
/// # Usage
///
/// Fits use `fluid.t_crit` and `fluid.rho_crit`; `t` is in K.
///
/// # Errors
///
/// Propagates the liquid fit, the vapor fit and [`saturation_t`], in that order.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::{AncillaryTerm, Error, Float, Fluid};
/// use ricemath_helmholtz::saturation::{Saturation, saturation_t_from_ancillary};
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

/// Saturation at `t` with no caller start: the Maxwell construction between the spinodals.
///
/// Finds the two spinodals, bisects the pressure between them until the two stable
/// branches have nearly equal Gibbs energy, then polishes with [`saturation_t`].
///
/// # Usage
///
/// Use when no ancillary fit or previous state exists. `t` is in K, `0 < t < t_crit`.
/// It costs a few thousand residual evaluations.
///
/// # Errors
///
/// [`Error::InvalidInput`] follows `fluid.check()` then `0 < t < t_crit`.
/// Other errors come from [`spinodal_densities`] and [`saturation_t`];
/// [`Error::NoValue`] also reports an empty pressure interval. Very near `t_crit`
/// the spinodals can merge below the scan resolution.
///
/// # Examples
///
/// ```no_run
/// # fn example(fluid: &ricemath_helmholtz::Fluid<'_, f64>) -> Result<(), ricemath_helmholtz::Error> {
/// use ricemath_helmholtz::saturation::saturation_t_from_spinodal;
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

