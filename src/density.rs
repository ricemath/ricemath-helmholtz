//! The density from `(p, T)`: the root of `p(T, rho) = p` of the asked phase.
//!
//! Status: implemented. Row `DENSITY-FROM-P-T`, tests `tests/density.rs`,
//! spec `spec/density.yaml`.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes). `p` in Pa, `t` in K, the result in mol/m^3.
//!
//! ```text
//! pub fn density_pt<T: Float>(fluid: &Fluid<'_, T>, p: T, t: T, phase: Phase) -> Result<T, Error>
//! ```

//!
//! | Spec | Functions | Fixture (arguments; output) |
//! |---|---|---|
//! | `spec/density.yaml` | `density_pt` | `density_pt (fluid, p, t, phase)`: the density; phase 0 `Liquid`, 1 `Vapor`, 2 `Stable` |
//!
//! Definition: the mechanically stable roots (`dp/drho > 0`) of `p(T, rho) = p` in
//! `(0, rho_max]`. `Vapor`: the vapor branch root, else the liquid branch root. `Liquid`: the
//! liquid branch root, else the vapor branch root. `Stable`: of the two, the root of least
//! Gibbs energy (the vapor root on a tie, or when the two are the same root); one root: that
//! root. No root: `Error::NoValue`.
//!
//! Input rules (checked first, in this order): `fluid.check()`; `p` and `t` finite and
//! greater than 0 (names `p`, `t`).
//!
//! Method (keep it: the tolerance factors of the fixture rows were measured for it with a
//! float mirror, `tools/oracle/mirror.py`). `eps = T::EPSILON`:
//!
//! ```text
//! press(rho): delta = rho / rho_red; r = alphar(&fluid.residual, delta, tau)?; x1 = delta r.a_d
//!     f = rho rt (1 + x1) - p;  s = rt (1 + 2 x1 + delta delta r.a_dd);  k = x1 + r.a + ln(delta)
//! branch(rho0): rho = rho0; prev = +infinity
//!     up to 200 steps: (f, s) = press(rho); s <= 0 (or NoValue): no root on this branch
//!         step = f / s; new = rho - step; new <= 0 or new > rho_max: no root on this branch
//!         |step| <= 4 eps new, or (|step| <= 1024 eps new and |step| >= prev): the root is new
//!         prev = |step|; rho = new
//!     200 steps: no root on this branch
//! vapor branch: branch(p / (R t))  (Newton from the ideal-gas density)
//! liquid branch: f of press(rho_max) >= 0: branch(rho_max), else no root
//! Stable with two roots: |rho_l - rho_v| <= 1024 eps rho_l: vapor; k(rho_l) < k(rho_v): liquid
//!     (k is the Gibbs energy / RT up to a function of T); else vapor
//! ```

use crate::error::{Error, check_positive};
use crate::float::Float;
use crate::fluid::{Fluid, Phase};
use crate::residual::alphar;

/// Residual pressure, pressure slope, and reduced Gibbs energy up to a function of T.
fn press<T: Float>(fluid: &Fluid<'_, T>, p: T, rt: T, tau: T, rho: T) -> Option<(T, T, T)> {
    let delta = rho / fluid.rho_red;
    let r = alphar(&fluid.residual, delta, tau).ok()?;
    let x1 = delta * r.a_d;
    let f = rho * rt * (T::ONE + x1) - p;
    let s = rt * (T::ONE + T::TWO * x1 + delta * delta * r.a_dd);
    let k = x1 + r.a + delta.ln();
    (f.is_finite() && s.is_finite() && k.is_finite()).then_some((f, s, k))
}

fn branch<T: Float>(fluid: &Fluid<'_, T>, p: T, rt: T, tau: T, rho0: T) -> Option<T> {
    let mut rho = rho0;
    let mut prev = T::from_f64(f64::INFINITY);
    for _ in 0..200 {
        let (f, s, _) = press(fluid, p, rt, tau, rho)?;
        if s <= T::ZERO {
            return None;
        }
        let step = f / s;
        let new = rho - step;
        if !new.is_finite() || new <= T::ZERO || new > fluid.rho_max {
            return None;
        }
        let size = step.abs();
        if size <= T::from_f64(4.0) * T::EPSILON * new
            || (size <= T::from_f64(1024.0) * T::EPSILON * new && size >= prev)
        {
            return Some(new);
        }
        prev = size;
        rho = new;
    }
    None
}

/// The density solving `p = rho R t (1 + delta alphar_d)` for the requested phase.
///
/// Input rules, checked in order: [`Fluid::check`], then finite, positive `p` and `t`.
/// Newton iteration selects mechanically stable roots in `(0, rho_max]`. If one branch
/// fails, the other is used. [`Phase::Stable`] selects the least Gibbs energy, with the
/// vapor root on a tie. The method and stop rules are in the module doc.
///
/// # Usage
///
/// Use for molar density in mol/m^3 at finite `p > 0` Pa and `t > 0` K.
/// Fluid data must pass [`Fluid::check`]; roots lie in `(0, rho_max]`.
/// Choose liquid, vapor, or least-Gibbs-energy stable root with `phase`.
/// Use [`crate::flash_pt`] when you also need state properties and a phase label.
/// Use molar density, not mass density; a requested branch can fall back to the other.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid fluid field, `p`, or `t`.
/// [`Error::NoValue`] means neither branch returns a finite root within 200 steps,
/// or the Gibbs energy used to select a stable root is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::{Fluid, Ideal, Phase, PowerTerm, Residual, density_pt};
/// // A made-up repulsive fluid: p = rho R T (1 + 0.1 delta).
/// let power = [PowerTerm { n: 0.1_f64, d: 1, t: 0.0, l: 0, gamma: 0.0 }];
/// let fluid = Fluid {
///     t_red: 1.0, rho_red: 1.0, r: 1.0, molar_mass: 1.0,
///     t_crit: 1.0, p_crit: 1.0, rho_crit: 1.0, rho_max: 10.0,
///     ideal: Ideal { a1: 0.0, a2: 0.0, c: 1.0, power: &[], planck: &[] },
///     residual: Residual { power: &power, gauss: &[], nonanalytic: &[] },
/// };
/// let rho = density_pt(&fluid, 10.0, 10.0, Phase::Stable).unwrap();
/// assert!(rho > 0.9 && rho < 1.0);
/// ```
///
/// # See also
///
/// [`crate::flash_pt`] returns the stable density and full state.
/// [`crate::state()`] evaluates properties when temperature and density are known.
pub fn density_pt<T: Float>(fluid: &Fluid<'_, T>, p: T, t: T, phase: Phase) -> Result<T, Error> {
    fluid.check()?;
    check_positive("p", p)?;
    check_positive("t", t)?;
    let rt = fluid.r * t;
    let tau = fluid.t_red / t;
    let vapor = branch(fluid, p, rt, tau, p / rt);
    let liquid = press(fluid, p, rt, tau, fluid.rho_max)
        .filter(|&(f, _, _)| f >= T::ZERO)
        .and_then(|_| branch(fluid, p, rt, tau, fluid.rho_max));
    match (liquid, vapor) {
        (Some(l), Some(v)) => match phase {
            Phase::Liquid => Ok(l),
            Phase::Vapor => Ok(v),
            Phase::Stable => {
                if (l - v).abs() <= T::from_f64(1024.0) * T::EPSILON * l {
                    return Ok(v);
                }
                let no_value = Error::NoValue {
                    reason: "non-finite Gibbs energy",
                };
                let (_, _, kl) = press(fluid, p, rt, tau, l).ok_or(no_value)?;
                let (_, _, kv) = press(fluid, p, rt, tau, v).ok_or(no_value)?;
                Ok(if kl < kv { l } else { v })
            }
        },
        (Some(rho), None) | (None, Some(rho)) => Ok(rho),
        (None, None) => Err(Error::NoValue {
            reason: "neither density branch converged to a root",
        }),
    }
}
