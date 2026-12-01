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

/// The `(p, T)` flash of a pure fluid, `p` in Pa and `t` in K.
///
/// The formula: `rho = density_pt(fluid, p, t, Phase::Stable)`, then
/// `state(fluid, t, rho)`, then the label of [`FlashPhase`]. Input rules, checked in order:
/// [`Fluid::check`], then finite, positive `p` and `t`. No two-phase state is formed.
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
