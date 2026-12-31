//! Mixture reducing functions, departure functions and the mixture Helmholtz energy.
//! Specs `spec/mixture.yaml`, `spec/departure.yaml`; tests `tests/mixture.rs`. Rust crate only.
//!
//! The crate ships no component or binary-pair data: all are caller input. A mixture of `n`
//! components has `n (n - 1) / 2` pairs, in the order (0,1), (0,2), ..., (1,2), ...
//!
//! Every composition derivative is a partial derivative with respect to one `x_i` with the
//! other mole fractions held constant (the fractions are treated as independent).
//!
//! Mole fractions must be finite, at least 0, and sum to 1 within the larger of `1e-10` and
//! 64 machine epsilons of the type (about `7.6e-6` for `f32`). They are not normalized.

use crate::error::{Error, check_finite, check_non_negative, check_positive, check_rule};
use crate::float::Float;
use crate::fluid::{Derivs, Ideal, PowerTerm, Residual};
use crate::gerg::{GergTerm, gerg_terms};
use crate::ideal::alpha0;
use crate::residual::{alphar, power_terms};

/// The critical (reducing) values of a pure component: `t_c` in K, `rho_c` in mol/m^3.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PureCritical<T> {
    /// Critical temperature in K, finite and greater than 0.
    pub t_c: T,
    /// Critical molar density in mol/m^3, finite and greater than 0.
    pub rho_c: T,
}

/// The GERG-2008 parameters of the pair `(i, j)`, `i < j`; all dimensionless, finite and
/// greater than 0. The order matters: `beta` of `(j, i)` is `1 / beta` of `(i, j)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GergPair<T> {
    /// `beta_T`.
    pub beta_t: T,
    /// `gamma_T`.
    pub gamma_t: T,
    /// `beta_v`.
    pub beta_v: T,
    /// `gamma_v`.
    pub gamma_v: T,
}

/// The Lemmon-Jacobsen parameters of the pair `(i, j)`, finite and of any sign.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LjPair<T> {
    /// Excess of the reducing temperature, in K.
    pub zeta_t: T,
    /// Excess of the reducing molar volume, in m^3/mol.
    pub zeta_v: T,
}

/// The reducing values of a mixture: `t_r` in K, `rho_r` in mol/m^3.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reducing<T> {
    /// Reducing temperature `T_r(x)` in K.
    pub t_r: T,
    /// Reducing molar density `rho_r(x)` in mol/m^3.
    pub rho_r: T,
}

/// A pure component of a mixture: its critical values and its equation of state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Component<'a, T> {
    /// The reducing values of the two equation parts below.
    pub critical: PureCritical<T>,
    /// Ideal-gas part.
    pub ideal: Ideal<'a, T>,
    /// Residual part.
    pub residual: Residual<'a, T>,
}

/// The ideal and residual parts of the mixture `alpha`, with their `delta` and `tau`
/// derivatives. The total is `ideal.plus(residual)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MixtureAlpha<T> {
    /// `sum x_i (alpha0_i + ln x_i)` and derivatives.
    pub ideal: Derivs<T>,
    /// `sum x_i alphar_i(delta, tau)` and derivatives.
    pub residual: Derivs<T>,
}

fn check_fractions<T: Float>(x: &[T]) -> Result<(), Error> {
    let mut sum = T::ZERO;
    for &v in x {
        check_non_negative("x", v)?;
        sum = sum + v;
    }
    let floor = T::from_f64(64.0) * T::EPSILON;
    let fixed = T::from_f64(1e-10);
    let tolerance = if floor > fixed { floor } else { fixed };
    check_rule("x", (sum - T::ONE).abs() <= tolerance, "must sum to 1")
}

fn add<T: Float>(values: &mut [T], k: usize, v: T) {
    if let Some(e) = values.get_mut(k) {
        *e = *e + v;
    }
}

/// A value and its derivatives with respect to `x_i` and `x_j`.
type PairTerm<T> = (T, T, T);

/// `2 beta gamma y x_i x_j (x_i + x_j) / (beta^2 x_i + x_j)`; zero when both fractions are.
fn gerg_pair<T: Float>(xi: T, xj: T, beta: T, gamma: T, y: T) -> PairTerm<T> {
    let b2 = beta * beta;
    let den = b2 * xi + xj;
    if den <= T::ZERO {
        return (T::ZERO, T::ZERO, T::ZERO);
    }
    let c = T::TWO * beta * gamma * y;
    let num = xi * xj * (xi + xj);
    let q = num / den;
    let di = (xj * (T::TWO * xi + xj) - q * b2) / den;
    let dj = (xi * (xi + T::TWO * xj) - q) / den;
    (c * q, c * di, c * dj)
}

/// The sum shared by both methods, for `T_r` and the molar volume `v = 1 / rho_r`.
/// The pure part is `x^2 Y` when `quadratic`, else `x Y`.
fn reduce<T: Float, P>(
    x: &[T],
    pure: &[PureCritical<T>],
    pairs: &[P],
    quadratic: bool,
    dt_dx: &mut [T],
    drho_dx: &mut [T],
    pair_terms: impl Fn(&P, [T; 2], [PureCritical<T>; 2]) -> [PairTerm<T>; 2],
) -> Result<Reducing<T>, Error> {
    let n = x.len();
    check_rule("pure", pure.len() == n, "needs one entry per component")?;
    let count = n * n.saturating_sub(1) / 2;
    check_rule("pairs", pairs.len() == count, "needs n (n - 1) / 2 entries")?;
    check_rule("dt_dx", dt_dx.len() == n, "needs one entry per component")?;
    check_rule(
        "drho_dx",
        drho_dx.len() == n,
        "needs one entry per component",
    )?;
    check_fractions(x)?;
    for c in pure {
        check_positive("t_c", c.t_c)?;
        check_positive("rho_c", c.rho_c)?;
    }
    let (mut t, mut v) = (T::ZERO, T::ZERO);
    let outputs = dt_dx.iter_mut().zip(drho_dx.iter_mut());
    for ((&xi, c), (dt, dv)) in x.iter().zip(pure).zip(outputs) {
        let vc = T::ONE / c.rho_c;
        let (weight, slope) = if quadratic {
            (xi * xi, T::TWO * xi)
        } else {
            (xi, T::ONE)
        };
        t = t + weight * c.t_c;
        v = v + weight * vc;
        *dt = slope * c.t_c;
        *dv = slope * vc;
    }
    let mut next = pairs.iter();
    for (i, (&xi, &ci)) in x.iter().zip(pure).enumerate() {
        let rest = x.iter().zip(pure).enumerate().skip(i + 1);
        for ((j, (&xj, &cj)), pair) in rest.zip(&mut next) {
            let [pt, pv] = pair_terms(pair, [xi, xj], [ci, cj]);
            t = t + pt.0;
            v = v + pv.0;
            add(dt_dx, i, pt.1);
            add(dt_dx, j, pt.2);
            add(drho_dx, i, pv.1);
            add(drho_dx, j, pv.2);
        }
    }
    let rho_r = T::ONE / v;
    // drho_dx holds dv/dx until here
    for d in drho_dx.iter_mut() {
        *d = -(*d * rho_r * rho_r);
    }
    let finite = dt_dx.iter().chain(drho_dx.iter()).all(|d| d.is_finite());
    if finite && t.is_finite() && t > T::ZERO && rho_r.is_finite() && rho_r > T::ZERO {
        Ok(Reducing { t_r: t, rho_r })
    } else {
        Err(Error::NoValue {
            reason: "the reducing values are not finite and positive",
        })
    }
}

/// Finds the scaling temperature and density of a mixture with the GERG-2008 rules. Use it before
/// you work out the energy of a mixture.
///
/// GERG-2008 reducing functions `T_r(x)`, `rho_r(x)` and their composition derivatives.
///
/// `Y_r = sum_i x_i^2 Y_i + sum_{i<j} 2 x_i x_j beta gamma (x_i + x_j) / (beta^2 x_i + x_j)
/// Y_ij`, for `Y = T` with `Y_ij = sqrt(T_ci T_cj)` and for `Y = v = 1 / rho` with
/// `Y_ij = (v_ci^(1/3) + v_cj^(1/3))^3 / 8`.
///
/// Citation: O. Kunz and W. Wagner, GERG-2008, J. Chem. Eng. Data (2012). Written from
/// recall; the paper was not read and no locator is given.
///
/// # How it fits
///
/// Pass the scales to [`crate::mixture::mixture_alpha`] or
/// [`crate::mixture::mixture_alpha_departure`]. [`crate::mixture::reducing_lj`] is an alternative
/// that requires its own pair parameters. Background reading: [mixing
/// rule](https://en.wikipedia.org/wiki/Combining_rules).
///
/// # Usage
///
/// Units: `t_r` and `dt_dx` in K; `rho_r` and `drho_dx` in mol/m^3. Valid range: the input
/// rules of the [module](self); `pure`, `dt_dx` and `drho_dx` have the length of `x`. On an
/// error the content of the output slices is not defined.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a bad length, fraction, critical value or pair parameter;
/// [`Error::NoValue`] when a result is not finite and positive.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::mixture::{GergPair, PureCritical, reducing_gerg};
/// // made-up components
/// let pure = [PureCritical { t_c: 200.0_f64, rho_c: 8000.0 },
///             PureCritical { t_c: 300.0, rho_c: 5000.0 }];
/// let pair = GergPair { beta_t: 1.0, gamma_t: 1.0, beta_v: 1.0, gamma_v: 1.0 };
/// let (mut dt, mut drho) = ([0.0; 2], [0.0; 2]);
/// let r = reducing_gerg(&[1.0, 0.0], &pure, &[pair], &mut dt, &mut drho).unwrap();
/// assert_eq!(r.t_r, 200.0);
/// ```
///
/// # See also
///
/// [`reducing_lj`] (Lemmon-Jacobsen), [`mixture_alpha`].
pub fn reducing_gerg<T: Float>(
    x: &[T],
    pure: &[PureCritical<T>],
    pairs: &[GergPair<T>],
    dt_dx: &mut [T],
    drho_dx: &mut [T],
) -> Result<Reducing<T>, Error> {
    for p in pairs {
        check_positive("beta_t", p.beta_t)?;
        check_positive("gamma_t", p.gamma_t)?;
        check_positive("beta_v", p.beta_v)?;
        check_positive("gamma_v", p.gamma_v)?;
    }
    let third = T::ONE / T::from_f64(3.0);
    let eighth = T::from_f64(0.125);
    reduce(
        x,
        pure,
        pairs,
        true,
        dt_dx,
        drho_dx,
        |p, [xi, xj], [a, b]| {
            let tij = (a.t_c * b.t_c).sqrt();
            let s = (T::ONE / a.rho_c).powf(third) + (T::ONE / b.rho_c).powf(third);
            let vij = eighth * s * s * s;
            [
                gerg_pair(xi, xj, p.beta_t, p.gamma_t, tij),
                gerg_pair(xi, xj, p.beta_v, p.gamma_v, vij),
            ]
        },
    )
}

/// Finds the scaling temperature and density of a mixture with the Lemmon-Jacobsen rules. Use it
/// when your pair parameters are of this kind.
///
/// Lemmon-Jacobsen (LJ) reducing functions `T_r(x)`, `rho_r(x)` and their composition
/// derivatives.
///
/// `T_r = sum_i x_i T_ci + sum_{i<j} x_i x_j zeta_t` and
/// `1 / rho_r = sum_i x_i / rho_ci + sum_{i<j} x_i x_j zeta_v`.
///
/// Citation: E. W. Lemmon and R. T. Jacobsen, mixture models of 1999 and 2004. Written from
/// recall; the papers were not read and no locator is given. The LJ parameters differ from
/// the Kunz-Wagner (GERG) `beta`, `gamma` and cannot be converted by renaming.
///
/// # How it fits
///
/// Pass the result to [`crate::mixture::mixture_alpha`]. Choose [`crate::mixture::reducing_gerg`]
/// only when your model supplies that method's different pair parameters. Background reading:
/// [mixing rule](https://en.wikipedia.org/wiki/Combining_rules).
///
/// # Usage
///
/// Units: `t_r`, `dt_dx` and `zeta_t` in K; `rho_r` and `drho_dx` in mol/m^3; `zeta_v` in
/// m^3/mol. Valid range: as [`reducing_gerg`], with finite `zeta` of any sign.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a bad length, fraction, critical value or pair parameter;
/// [`Error::NoValue`] when a result is not finite and positive.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::mixture::{LjPair, PureCritical, reducing_lj};
/// // made-up components
/// let pure = [PureCritical { t_c: 200.0_f64, rho_c: 8000.0 },
///             PureCritical { t_c: 300.0, rho_c: 5000.0 }];
/// let pair = LjPair { zeta_t: 8.0, zeta_v: 0.0 };
/// let (mut dt, mut drho) = ([0.0; 2], [0.0; 2]);
/// let r = reducing_lj(&[0.5, 0.5], &pure, &[pair], &mut dt, &mut drho).unwrap();
/// assert_eq!(r.t_r, 252.0);
/// ```
///
/// # See also
///
/// [`reducing_gerg`] (GERG-2008), [`mixture_alpha`].
pub fn reducing_lj<T: Float>(
    x: &[T],
    pure: &[PureCritical<T>],
    pairs: &[LjPair<T>],
    dt_dx: &mut [T],
    drho_dx: &mut [T],
) -> Result<Reducing<T>, Error> {
    for p in pairs {
        check_finite("zeta_t", p.zeta_t)?;
        check_finite("zeta_v", p.zeta_v)?;
    }
    reduce(x, pure, pairs, false, dt_dx, drho_dx, |p, [xi, xj], _| {
        [p.zeta_t, p.zeta_v].map(|z| (xi * xj * z, xj * z, xi * z))
    })
}

/// Finds the reduced energy of a mixture and its rates of change, without a departure term. Use
/// it when you have an equation for each component.
///
/// The mixture Helmholtz energy without departure function, with derivatives.
///
/// `alpha = sum x_i (alpha0_i(delta_i, tau_i) + ln x_i) + sum x_i alphar_i(delta, tau)`, with
/// `delta = rho / rho_r`, `tau = T_r / T`, `delta_i = delta rho_r / rho_ci = rho / rho_ci` and
/// `tau_i = tau T_ci / T_r = T_ci / T`.
///
/// The result holds the `delta` and `tau` derivatives at constant `x` and constant reducing
/// values. The slices receive the composition derivatives at constant `delta`, `tau` and
/// reducing values: `ideal_dx[i] = alpha0_i + ln x_i + 1` and `residual_dx[i] = alphar_i`. For a
/// fugacity, add the change of `delta` and `tau` with `x` from the derivatives of the
/// reducing function.
///
/// Citation: O. Kunz and W. Wagner, GERG-2008, J. Chem. Eng. Data (2012). Written from
/// recall; the paper was not read and no locator is given.
///
/// # How it fits
///
/// Get scales from [`crate::mixture::reducing_gerg`] or [`crate::mixture::reducing_lj`] first.
/// Use [`crate::mixture::mixture_alpha_departure`] when pair departure terms are also required.
/// Background reading: [weighted sum](https://en.wikipedia.org/wiki/Weighted_sum).
///
/// # Usage
///
/// All outputs are dimensionless. Valid range: the input rules of the [module](self);
/// finite `delta > 0` and `tau > 0`; finite `t_r > 0` and `rho_r > 0`; the component data of
/// [`Ideal::check`] and [`Residual::check`]; all slices have the length of `x`. A component
/// with `x_i = 0` adds nothing to `alpha`, and its `ideal_dx` is negative infinity (the limit
/// of `ln x_i`). On an error the content of the output slices is not defined.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a bad argument or component field; [`Error::NoValue`] when a
/// result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::mixture::{Component, PureCritical, Reducing, mixture_alpha};
/// use ricemath_helmholtz::{Ideal, Residual};
/// // a made-up component with no residual part
/// let critical = PureCritical { t_c: 300.0_f64, rho_c: 5000.0 };
/// let ideal = Ideal { a1: 0.0, a2: 0.0, c: 2.5, power: &[], planck: &[] };
/// let residual = Residual { power: &[], gauss: &[], nonanalytic: &[] };
/// let part = Component { critical, ideal, residual };
/// let reducing = Reducing { t_r: 300.0, rho_r: 5000.0 };
/// let (mut da0, mut dar) = ([0.0], [0.0]);
/// let m = mixture_alpha(&[1.0], &[part], reducing, 1.0, 1.0, &mut da0, &mut dar).unwrap();
/// assert_eq!(m.ideal.a, 0.0);
/// assert_eq!(da0, [1.0]);
/// ```
///
/// # See also
///
/// [`reducing_gerg`] and [`reducing_lj`] give `reducing`; [`crate::alpha0`], [`crate::alphar`].
pub fn mixture_alpha<T: Float>(
    x: &[T],
    components: &[Component<'_, T>],
    reducing: Reducing<T>,
    delta: T,
    tau: T,
    ideal_dx: &mut [T],
    residual_dx: &mut [T],
) -> Result<MixtureAlpha<T>, Error> {
    let n = x.len();
    let per = "needs one entry per component";
    check_rule("components", components.len() == n, per)?;
    check_rule("ideal_dx", ideal_dx.len() == n, per)?;
    check_rule("residual_dx", residual_dx.len() == n, per)?;
    check_fractions(x)?;
    check_positive("t_r", reducing.t_r)?;
    check_positive("rho_r", reducing.rho_r)?;
    check_positive("delta", delta)?;
    check_positive("tau", tau)?;
    let (mut ideal, mut residual) = (Derivs::zero(), Derivs::zero());
    let outputs = ideal_dx.iter_mut().zip(residual_dx.iter_mut());
    for ((&xi, c), (slot, other)) in x.iter().zip(components).zip(outputs) {
        check_positive("t_c", c.critical.t_c)?;
        check_positive("rho_c", c.critical.rho_c)?;
        let s = reducing.rho_r / c.critical.rho_c;
        let r = c.critical.t_c / reducing.t_r;
        let pure = alpha0(&c.ideal, delta * s, tau * r)?;
        let res = alphar(&c.residual, delta, tau)?;
        let ln_x = xi.ln();
        *slot = pure.a + ln_x + T::ONE;
        *other = res.a;
        let mix_ln = if xi > T::ZERO { xi * ln_x } else { T::ZERO };
        ideal = ideal.plus(Derivs {
            a: xi * pure.a + mix_ln,
            a_d: xi * pure.a_d * s,
            a_t: xi * pure.a_t * r,
            a_dd: xi * pure.a_dd * s * s,
            a_dt: xi * pure.a_dt * s * r,
            a_tt: xi * pure.a_tt * r * r,
        });
        residual = residual.plus(Derivs {
            a: xi * res.a,
            a_d: xi * res.a_d,
            a_t: xi * res.a_t,
            a_dd: xi * res.a_dd,
            a_dt: xi * res.a_dt,
            a_tt: xi * res.a_tt,
        });
    }
    Ok(MixtureAlpha {
        ideal: ideal.finite()?,
        residual: residual.finite()?,
    })
}

/// `F_ij` and the terms of `alphar_ij(delta, tau)` of the pair `(i, j)`, `i < j`.
///
/// Pairs that borrow one set of terms, each with its own `f`, have a generalized departure
/// function (Kunz and Wagner 2012); own terms (usually `f = 1`) are binary-specific.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::mixture::DeparturePair;
/// let pair = DeparturePair { f: 0.0_f64, power: &[], gerg: &[] };
/// assert_eq!(pair.f, 0.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeparturePair<'a, T> {
    /// `F_ij`, dimensionless and finite.
    pub f: T,
    /// Polynomial and exponential terms, with the rules of [`power_terms`].
    pub power: &'a [PowerTerm<T>],
    /// Exponential-Gaussian terms, with the rules of [`gerg_terms`].
    pub gerg: &'a [GergTerm<T>],
}

/// Add the departure sum to the returned value and its `x` derivatives to `dx`.
fn add_departure<T: Float>(
    x: &[T],
    pairs: &[DeparturePair<'_, T>],
    delta: T,
    tau: T,
    dx: &mut [T],
) -> Result<Derivs<T>, Error> {
    let n = x.len();
    let count = n * n.saturating_sub(1) / 2;
    check_rule("pairs", pairs.len() == count, "needs n (n - 1) / 2 entries")?;
    let mut sum = Derivs::zero();
    let mut next = pairs.iter();
    for (i, &xi) in x.iter().enumerate() {
        for ((j, &xj), pair) in x.iter().enumerate().skip(i + 1).zip(&mut next) {
            check_finite("f", pair.f)?;
            let part =
                power_terms(pair.power, delta, tau)?.plus(gerg_terms(pair.gerg, delta, tau)?);
            add(dx, i, xj * pair.f * part.a);
            add(dx, j, xi * pair.f * part.a);
            let w = xi * xj * pair.f;
            let [a, d, t, dd, dt, tt] = part.to_array().map(|v| w * v);
            #[rustfmt::skip]
            let scaled = Derivs { a, a_d: d, a_t: t, a_dd: dd, a_dt: dt, a_tt: tt };
            sum = sum.plus(scaled);
        }
    }
    sum.finite()
}

/// Finds the extra energy that comes from the way pairs of components interact in a mixture. Use
/// it when your mixture model has departure terms.
///
/// The departure function `sum_{i<j} x_i x_j F_ij alphar_ij(delta, tau)` with derivatives.
///
/// Returns the value and the `delta` and `tau` derivatives at constant `x`; `dx[i]` receives
/// `sum_{j != i} x_j F_ij alphar_ij`, the composition derivative at constant `delta` and `tau`.
/// Citation: Kunz and Wagner, J. Chem. Eng. Data 57 (2012) 3032, from recall, not read.
///
/// # How it fits
///
/// Use [`crate::mixture::mixture_alpha`] for the component contributions, or
/// [`crate::mixture::mixture_alpha_departure`] to combine both stages. Background reading:
/// [weighted sum](https://en.wikipedia.org/wiki/Weighted_sum).
///
/// # Usage
///
/// All values are dimensionless. Valid range: fractions by the [module](self) rules; finite
/// `delta >= 0`, `tau > 0` and `f`; the term rules of [`power_terms`] and [`gerg_terms`].
/// `pairs` has `n (n - 1) / 2` entries, `dx` the length of `x` (undefined on an error). The
/// result is exactly zero for a pure component or all `f = 0`; `dx` need not be zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a bad input; [`Error::NoValue`] for a result not finite.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::mixture::departure;
/// // a pure component has no pairs
/// let r = departure(&[1.0_f64], &[], 1.0, 1.0, &mut [0.0]).unwrap();
/// assert_eq!(r.a, 0.0);
/// ```
///
/// # See also
///
/// [`mixture_alpha_departure`] adds this to the mixture energy.
pub fn departure<T: Float>(
    x: &[T],
    pairs: &[DeparturePair<'_, T>],
    delta: T,
    tau: T,
    dx: &mut [T],
) -> Result<Derivs<T>, Error> {
    check_rule("dx", dx.len() == x.len(), "needs one entry per component")?;
    check_fractions(x)?;
    crate::residual::check_point(delta, tau)?;
    dx.fill(T::ZERO);
    let sum = add_departure(x, pairs, delta, tau, dx)?;
    check_slopes(dx)?;
    Ok(sum)
}

fn check_slopes<T: Float>(values: &[T]) -> Result<(), Error> {
    if values.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(Error::NoValue {
            reason: "a composition derivative is not finite",
        })
    }
}

/// Finds the reduced energy of a mixture and its rates of change, with a departure term. Use it
/// when your mixture model has departure terms.
///
/// The mixture Helmholtz energy of [`mixture_alpha`] plus the departure function.
///
/// `residual` and `residual_dx` gain the [`departure`] results; the ideal outputs, and all
/// outputs when every `f = 0`, are those of [`mixture_alpha`].
/// Citation: Kunz and Wagner, J. Chem. Eng. Data 57 (2012) 3032, from recall, not read.
///
/// # How it fits
///
/// This joins [`crate::mixture::mixture_alpha`] and [`crate::mixture::departure`] in one call.
/// Supply scales from [`crate::mixture::reducing_gerg`] or [`crate::mixture::reducing_lj`] first.
/// Background reading: [addition](https://en.wikipedia.org/wiki/Addition).
///
/// # Usage
///
/// All outputs are dimensionless. Valid range: that of [`mixture_alpha`] and, for `pairs`,
/// of [`departure`]. On an error the output slices are not defined.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a bad input; [`Error::NoValue`] for a result not finite.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::mixture::{Reducing, mixture_alpha_departure};
/// // no components: the fractions do not sum to 1
/// let r = Reducing { t_r: 300.0_f64, rho_r: 5000.0 };
/// assert!(mixture_alpha_departure(&[], &[], r, &[], 1.0, 1.0, &mut [], &mut []).is_err());
/// ```
///
/// # See also
///
/// [`mixture_alpha`], [`departure`].
pub fn mixture_alpha_departure<T: Float>(
    x: &[T],
    components: &[Component<'_, T>],
    reducing: Reducing<T>,
    pairs: &[DeparturePair<'_, T>],
    delta: T,
    tau: T,
    ideal_dx: &mut [T],
    residual_dx: &mut [T],
) -> Result<MixtureAlpha<T>, Error> {
    let mut m = mixture_alpha(x, components, reducing, delta, tau, ideal_dx, residual_dx)?;
    let sum = add_departure(x, pairs, delta, tau, residual_dx)?;
    check_slopes(residual_dx)?;
    m.residual = m.residual.plus(sum).finite()?;
    Ok(m)
}

#[rustfmt::skip]
#[path = "generated/mixture.rs"]
mod forms;
pub use forms::*;
