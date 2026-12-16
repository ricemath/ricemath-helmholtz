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

use crate::error::{Error, check_positive, check_rule};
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

const NO_SPINODAL: Error = Error::NoValue {
    reason: "no spinodal bracket",
};

fn stiffness<T: Float>(fluid: &Fluid<'_, T>, t: T, rho: T) -> Result<T, Error> {
    let d = rho / fluid.rho_red;
    let r = alphar(&fluid.residual, d, fluid.t_red / t)?;
    let s = T::ONE + T::TWO * d * r.a_d + d * d * r.a_dd;
    if s.is_finite() {
        Ok(s)
    } else {
        Err(NO_SPINODAL)
    }
}

fn grid<T: Float>(fluid: &Fluid<'_, T>, i: u32) -> T {
    fluid.rho_max
        * (T::from_f64(-40.0 * core::f64::consts::LN_2) * T::from_f64(f64::from(i) / 512.0)).exp()
}

fn spinodal<T: Float>(fluid: &Fluid<'_, T>, t: T, vapor: bool) -> Result<T, Error> {
    let mut a = grid(fluid, if vapor { 512 } else { 0 });
    let mut sa = stiffness(fluid, t, a)?;
    for i in 1..=512 {
        let mut b = grid(fluid, if vapor { 512 - i } else { i });
        let sb = stiffness(fluid, t, b)?;
        if sa == T::ZERO {
            return Ok(a);
        }
        if sb == T::ZERO {
            return Ok(b);
        }
        if (sa < T::ZERO) != (sb < T::ZERO) {
            for _ in 0..200 {
                let mid = a + (b - a) * T::HALF;
                if (b - a).abs() <= T::from_f64(4.0) * T::EPSILON * mid {
                    return Ok(mid);
                }
                let sm = stiffness(fluid, t, mid)?;
                if sm == T::ZERO {
                    return Ok(mid);
                }
                if (sm < T::ZERO) == (sa < T::ZERO) {
                    a = mid;
                    sa = sm;
                } else {
                    b = mid;
                }
            }
            return Err(Error::NoConvergence {
                reason: "bisection exceeded 200 steps",
            });
        }
        a = b;
        sa = sb;
    }
    Err(NO_SPINODAL)
}

/// The least and greatest spinodal densities, in mol/m^3, at temperature `t` in K.
///
/// Scans 512 logarithmic intervals from each end of `[rho_max 2^-40, rho_max]`,
/// then bisects each first sign change to `4 eps rho`. Cost: at most 1426 residual evaluations.
///
/// # Usage
/// Use at a subcritical temperature to bound the unstable density interval.
/// # See also
/// [`crate::saturation_t`] locates coexisting stable vapor and liquid densities.
/// # Errors
/// [`Error::InvalidInput`] follows `fluid.check()` then finite positive `t`.
/// [`Error::NoValue`] means a root was not bracketed or an evaluation was not finite.
/// [`Error::NoConvergence`] means bisection exceeded 200 steps.
///
/// # Examples
/// ```no_run
/// # fn example(fluid: &ricemath_helmholtz::Fluid<'_, f64>) -> Result<(), ricemath_helmholtz::Error> {
/// let [vapor, liquid] = ricemath_helmholtz::density::spinodal_densities(fluid, 300.0)?;
/// assert!(vapor <= liquid);
/// # Ok(()) }
/// ```
pub fn spinodal_densities<T: Float>(fluid: &Fluid<'_, T>, t: T) -> Result<[T; 2], Error> {
    fluid.check()?;
    check_positive("t", t)?;
    Ok([spinodal(fluid, t, true)?, spinodal(fluid, t, false)?])
}

/// A critical point found by [`critical_point`].
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::density::CriticalPoint;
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

/// The critical point, where `dp/drho = d2p/drho2 = 0`, from a start `(t0, rho0)`.
///
/// Newton iteration on `(delta, tau)` for the stiffness `1 + 2 delta a_d + delta^2 a_dd`
/// and its density slope. The third derivative and the Jacobian are finite differences,
/// so the accuracy is about `eps^0.8` relative (`f32`: about 1e-3 or better).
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
/// use ricemath_helmholtz::{Fluid, Ideal, PowerTerm, Residual, density::critical_point};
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
/// [`spinodal_densities`] gives the two densities that merge at this point.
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
                return Err(NO_SPINODAL);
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

#[cfg(test)]
mod mutant_tests {
    use super::{branch, grid, press, spinodal};
    use crate::{Fluid, Ideal, PowerTerm, Residual};

    fn fluid(power: &[PowerTerm<f64>]) -> Fluid<'_, f64> {
        Fluid {
            t_red: 1.0,
            rho_red: 1.0,
            r: 1.0,
            molar_mass: 1.0,
            t_crit: 1.0,
            p_crit: 1.0,
            rho_crit: 1.0,
            rho_max: 4.0,
            ideal: Ideal {
                a1: 0.0,
                a2: 0.0,
                c: 1.0,
                power: &[],
                planck: &[],
            },
            residual: Residual {
                power,
                gauss: &[],
                nonanalytic: &[],
            },
        }
    }

    #[test]
    fn pressure_rejects_partial_overflow() {
        let f = fluid(&[]);
        assert!(press(&f, 1.0, f64::MAX, 1.0, 2.0).is_none());
        assert!(press(&f, 1.0, f64::INFINITY, 1.0, 2.0).is_none());
    }

    #[test]
    fn branch_rejects_nonpositive_and_outside_newton_steps() {
        let f = fluid(&[]);
        assert!(branch(&f, 0.0, 1.0, 1.0, 1.0).is_none());
        assert!(branch(&f, 8.0, 1.0, 1.0, 1.0).is_none());
        assert_eq!(branch(&f, 4.0, 1.0, 1.0, 1.0), Some(4.0));
    }

    #[test]
    fn logarithmic_grid_has_exact_endpoints() {
        let f = fluid(&[]);
        assert_eq!(grid(&f, 0).to_bits(), 4.0_f64.to_bits());
        assert!((grid(&f, 512) - libm::ldexp(4.0, -40)).abs() <= f64::EPSILON * 4.0);
        assert!((grid(&f, 256) - libm::ldexp(4.0, -20)).abs() <= f64::EPSILON * 4.0);
    }

    #[test]
    fn spinodal_bisection_finds_an_exact_linear_stiffness_zero() {
        // alphar = -delta/3 gives stiffness 1 - 2 delta/3, with root 3/2.
        let power = [PowerTerm {
            n: -1.0 / 3.0,
            d: 1,
            t: 0.0,
            l: 0,
            gamma: 0.0,
        }];
        let f = fluid(&power);
        for vapor in [false, true] {
            assert!((spinodal(&f, 1.0, vapor).unwrap() - 1.5).abs() <= 8.0 * f64::EPSILON);
        }
    }

    #[test]
    fn stable_density_uses_vapor_on_an_exact_gibbs_tie() {
        // Equal-pressure roots at 1 and 2 can also have equal Gibbs energy;
        // search adjacent coefficients to account for rounding of ln(2).
        let cubic = 6.0 * libm::log(2.0) - 4.0;
        let linear = (-1.0 - 7.0 * cubic) / 3.0;
        let mut found = false;
        for offset in -100_i64..=100 {
            let n = f64::from_bits(linear.to_bits().checked_add_signed(offset).unwrap());
            let power = [
                PowerTerm {
                    n,
                    d: 1,
                    t: 0.0,
                    l: 0,
                    gamma: 0.0,
                },
                PowerTerm {
                    n: cubic / 2.0,
                    d: 2,
                    t: 0.0,
                    l: 0,
                    gamma: 0.0,
                },
            ];
            let mut f = fluid(&power);
            f.rho_max = 2.0;
            let p = 2.0 * (1.0 + 2.0 * n + 4.0 * cubic);
            let Some(l) = branch(&f, p, 1.0, 1.0, 2.0) else {
                continue;
            };
            let Some(v) = branch(&f, p, 1.0, 1.0, p) else {
                continue;
            };
            let kl = press(&f, p, 1.0, 1.0, l).unwrap().2;
            let kv = press(&f, p, 1.0, 1.0, v).unwrap().2;
            if (l - v).abs() > 0.5 && kl.to_bits() == kv.to_bits() {
                found = true;
                assert_eq!(
                    super::density_pt(&f, p, 1.0, crate::Phase::Stable)
                        .unwrap()
                        .to_bits(),
                    v.to_bits()
                );
            }
        }
        assert!(found);
    }

    #[test]
    fn spinodal_scan_includes_the_upper_endpoint_from_both_directions() {
        // Given stiffness 1 - rho/4, when scanning either way, then rho_max
        // itself is included even though no interior grid point changes sign.
        let power = [PowerTerm {
            n: -0.125,
            d: 1,
            t: 0.0,
            l: 0,
            gamma: 0.0,
        }];
        let f = fluid(&power);
        for vapor in [false, true] {
            assert_eq!(
                spinodal(&f, 1.0, vapor).unwrap().to_bits(),
                4.0_f64.to_bits()
            );
        }
    }

    #[test]
    fn close_density_roots_keep_the_vapor_bits() {
        // Given two rounded versions of a unique large root, when their Gibbs
        // ordering differs by rounding, then Stable still returns the vapor bits.
        let mut found = false;
        for n in [0.01, 0.1, 1.0, 4.0] {
            let power = [PowerTerm {
                n,
                d: 1,
                t: 0.0,
                l: 0,
                gamma: 0.0,
            }];
            let mut f = fluid(&power);
            f.rho_max = 1e9;
            for index in 1..=100 {
                let p = 1e6 * f64::from(index);
                let l = branch(&f, p, 1.0, 1.0, f.rho_max).unwrap();
                let v = branch(&f, p, 1.0, 1.0, p).unwrap();
                if l.to_bits() != v.to_bits()
                    && press(&f, p, 1.0, 1.0, l).unwrap().2 < press(&f, p, 1.0, 1.0, v).unwrap().2
                {
                    found = true;
                    assert_eq!(
                        super::density_pt(&f, p, 1.0, crate::Phase::Stable)
                            .unwrap()
                            .to_bits(),
                        v.to_bits()
                    );
                }
            }
        }
        assert!(found);
    }

    #[test]
    fn decreasing_noise_step_is_not_premature_convergence() {
        // Given p = rho + rho^2/8 with exact root 1/4, when the start is
        // nine ulps above it, then a decreasing noise-size step must be refined.
        let power = [PowerTerm {
            n: 0.125,
            d: 1,
            t: 0.0,
            l: 0,
            gamma: 0.0,
        }];
        let f = fluid(&power);
        let start = f64::from_bits(0.25_f64.to_bits() + 9);
        assert_eq!(
            branch(&f, 33.0 / 128.0, 1.0, 1.0, start).unwrap().to_bits(),
            0.25_f64.to_bits()
        );
    }
}
