//! The `(p, T)` flash of a pure fluid: the stable density and the full state.
//!
//! Status: implemented. Row `PT-FLASH`, tests `tests/flash.rs`, spec `spec/flash.yaml`. It
//! uses the functions of the modules `density` and `state`.
//!
//! Types and function to write (keep each signature exactly; the spec file holds the formula,
//! the input rules, the citations and the routes).
//!
//! ```text
//! #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] #[non_exhaustive]
//! pub enum FlashPhase { Liquid, Vapor, Supercritical }
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub struct PtFlash<T> { pub phase: FlashPhase, pub rho: T, pub state: State<T> }
//! pub fn flash_pt<T: Float>(fluid: &Fluid<'_, T>, p: T, t: T) -> Result<PtFlash<T>, Error>
//! ```
//!
//! | Spec | Functions | Fixture (arguments; output) |
//! |---|---|---|
//! | `spec/flash.yaml` | `flash_pt` | `flash_pt (fluid, p, t, out)`: out 0 `rho`, 1 the phase (0 `Liquid`, 1 `Vapor`, 2 `Supercritical`), `2 + j` `state.to_array()[j]` |
//!
//! Input rules (checked first, in this order): `fluid.check()`; `p` and `t` finite and
//! greater than 0 (names `p`, `t`).
//!
//! Method:
//!
//! ```text
//! rho = density_pt(fluid, p, t, Phase::Stable)?;  state = state(fluid, t, rho)?
//! phase: t > t_crit and p > p_crit: Supercritical; else rho > rho_crit: Liquid; else Vapor
//! ```
//!
//! On the saturation line the two roots have equal Gibbs energy: the result is the vapor root
//! (the tie rule of `density_pt`). No two-phase state is formed in release 0.1.

use crate::density::density_pt;
use crate::error::{Error, check_positive};
use crate::float::Float;
use crate::fluid::{Fluid, Phase};
use crate::saturation_p::{SaturationP, saturation_p};
use crate::state::{State, state};

/// The phase label of a `(p, T)` flash.
///
/// The rule: `t > t_crit` and `p > p_crit` is [`FlashPhase::Supercritical`]; else
/// `rho > rho_crit` is [`FlashPhase::Liquid`]; else [`FlashPhase::Vapor`].
///
/// # Errors
///
/// A label cannot fail; [`flash_pt`] reports the errors.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::flash::FlashPhase;
/// assert_ne!(FlashPhase::Liquid, FlashPhase::Vapor);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FlashPhase {
    /// A density above `rho_crit`, outside the supercritical region.
    Liquid,
    /// A density at or below `rho_crit`, outside the supercritical region.
    Vapor,
    /// Both `t > t_crit` and `p > p_crit`.
    Supercritical,
}

/// The result of [`flash_pt`]: the label, the stable density and the state at `(t, rho)`.
///
/// # Errors
///
/// This value stores fields without validation; [`flash_pt`] reports the errors.
///
/// # Examples
///
/// See [`flash_pt`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PtFlash<T> {
    /// The phase label.
    pub phase: FlashPhase,
    /// The stable molar density, in mol/m^3.
    pub rho: T,
    /// The state at `(t, rho)`.
    pub state: State<T>,
}

/// Finds the stable state when you know pressure and temperature. Use it when you need properties
/// and a liquid or vapor label together.
///
/// The `(p, T)` flash of a pure fluid, `p` in Pa and `t` in K.
///
/// The formula: `rho = density_pt(fluid, p, t, Phase::Stable)`, then
/// `state(fluid, t, rho)`, then the label of [`FlashPhase`]. Input rules, checked in order:
/// [`Fluid::check`], then finite, positive `p` and `t`. No two-phase state is formed.
///
/// # How it fits
///
/// This joins [`crate::density::density_pt`] and [`crate::state::state`]. Use
/// [`crate::flash::flash_ph`], [`crate::flash::flash_ps`] or a quality flash when two-phase
/// amounts are required. Background reading:
/// [Gibbs-energy](https://en.wikipedia.org/wiki/Gibbs_free_energy).
///
/// # Usage
///
/// Use for stable single-phase properties at finite `p > 0` Pa and `t > 0` K.
/// Fluid data must pass [`Fluid::check`]; the density search ends at `rho_max`.
/// Use [`density_pt`] if only density is needed, or [`state`] for known molar density.
/// On the saturation line this returns the vapor root, not a two-phase mixture.
/// Use kelvin and pascals; the returned density is mol/m^3, not kg/m^3.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid fluid field, `p`, or `t`.
/// [`Error::NoValue`] reports no density root, non-finite evaluations or properties,
/// or a mechanically unstable state (`dp/drho <= 0`).
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::{Fluid, Ideal, PowerTerm, Residual};
/// use ricemath_helmholtz::{FlashPhase, flash_pt};
/// // A made-up repulsive fluid: p = rho R T (1 + 0.1 delta).
/// let power = [PowerTerm { n: 0.1_f64, d: 1, t: 0.0, l: 0, gamma: 0.0 }];
/// let fluid = Fluid {
///     t_red: 1.0, rho_red: 1.0, r: 1.0, molar_mass: 1.0,
///     t_crit: 1.0, p_crit: 1.0, rho_crit: 1.0, rho_max: 10.0,
///     ideal: Ideal { a1: 0.0, a2: 0.0, c: 1.5, power: &[], planck: &[] },
///     residual: Residual { power: &power, gauss: &[], nonanalytic: &[] },
/// };
/// let r = flash_pt(&fluid, 10.0, 10.0).unwrap();
/// assert_eq!(r.phase, FlashPhase::Supercritical);
/// assert!(r.rho > 0.9 && r.rho < 1.0);
/// assert!((r.state.p - 10.0).abs() < 1e-9);
/// ```
///
/// # See also
///
/// [`density_pt`] also permits explicit liquid or vapor branch selection.
/// [`state`] starts from temperature and molar density.
/// [`crate::saturation_t`] computes both coexisting phases.
/// # References
///
/// - Method: `docs/methods/flash.md#flash_pt`.
/// - Status: complete (definition).
pub fn flash_pt<T: Float>(fluid: &Fluid<'_, T>, p: T, t: T) -> Result<PtFlash<T>, Error> {
    fluid.check()?;
    check_positive("p", p)?;
    check_positive("t", t)?;
    let rho = density_pt(fluid, p, t, Phase::Stable)?;
    let props = state(fluid, t, rho)?;
    let phase = if t > fluid.t_crit && p > fluid.p_crit {
        FlashPhase::Supercritical
    } else if rho > fluid.rho_crit {
        FlashPhase::Liquid
    } else {
        FlashPhase::Vapor
    };
    Ok(PtFlash {
        phase,
        rho,
        state: props,
    })
}
/// A pressure/enthalpy or pressure/entropy flash in molar SI units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PxFlash<T> {
    /// Temperature in K.
    pub t: T,
    /// Bulk molar density, including the mixture specific volume.
    pub rho: T,
    /// Vapor mole fraction on coexistence, including the endpoints.
    pub quality: Option<T>,
}
fn property<T: Float>(fluid: &Fluid<'_, T>, t: T, rho: T, entropy: bool) -> Result<T, Error> {
    let st = state(fluid, t, rho)?;
    Ok(if entropy { st.s } else { st.h })
}
fn coexistence<T: Float>(fluid: &Fluid<'_, T>, p: T, lo: T, hi: T) -> Option<SaturationP<T>> {
    if p >= fluid.p_crit || lo >= fluid.t_crit {
        return None;
    }
    let top = if hi < fluid.t_crit { hi } else { fluid.t_crit };
    for i in 0..64 {
        let t = lo + (top - lo) * T::from_f64(f64::from(i) / 64.0);
        let Ok(l) = density_pt(fluid, p, t, Phase::Liquid) else {
            continue;
        };
        let Ok(v) = density_pt(fluid, p, t, Phase::Vapor) else {
            continue;
        };
        if l - v <= T::from_f64(1024.0) * T::EPSILON * l {
            continue;
        }
        if let Ok(sat) = saturation_p(fluid, p, t, l, v) {
            if sat.t >= lo
                && sat.t <= hi
                && sat.rho_l <= fluid.rho_max
                && sat.rho_l - sat.rho_v > T::from_f64(1024.0) * T::EPSILON * sat.rho_l
            {
                return Some(sat);
            }
        }
    }
    None
}
fn mixture<T: Float>(
    fluid: &Fluid<'_, T>,
    sat: SaturationP<T>,
    target: T,
    entropy: bool,
) -> Result<Option<PxFlash<T>>, Error> {
    let l = property(fluid, sat.t, sat.rho_l, entropy)?;
    let v = property(fluid, sat.t, sat.rho_v, entropy)?;
    let span = v - l;
    let tol = T::from_f64(1024.0) * T::EPSILON * (l.abs() + v.abs());
    if span <= T::ZERO || target < l - tol || target > v + tol {
        return Ok(None);
    }
    let q = if target <= l {
        T::ZERO
    } else if target >= v {
        T::ONE
    } else {
        (target - l) / span
    };
    Ok(Some(PxFlash {
        t: sat.t,
        rho: T::ONE / ((T::ONE - q) / sat.rho_l + q / sat.rho_v),
        quality: Some(q),
    }))
}
fn flash_px<T: Float>(
    fluid: &Fluid<'_, T>,
    p: T,
    target: T,
    mut lo: T,
    mut hi: T,
    entropy: bool,
) -> Result<PxFlash<T>, Error> {
    fluid.check()?;
    check_positive("p", p)?;
    crate::error::check_finite(if entropy { "s" } else { "h" }, target)?;
    check_positive("t_lo", lo)?;
    crate::error::check_finite("t_hi", hi)?;
    crate::error::check_rule("t_hi", hi > lo, "must be above t_lo")?;
    if let Some(sat) = coexistence(fluid, p, lo, hi) {
        if let Some(result) = mixture(fluid, sat, target, entropy)? {
            return Ok(result);
        }
    }
    let evaluate = |t| {
        let rho = density_pt(fluid, p, t, Phase::Stable)?;
        Ok::<_, Error>((property(fluid, t, rho, entropy)? - target, rho))
    };
    let (mut a, rho_lo) = evaluate(lo)?;
    let (b, rho_hi) = evaluate(hi)?;
    for (g, t, rho) in [(a, lo, rho_lo), (b, hi, rho_hi)] {
        if g == T::ZERO {
            return Ok(PxFlash {
                t,
                rho,
                quality: None,
            });
        }
    }
    if (a > T::ZERO) == (b > T::ZERO) {
        return Err(Error::NoValue {
            reason: "no temperature sign change",
        });
    }
    for _ in 0..200 {
        let t = lo + T::HALF * (hi - lo);
        let (g, rho) = evaluate(t)?;
        if g == T::ZERO || t <= lo || t >= hi {
            return Ok(PxFlash {
                t,
                rho,
                quality: None,
            });
        }
        if (g > T::ZERO) == (a > T::ZERO) {
            lo = t;
            a = g;
        } else {
            hi = t;
        }
    }
    Err(Error::NoConvergence {
        reason: "flash temperature iteration exhausted",
    })
}
/// Finds temperature and density from pressure and enthalpy. It can also find how much vapor is
/// present when liquid and vapor coexist. Use it when pressure and enthalpy determine the final
/// state.
///
/// Flash at pressure `p` and molar enthalpy `h`; checks the fluid, finite positive `p`, finite `h`, and finite `0 < t_lo < t_hi`.
///
/// # How it fits
///
/// Use [`crate::flash::flash_pt`] when temperature is known, or [`crate::flash::flash_ps`] when
/// entropy is known instead of enthalpy. [`crate::flash::flash_pq`] accepts the vapor fraction
/// directly. Background reading: [lever rule](https://en.wikipedia.org/wiki/Lever_rule).
///
/// # Usage
///
/// Use it to recover temperature and density from pressure and molar enthalpy.
/// Supply pressure in Pa, enthalpy in J/mol, and a temperature bracket in K
/// with `0 < t_lo < t_hi`, in either `f32` or `f64`. The bracket must cover the
/// target on the stable branch or the coexistence temperature for a mixture.
/// The returned [`PxFlash`] contains temperature in K, density in mol/m^3, and
/// a molar vapor quality for a two-phase result (`None` for a single phase).
///
/// # Errors
/// Invalid inputs, missing brackets, or failed density/state/convergence checks return errors.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::flash::flash_ph;
/// use ricemath_helmholtz::{state, Fluid, Ideal, Residual};
/// // A made-up ideal gas with no residual terms.
/// let fluid = Fluid {
///     t_red: 100.0_f64, rho_red: 8.0, r: 1.0, molar_mass: 0.125,
///     t_crit: 100.0, p_crit: 1.0, rho_crit: 4.0, rho_max: 20.0,
///     ideal: Ideal { a1: 0.0, a2: 0.0, c: 1.5, power: &[], planck: &[] },
///     residual: Residual { power: &[], gauss: &[], nonanalytic: &[] },
/// };
/// let initial = state(&fluid, 300.0, 1.0).unwrap();
/// let result = flash_ph(&fluid, initial.p, initial.h, 200.0, 400.0).unwrap();
/// assert!((result.t - 300.0).abs() <= 1e-10);
/// assert!((result.rho - 1.0).abs() <= 1e-10);
/// assert!(result.quality.is_none());
/// ```
///
/// # See also
///
/// - [`flash_ps`]: flash from pressure and molar entropy.
/// - [`flash_pt`]: flash from pressure and temperature.
/// - [`state`]: evaluate properties at a known temperature and density.
/// # References
///
/// - Method: `docs/methods/flash.md#flash_ph`.
/// - Status: gap, listed in `docs/missing-citations.txt`.
/// - No source was read for this method.
pub fn flash_ph<T: Float>(
    fluid: &Fluid<'_, T>,
    p: T,
    h: T,
    t_lo: T,
    t_hi: T,
) -> Result<PxFlash<T>, Error> {
    flash_px(fluid, p, h, t_lo, t_hi, false)
}
/// Finds temperature and density from pressure and entropy. It can also find how much vapor is
/// present when liquid and vapor coexist. Use it when pressure and entropy determine the final
/// state.
///
/// Flash at pressure `p` and molar entropy `s`; checks the fluid, finite positive `p`, finite `s`, and finite `0 < t_lo < t_hi`.
///
/// # How it fits
///
/// Use [`crate::flash::flash_ph`] for an enthalpy target, or [`crate::flash::flash_pq`] when the
/// vapor fraction is already known. Background reading: [lever
/// rule](https://en.wikipedia.org/wiki/Lever_rule).
///
/// # Usage
///
/// Use it to recover temperature and density from pressure and molar entropy.
/// Supply pressure in Pa, entropy in J/(mol K), and a temperature bracket in K
/// with `0 < t_lo < t_hi`, in either `f32` or `f64`. The bracket must cover the
/// target on the stable branch or the coexistence temperature for a mixture.
/// The returned [`PxFlash`] contains temperature in K, density in mol/m^3, and
/// a molar vapor quality for a two-phase result (`None` for a single phase).
///
/// # Errors
/// Invalid inputs, missing brackets, or failed density/state/convergence checks return errors.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::flash::flash_ps;
/// use ricemath_helmholtz::{state, Fluid, Ideal, Residual};
/// // A made-up ideal gas with no residual terms.
/// let fluid = Fluid {
///     t_red: 100.0_f64, rho_red: 8.0, r: 1.0, molar_mass: 0.125,
///     t_crit: 100.0, p_crit: 1.0, rho_crit: 4.0, rho_max: 20.0,
///     ideal: Ideal { a1: 0.0, a2: 0.0, c: 1.5, power: &[], planck: &[] },
///     residual: Residual { power: &[], gauss: &[], nonanalytic: &[] },
/// };
/// let initial = state(&fluid, 300.0, 1.0).unwrap();
/// let result = flash_ps(&fluid, initial.p, initial.s, 200.0, 400.0).unwrap();
/// assert!((result.t - 300.0).abs() <= 1e-10);
/// assert!((result.rho - 1.0).abs() <= 1e-10);
/// assert!(result.quality.is_none());
/// ```
///
/// # See also
///
/// - [`flash_ph`]: flash from pressure and molar enthalpy.
/// - [`flash_pt`]: flash from pressure and temperature.
/// - [`state`]: evaluate properties at a known temperature and density.
/// # References
///
/// - Method: `docs/methods/flash.md#flash_ps`.
/// - Status: gap, listed in `docs/missing-citations.txt`.
/// - No source was read for this method.
pub fn flash_ps<T: Float>(
    fluid: &Fluid<'_, T>,
    p: T,
    s: T,
    t_lo: T,
    t_hi: T,
) -> Result<PxFlash<T>, Error> {
    flash_px(fluid, p, s, t_lo, t_hi, true)
}

/// Two-phase molar properties at a specified vapor mole fraction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QualityFlash<T> {
    /// Saturation temperature in K.
    pub t: T,
    /// Saturation pressure in Pa.
    pub p: T,
    /// Saturated liquid density in mol/m³.
    pub rho_l: T,
    /// Saturated vapor density in mol/m³.
    pub rho_v: T,
    /// Mixture density in mol/m³.
    pub rho: T,
    /// Mixture internal energy in J/mol.
    pub u: T,
    /// Mixture enthalpy in J/mol.
    pub h: T,
    /// Mixture entropy in J/(mol K).
    pub s: T,
}

fn check_quality<T: Float>(quality: T) -> Result<(), Error> {
    crate::error::check_rule(
        "quality",
        quality.is_finite() && quality >= T::ZERO && quality <= T::ONE,
        "must be finite and between 0 and 1 inclusive",
    )
}

fn quality_state<T: Float>(
    fluid: &Fluid<'_, T>,
    t: T,
    p: T,
    quality: T,
    rho_l: T,
    rho_v: T,
) -> Result<QualityFlash<T>, Error> {
    let l = state(fluid, t, rho_l)?;
    let v = state(fluid, t, rho_v)?;
    Ok(QualityFlash {
        t,
        p,
        rho_l,
        rho_v,
        rho: T::ONE / ((T::ONE - quality) / rho_l + quality / rho_v),
        u: l.u + quality * (v.u - l.u),
        h: l.h + quality * (v.h - l.h),
        s: l.s + quality * (v.s - l.s),
    })
}

/// Finds the properties of a boiling mixture when you know its temperature and vapor amount. Use
/// it for a specified liquid and vapor share.
///
/// Two-phase state from temperature and vapor mole fraction.
///
/// # How it fits
///
/// This uses [`crate::saturation::saturation_t`] and endpoint [`crate::state::state`] values. Use
/// [`crate::flash::flash_pq`] when pressure is known instead of temperature. Background reading:
/// [lever rule](https://en.wikipedia.org/wiki/Lever_rule).
///
/// # Usage
/// Supply liquid and vapor density starts for the saturation solver.
/// # Errors
/// Checks the fluid, finite positive `t`, then finite `quality` in `[0, 1]`.
/// Propagates saturation and state errors, including `t >= t_crit`.
/// # Examples
/// ```
/// use ricemath_helmholtz::{Fluid, Error};
/// use ricemath_helmholtz::flash::{flash_tq, QualityFlash};
/// fn example(f: &Fluid<'_, f64>) -> Result<QualityFlash<f64>, Error> {
///     flash_tq(f, 0.8 * f.t_crit, 0.5, 2.0 * f.rho_crit, 0.1 * f.rho_crit)
/// }
/// ```
/// # See also
/// [`flash_pq`], [`crate::saturation::saturation_t`].
/// # References
///
/// - Method: `docs/methods/flash.md#flash_tq`.
/// - Status: complete (derived).
pub fn flash_tq<T: Float>(
    fluid: &Fluid<'_, T>,
    t: T,
    quality: T,
    rho_l0: T,
    vapor_start: T,
) -> Result<QualityFlash<T>, Error> {
    fluid.check()?;
    check_positive("t", t)?;
    check_quality(quality)?;
    let sat = crate::saturation::saturation_t(fluid, t, rho_l0, vapor_start)?;
    quality_state(fluid, t, sat.p, quality, sat.rho_l, sat.rho_v)
}

/// Finds the properties of a boiling mixture when you know its pressure and vapor amount. Use it
/// when the mixture pressure is fixed.
///
/// Two-phase state from pressure and vapor mole fraction.
///
/// # How it fits
///
/// This builds on [`crate::saturation_p::saturation_p`]. Use [`crate::flash::flash_tq`] when
/// temperature is the known input, or [`crate::flash::flash_ph`] to infer the vapor fraction from
/// enthalpy. Background reading: [lever rule](https://en.wikipedia.org/wiki/Lever_rule).
///
/// # Usage
/// Supply temperature and density starts for the saturation solver.
/// # Errors
/// Checks the fluid, finite positive `p`, then finite `quality` in `[0, 1]`.
/// Propagates saturation and state errors, including `p >= p_crit`.
/// # Examples
/// ```
/// use ricemath_helmholtz::{Fluid, Error};
/// use ricemath_helmholtz::flash::{flash_pq, QualityFlash};
/// fn example(f: &Fluid<'_, f64>) -> Result<QualityFlash<f64>, Error> {
///     flash_pq(f, 0.5 * f.p_crit, 0.5, 0.8 * f.t_crit,
///              2.0 * f.rho_crit, 0.1 * f.rho_crit)
/// }
/// ```
/// # See also
/// [`flash_tq`], [`saturation_p`].
/// # References
///
/// - Method: `docs/methods/flash.md#flash_pq`.
/// - Status: complete (derived).
pub fn flash_pq<T: Float>(
    fluid: &Fluid<'_, T>,
    p: T,
    quality: T,
    t0: T,
    rho_l0: T,
    vapor_start: T,
) -> Result<QualityFlash<T>, Error> {
    fluid.check()?;
    check_positive("p", p)?;
    check_quality(quality)?;
    let sat = saturation_p(fluid, p, t0, rho_l0, vapor_start)?;
    quality_state(fluid, sat.t, p, quality, sat.rho_l, sat.rho_v)
}

/// A homogeneous state or a vapor-liquid split at a specified bulk density.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum DensityFlash<T> {
    /// Homogeneous properties outside the open coexistence dome.
    Single(State<T>),
    /// Coexisting phases with their bulk molar properties.
    TwoPhase {
        /// Vapor mole fraction, strictly between zero and one.
        quality: T,
        /// Saturation endpoints and mixture properties.
        flash: QualityFlash<T>,
    },
}

/// Finds whether a given amount of fluid in a fixed space splits into liquid and vapor. It
/// returns mixture properties when a split occurs. Use it for equilibrium properties when
/// temperature and total volume are known.
///
/// Flash from temperature and bulk molar density, splitting states inside the dome.
///
/// # How it fits
///
/// This uses [`crate::saturation::saturation_t`] to find the endpoints and
/// [`crate::state::state`] for uniform properties. [`crate::flash::flash_tq`] accepts the phase
/// amount directly instead of inferring it from volume. Background reading: [lever
/// rule](https://en.wikipedia.org/wiki/Lever_rule).
///
/// # Usage
/// Supply liquid and vapor density starts for saturation. Endpoints are single states.
/// At or above the critical temperature, evaluate the homogeneous state directly.
/// # Errors
/// Checks the fluid, finite positive `t`, `rho`, `rho_l0`, and `vapor_start`, then
/// `vapor_start < rho_l0` (named `rho_v0`), including above the critical temperature.
/// Propagates errors from saturation, state evaluation, and the quality flash.
/// # Examples
/// ```
/// use ricemath_helmholtz::{Fluid, Error};
/// use ricemath_helmholtz::flash::{DensityFlash, flash_trho};
/// fn example(f: &Fluid<'_, f64>) -> Result<DensityFlash<f64>, Error> {
///     flash_trho(f, 0.8 * f.t_crit, f.rho_crit,
///                2.0 * f.rho_crit, 0.1 * f.rho_crit)
/// }
/// ```
/// # See also
/// [`flash_tq`], [`crate::saturation::saturation_t`], [`state`].
/// # References
///
/// - Method: `docs/methods/flash.md#flash_trho`.
/// - Status: complete (derived).
pub fn flash_trho<T: Float>(
    fluid: &Fluid<'_, T>,
    t: T,
    rho: T,
    rho_l0: T,
    vapor_start: T,
) -> Result<DensityFlash<T>, Error> {
    fluid.check()?;
    check_positive("t", t)?;
    check_positive("rho", rho)?;
    check_positive("rho_l0", rho_l0)?;
    check_positive("rho_v0", vapor_start)?;
    crate::error::check_rule("rho_v0", vapor_start < rho_l0, "must be less than rho_l0")?;
    if t >= fluid.t_crit {
        return state(fluid, t, rho).map(DensityFlash::Single);
    }
    let sat = crate::saturation::saturation_t(fluid, t, rho_l0, vapor_start)?;
    if rho >= sat.rho_l || rho <= sat.rho_v {
        return state(fluid, t, rho).map(DensityFlash::Single);
    }
    let quality = (T::ONE / rho - T::ONE / sat.rho_l) / (T::ONE / sat.rho_v - T::ONE / sat.rho_l);
    let flash = flash_tq(fluid, t, quality, sat.rho_l, sat.rho_v)?;
    Ok(DensityFlash::TwoPhase { quality, flash })
}

#[rustfmt::skip]
#[path = "generated/flash.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod mutants_1_tests {
    use super::{coexistence, mixture};
    use crate::{Fluid, Ideal, PowerTerm, Residual, saturation_p, state};

    const POWER: [PowerTerm<f64>; 2] = [
        PowerTerm {
            n: -1.0,
            d: 1,
            t: 1.0,
            l: 0,
            gamma: 0.0,
        },
        PowerTerm {
            n: 1.0 / 6.0,
            d: 2,
            t: 0.0,
            l: 0,
            gamma: 0.0,
        },
    ];

    fn fluid() -> Fluid<'static, f64> {
        Fluid {
            t_red: 1.0,
            rho_red: 1.0,
            r: 1.0,
            molar_mass: 1.0,
            t_crit: 1.0,
            p_crit: 1.0 / 3.0,
            rho_crit: 1.0,
            rho_max: 4.0,
            ideal: Ideal {
                a1: 0.0,
                a2: 0.0,
                c: 1.5,
                power: &[],
                planck: &[],
            },
            residual: Residual {
                power: &POWER,
                gauss: &[],
                nonanalytic: &[],
            },
        }
    }

    /// Given a small-density polynomial fluid, when searched, then coexistence is distinct.
    #[test]
    fn distinct_coexistence_and_bounds() {
        let f = fluid();
        let sat = coexistence(&f, 0.1, 0.5, 1.2).unwrap();
        let reference = saturation_p(&f, 0.1, 0.8, 2.5, 0.15).unwrap();
        assert!(libm::fabs(sat.t - reference.t) < 1e-12);
        assert!(sat.rho_l > 2.0 && sat.rho_v < 0.5);
        for (lo, hi) in [(0.5, 0.6), (0.95, 1.2)] {
            assert!(coexistence(&f, 0.1, lo, hi).is_none());
        }
    }

    /// Given either critical bound reached, when searched, then no coexistence is returned.
    #[test]
    fn either_critical_bound_stops_the_search() {
        let mut above_pressure = fluid();
        above_pressure.p_crit = 0.05;
        assert!(coexistence(&above_pressure, 0.1, 0.5, 0.9).is_none());
        let mut above_temperature = fluid();
        above_temperature.t_crit = 0.5;
        assert!(coexistence(&above_temperature, 0.1, 0.5, 0.9).is_none());
    }

    /// Given equivalent density units, when searched, then coexistence retains reduced roots.
    #[test]
    fn density_scales() {
        let reference = saturation_p(&fluid(), 0.1, 0.8, 2.5, 0.15).unwrap();
        for scale in [1e-20, 1e20] {
            let mut f = fluid();
            f.rho_red *= scale;
            f.rho_crit *= scale;
            f.rho_max *= scale;
            f.p_crit *= scale;
            let sat = coexistence(&f, 0.1 * scale, 0.5, 1.2).unwrap();
            assert!(libm::fabs(sat.t - reference.t) < 1e-12);
            assert!(libm::fabs(sat.rho_l / scale - reference.rho_l) < 1e-10);
            assert!(libm::fabs(sat.rho_v / scale - reference.rho_v) < 1e-10);
        }
    }

    /// Given brackets wholly below critical, when searched, then the known root is enclosed.
    #[test]
    fn subcritical_search_brackets() {
        let f = fluid();
        let reference = saturation_p(&f, 0.1, 0.8, 2.5, 0.15).unwrap();
        for (lo, hi) in [(0.5, 0.9), (0.6, 0.85), (0.7, 0.9)] {
            let sat = coexistence(&f, 0.1, lo, hi).unwrap();
            assert!(libm::fabs(sat.t - reference.t) < 1e-12);
        }
        for factor in [0.99999, 1.00001] {
            let edge = reference.t * factor;
            assert!(coexistence(&f, 0.1, edge * 0.999_999, edge * 1.000_001).is_none());
        }
        // Caller critical metadata can exceed the polynomial's physical critical point.
        let mut high_critical = f;
        high_critical.t_crit = 1000.0;
        let sat = coexistence(&high_critical, 0.1, 0.5, 0.9).unwrap();
        assert!(libm::fabs(sat.t - reference.t) < 1e-12);
        // A reduced density ceiling still admits the vapor root but excludes coexistence.
        let mut limited = f;
        limited.rho_max = 2.0;
        assert!(coexistence(&limited, 0.1, 0.5, 0.9).is_none());
    }

    /// Given tolerance endpoints, when mixed, then both endpoints clamp inclusively.
    #[test]
    fn mixture_tolerance_endpoints() {
        let f = fluid();
        let sat = saturation_p(&f, 0.1, 0.8, 2.5, 0.15).unwrap();
        for entropy in [false, true] {
            let l = state(&f, sat.t, sat.rho_l).unwrap();
            let v = state(&f, sat.t, sat.rho_v).unwrap();
            let (l, v) = if entropy { (l.s, v.s) } else { (l.h, v.h) };
            let tol = 1024.0 * f64::EPSILON * (libm::fabs(l) + libm::fabs(v));
            for (target, quality) in [(l - tol, 0.0_f64), (v + tol, 1.0)] {
                let result = mixture(&f, sat, target, entropy).unwrap().unwrap();
                assert_eq!(result.quality.unwrap().to_bits(), quality.to_bits());
            }
            assert!(mixture(&f, sat, l - 2.0 * tol, entropy).unwrap().is_none());
            assert!(mixture(&f, sat, v + 2.0 * tol, entropy).unwrap().is_none());
        }
    }

    /// Given a repulsive single phase, when coexistence is searched, then no split is returned.
    #[test]
    fn repulsive_fluid_has_no_coexistence() {
        for n in [0.125, 0.5, 1.0, 2.0] {
            let power = [PowerTerm {
                n,
                d: 1,
                t: 0.0,
                l: 0,
                gamma: 0.0,
            }];
            let mut f = fluid();
            f.residual.power = &power;
            for p in [0.03125, 0.0625, 0.125, 0.25] {
                assert!(coexistence(&f, p, 0.5, 0.9).is_none(), "n={n}, p={p}");
            }
        }
    }

    fn repulsive_grid<T: crate::Float>(degrees: [u32; 2]) {
        let cv = T::from_f64;
        for d in degrees {
            for n in [1e-10, 0.125, 0.5, 2.0, 16.0, 1e10] {
                let power = [PowerTerm {
                    n: cv(n),
                    d,
                    t: T::ZERO,
                    l: 0,
                    gamma: T::ZERO,
                }];
                let f = Fluid {
                    t_red: T::ONE,
                    rho_red: T::ONE,
                    r: T::ONE,
                    molar_mass: T::ONE,
                    t_crit: T::ONE,
                    p_crit: T::ONE,
                    rho_crit: T::ONE,
                    rho_max: cv(4.0),
                    ideal: Ideal {
                        a1: T::ZERO,
                        a2: T::ZERO,
                        c: cv(1.5),
                        power: &[],
                        planck: &[],
                    },
                    residual: Residual {
                        power: &power,
                        gauss: &[],
                        nonanalytic: &[],
                    },
                };
                for p in [0.03125, 0.125, 0.5, 0.875] {
                    // Positive residual powers give strictly increasing pressure and Gibbs energy.
                    assert!(
                        coexistence(&f, cv(p), cv(0.5), cv(0.9)).is_none(),
                        "d={d}, n={n}, p={p}"
                    );
                }
            }
        }
    }

    /// Given increasing repulsive pressure, when searched in f32, then no phases coexist.
    #[test]
    fn repulsive_powers_f32() {
        repulsive_grid::<f32>([2, 4]);
    }

    /// Given increasing repulsive pressure, when searched in f64, then no phases coexist.
    #[test]
    fn repulsive_powers_f64() {
        repulsive_grid::<f64>([2, 4]);
    }

    /// Given steep repulsive pressure in f32, when searched, then no phases coexist.
    #[test]
    fn steep_repulsive_powers_f32() {
        repulsive_grid::<f32>([8, 16]);
    }

    /// Given steep repulsive pressure in f64, when searched, then no phases coexist.
    #[test]
    fn steep_repulsive_powers_f64() {
        repulsive_grid::<f64>([8, 16]);
    }

    fn check_coexistence_brackets(rho_max: f64) {
        let mut f = fluid();
        f.rho_max = rho_max;
        for p in [0.001, 0.01, 0.03125, 0.0625, 0.125, 0.25, 0.3] {
            for lo in [0.1, 0.25, 0.5, 0.75, 0.875, 0.9375] {
                if let Some(sat) = coexistence(&f, p, lo, 1.2) {
                    // The polynomial's two spinodals straddle its exact critical density, 1.
                    assert!(
                        sat.rho_v < 1.0 && sat.rho_l > 1.0,
                        "max={rho_max}, p={p}, lo={lo}, sat={sat:?}"
                    );
                    assert!(state(&f, sat.t, sat.rho_l).is_ok());
                    assert!(state(&f, sat.t, sat.rho_v).is_ok());
                }
            }
        }
    }

    /// Given a low density ceiling, when phases are found, then both are stable and distinct.
    #[test]
    fn coexistence_with_low_density_ceiling() {
        check_coexistence_brackets(1.25);
    }

    /// Given a moderate density ceiling, when phases are found, then both are stable and distinct.
    #[test]
    fn coexistence_with_moderate_density_ceiling() {
        check_coexistence_brackets(2.0);
    }

    /// Given the polynomial's two stable phases, when found, then they straddle its critical density.
    #[test]
    fn coexistence_straddles_critical_density() {
        check_coexistence_brackets(4.0);
    }

    /// Given a high density ceiling, when phases are found, then both are stable and distinct.
    #[test]
    fn coexistence_with_high_density_ceiling() {
        check_coexistence_brackets(8.0);
    }

    /// Given near-critical pressure in f32, when phases are found, then they straddle the critical density.
    #[test]
    fn near_critical_f32_phases_are_distinct() {
        let power = [
            PowerTerm {
                n: -1.0_f32,
                d: 1,
                t: 1.0,
                l: 0,
                gamma: 0.0,
            },
            PowerTerm {
                n: 1.0 / 6.0,
                d: 2,
                t: 0.0,
                l: 0,
                gamma: 0.0,
            },
        ];
        let f = Fluid {
            t_red: 1.0,
            rho_red: 1.0,
            r: 1.0,
            molar_mass: 1.0,
            t_crit: 1.0,
            p_crit: 1.0 / 3.0,
            rho_crit: 1.0,
            rho_max: 4.0,
            ideal: Ideal {
                a1: 0.0,
                a2: 0.0,
                c: 1.5,
                power: &[],
                planck: &[],
            },
            residual: Residual {
                power: &power,
                gauss: &[],
                nonanalytic: &[],
            },
        };
        let regimes: [(&[f32], &[f32]); 2] = [
            (&[16.0, 64.0, 256.0, 1024.0], &[0.875, 0.9375, 0.96875]),
            (
                &[1.0, 2.0, 4.0, 8.0, 16.0, 32.0],
                &[0.99, 0.995, 0.999, 0.9999],
            ),
        ];
        for (pressures, starts) in regimes {
            for &k in pressures {
                let p = f.p_crit * (1.0 - k * f32::EPSILON);
                for &lo in starts {
                    if let Some(sat) = coexistence(&f, p, lo, 1.0) {
                        assert!(
                            sat.rho_v < 1.0 && sat.rho_l > 1.0,
                            "k={k}, lo={lo}, sat={sat:?}"
                        );
                        assert!(state(&f, sat.t, sat.rho_l).is_ok());
                        assert!(state(&f, sat.t, sat.rho_v).is_ok());
                    }
                }
            }
        }
    }
}
