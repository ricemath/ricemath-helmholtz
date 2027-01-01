//! The saturation state at a given pressure: the saturation temperature and the two densities.
//!
//! Status: implemented. Row `SATURATION-AT-P` writes this module and its test file
//! `tests/saturation_p.rs`, and sets `status: implemented` in `spec/saturation_p.yaml`.
//!
//! Type and function to write (keep each signature exactly; the spec file holds the formula,
//! the input rules, the citations and the routes). `p` in Pa; temperatures in K; densities in
//! mol/m^3.
//!
//! ```text
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub struct SaturationP<T> { pub t: T, pub rho_l: T, pub rho_v: T, pub iterations: u32 }
//! pub fn saturation_p<T: Float>(fluid: &Fluid<'_, T>, p: T, t0: T, rho_l0: T, rho_v0: T) -> Result<SaturationP<T>, Error>
//! ```
//!
//! | Spec | Functions | Fixture (arguments; output) |
//! |---|---|---|
//! | `spec/saturation_p.yaml` | `saturation_p` | `saturation_p (fluid, p, t0, rho_l0, rho_v0, out)`: out 0 `t`, 1 `rho_l`, 2 `rho_v` |
//!
//! Input rules (checked first, in this order): `fluid.check()`; `p` finite, greater than 0
//! and less than `fluid.p_crit` (name `p`); `t0` finite, greater than 0 and less than
//! `fluid.t_crit` (`t0`); `rho_l0` finite and greater than 0 (`rho_l0`); `rho_v0` finite,
//! greater than 0 and less than `rho_l0` (`rho_v0`).
//!
//! Method: Newton on `(T, rho_l, rho_v)` with a 3 x 3 solve by Cramer's rule and step halving
//! (keep it: the tolerance factors of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`). `eps = T::EPSILON`:
//!
//! ```text
//! parts(t, rho): delta = rho / rho_red; tau = t_red / t; r = alphar(..)?; rt = R t; x1 = delta r.a_d
//!     pp = rho rt (1 + x1);  pr = rt (1 + 2 x1 + delta delta r.a_dd)
//!     pt = rho R (1 + x1 - delta tau r.a_dt);  k = x1 + r.a + ln(delta)
//!     kr = (2 r.a_d + delta r.a_dd + 1 / delta) / rho_red;  kt = -(tau / t) (delta r.a_dt + r.a_t)
//! x = (t0, rho_l0, rho_v0); prev = +infinity
//! up to 100 steps (iterations = the step count): a = parts(x.t, x.rho_l); b = parts(x.t, x.rho_v)
//!     f = [-(a.pp / p - 1), -(b.pp / p - 1), -(a.k - b.k)]
//!     m = [[a.pt / p, a.pr / p, 0], [b.pt / p, 0, b.pr / p], [a.kt - b.kt, a.kr, -b.kr]]
//!     det3([[a, b, c], [d, e, f], [g, h, i]]) = a (e i - f h) - b (d i - f g) + c (d h - e g)
//!     s_j = det3(m with column j replaced by f) / det3(m), j = 0, 1, 2
//!     lam = 1; up to 30 times: new = x + lam s; accept when 0 < new.t < t_crit and
//!         new.rho_l > new.rho_v > 0; else lam = lam / 2.   30 times: Error::NoConvergence
//!     e = max_j |lam s_j| / new_j;  x = new
//!     e <= 4 eps, or (e <= 1024 eps and e >= prev): return x;  prev = e
//! 100 steps: Error::NoConvergence
//! ```

use crate::ancillary::{ancillary_liquid_density, ancillary_pressure, ancillary_vapor_density};
use crate::error::{Error, check_positive, check_rule};
use crate::float::Float;
use crate::fluid::{AncillaryTerm, Fluid};
use crate::residual::alphar;

/// Saturation solution of `p_l = p_v = p` and `K_l = K_v`, where
/// `K = delta alphar_d + alphar + ln(delta)`.
///
/// Inputs to [`saturation_p`] must satisfy the rules in the module doc.
///
/// # Errors
///
/// Construction by [`saturation_p`] reports invalid inputs or failure to converge.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::saturation_p::SaturationP;
/// let s = SaturationP { t: 0.7_f64, rho_l: 2.0, rho_v: 0.1, iterations: 1 };
/// assert!(s.rho_l > s.rho_v);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SaturationP<T> {
    /// Saturation temperature in K.
    pub t: T,
    /// Saturated liquid density in mol/m^3.
    pub rho_l: T,
    /// Saturated vapor density in mol/m^3.
    pub rho_v: T,
    /// Number of Newton steps, from 1 to 100.
    pub iterations: u32,
}

struct Parts<T> {
    pp: T,
    pr: T,
    pt: T,
    k: T,
    kr: T,
    kt: T,
}

fn parts<T: Float>(fluid: &Fluid<'_, T>, t: T, rho: T) -> Result<Parts<T>, Error> {
    let delta = rho / fluid.rho_red;
    let tau = fluid.t_red / t;
    let r = alphar(&fluid.residual, delta, tau)?;
    let rt = fluid.r * t;
    let x1 = delta * r.a_d;
    Ok(Parts {
        pp: rho * rt * (T::ONE + x1),
        pr: rt * (T::ONE + T::TWO * x1 + delta * delta * r.a_dd),
        pt: rho * fluid.r * (T::ONE + x1 - delta * tau * r.a_dt),
        k: x1 + r.a + delta.ln(),
        kr: (T::TWO * r.a_d + delta * r.a_dd + T::ONE / delta) / fluid.rho_red,
        kt: -(tau / t) * (delta * r.a_dt + r.a_t),
    })
}

fn det3<T: Float>([[a, b, c], [d, e, f], [g, h, i]]: [[T; 3]; 3]) -> T {
    a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g)
}

fn newton_step<T: Float>(a: &Parts<T>, b: &Parts<T>, p: T) -> [T; 3] {
    let [u, v, w] = [-(a.pp / p - T::ONE), -(b.pp / p - T::ONE), -(a.k - b.k)];
    let [[a, b, c], [d, e, f], [g, h, i]] = [
        [a.pt / p, a.pr / p, T::ZERO],
        [b.pt / p, T::ZERO, b.pr / p],
        [a.kt - b.kt, a.kr, -b.kr],
    ];
    let det = det3([[a, b, c], [d, e, f], [g, h, i]]);
    [
        det3([[u, b, c], [v, e, f], [w, h, i]]) / det,
        det3([[a, u, c], [d, v, f], [g, w, i]]) / det,
        det3([[a, b, u], [d, e, v], [g, h, w]]) / det,
    ]
}

fn halve_step<T: Float>(x: [T; 3], s: [T; 3], tc: T) -> Result<([T; 3], T), Error> {
    let [t, rl, rv] = x;
    let [st, sl, sv] = s;
    let mut lam = T::ONE;
    for _ in 0..30 {
        let new = [t + lam * st, rl + lam * sl, rv + lam * sv];
        let [nt, nl, nv] = new;
        if nt > T::ZERO
            && nt < tc
            && nl > nv
            && nv > T::ZERO
            && new.into_iter().all(Float::is_finite)
        {
            let mut e = T::ZERO;
            for (step, value) in s.into_iter().zip(new) {
                let relative = (lam * step).abs() / value;
                if relative > e {
                    e = relative;
                }
            }
            return Ok((new, e));
        }
        lam = lam / T::TWO;
    }
    Err(Error::NoConvergence {
        reason: "saturation pressure step halving exhausted",
    })
}

/// Finds the boiling temperature at a given pressure. Use it when the system pressure is fixed.
///
/// Solve `p_l = p_v = p` and `K_l = K_v` by Newton's method (module doc).
///
/// Checks [`Fluid::check`], then finite positive `p < p_crit`, finite positive
/// `t0 < t_crit`, finite positive `rho_l0`, and finite `0 < rho_v0 < rho_l0`,
/// in that order. Units are molar SI.
///
/// # How it fits
///
/// Use [`crate::saturation_p::saturation_p_from_ancillary`] to obtain fitted starts
/// automatically. Use [`crate::saturation::saturation_t`] instead when temperature is the known
/// input. Background reading: [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method).
///
/// # Usage
///
/// Use for coexistence temperature (K) and both molar densities (mol/m^3).
/// Use [`crate::saturation_t`] when temperature is known instead of pressure.
/// Fluid data must pass [`Fluid::check`]; finite pressure satisfies `0 < p < p_crit` Pa.
/// Supply finite starts `0 < t0 < t_crit` K and `0 < rho_v0 < rho_l0` mol/m^3.
/// Starts must be close enough to converge; use fits or a previous solution.
/// Do not pass mass density or start at the critical temperature or pressure.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid field or argument;
/// [`Error::NoValue`] reports a nonfinite residual evaluation;
/// [`Error::NoConvergence`] reports exhausted step halving or 100 Newton steps.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::{Fluid, Ideal, PowerTerm, Residual, saturation_p};
/// // Made-up polynomial fluid: alphar = -delta tau + delta^2 / 6.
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
/// let s = saturation_p(&fluid, 0.1, 0.8, 2.5, 0.15).unwrap();
/// assert!(s.t > 0.5 && s.t < 1.0 && s.rho_l > s.rho_v);
/// ```
///
/// # See also
///
/// [`crate::saturation_t`] solves at fixed temperature.
/// [`crate::ancillary_pressure`] estimates pressure from a fit.
/// # References
///
/// - Method: `docs/methods/saturation_p.md#saturation_p`.
/// - Status: gap, listed in `docs/missing-citations.txt`.
/// - No source was read for this method.
pub fn saturation_p<T: Float>(
    fluid: &Fluid<'_, T>,
    p: T,
    t0: T,
    rho_l0: T,
    vapor_start: T,
) -> Result<SaturationP<T>, Error> {
    fluid.check()?;
    check_positive("p", p)?;
    check_rule("p", p < fluid.p_crit, "must be below p_crit")?;
    check_positive("t0", t0)?;
    check_rule("t0", t0 < fluid.t_crit, "must be below t_crit")?;
    check_positive("rho_l0", rho_l0)?;
    check_positive("rho_v0", vapor_start)?;
    check_rule("rho_v0", vapor_start < rho_l0, "must be below rho_l0")?;
    let mut x = [t0, rho_l0, vapor_start];
    let mut prev = T::from_f64(f64::INFINITY);
    for iterations in 1..=100 {
        let [t, rl, rv] = x;
        let s = newton_step(&parts(fluid, t, rl)?, &parts(fluid, t, rv)?, p);
        let (new, e) = halve_step(x, s, fluid.t_crit)?;
        x = new;
        if e <= T::from_f64(4.0) * T::EPSILON
            || (e <= T::from_f64(1024.0) * T::EPSILON && e >= prev)
        {
            let [t, rho_l, rho_v] = x;
            return Ok(SaturationP {
                t,
                rho_l,
                rho_v,
                iterations,
            });
        }
        prev = e;
    }
    Err(Error::NoConvergence {
        reason: "saturation pressure iteration exhausted",
    })
}

/// Finds a boiling temperature from a fitted pressure curve. Use it to get a starting temperature
/// for a more detailed solve.
///
/// Invert an increasing ancillary pressure fit by bisection on its log pressure ratio.
///
/// # How it fits
///
/// Use [`crate::ancillary::ancillary_pressure`] to evaluate the forward fit.
/// [`crate::saturation_p::saturation_p_from_ancillary`] uses this estimate to start a full solve.
/// Background reading: [Bisection](https://en.wikipedia.org/wiki/Bisection_method).
///
/// # Usage
///
/// Supply an increasing fit on `[t_min, t_crit]` (K, Pa); stop at width `4 eps t`.
///
/// # Errors
///
/// Checks terms and critical constants as [`ancillary_pressure`], then finite
/// `0 < t_min < t_crit` and `0 < p < p_crit`. Invalid inputs name their argument.
/// Returns [`Error::NoValue`] below the bracket; [`Error::NoConvergence`] after 200 halvings.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::{AncillaryTerm, ancillary_pressure};
/// use ricemath_helmholtz::saturation_p::ancillary_temperature;
/// let terms = [AncillaryTerm { n: -4.0_f64, t: 1.0 }];
/// let p = ancillary_pressure(&terms, 400.0, 1e6, 300.0).unwrap();
/// let t = ancillary_temperature(&terms, 400.0, 1e6, 200.0, p).unwrap();
/// assert!((t - 300.0).abs() < 1e-10);
/// ```
///
/// # See also
///
/// [`saturation_p_from_ancillary`] uses the fit as an equilibrium solver start.
/// # References
///
/// - Method: `docs/methods/saturation_p.md#ancillary_temperature`.
/// - Status: complete (definition).
pub fn ancillary_temperature<T: Float>(
    terms: &[AncillaryTerm<T>],
    t_crit: T,
    p_crit: T,
    t_min: T,
    p: T,
) -> Result<T, Error> {
    ancillary_pressure(terms, t_crit, p_crit, t_crit)?;
    check_positive("t_min", t_min)?;
    check_rule("t_min", t_min < t_crit, "must be below t_crit")?;
    check_positive("p", p)?;
    check_rule("p", p < p_crit, "must be below p_crit")?;
    let lower = ancillary_pressure(terms, t_crit, p_crit, t_min)?;
    if p < lower {
        return Err(Error::NoValue {
            reason: "pressure below ancillary bracket",
        });
    }
    if p == lower {
        return Ok(t_min);
    }
    let (mut lo, mut hi) = (t_min, t_crit);
    for _ in 0..200 {
        let t = lo + (hi - lo) / T::TWO;
        let residual = (ancillary_pressure(terms, t_crit, p_crit, t)? / p).ln();
        if residual == T::ZERO || hi - lo <= T::from_f64(4.0) * T::EPSILON * t {
            return Ok(t);
        }
        if residual < T::ZERO {
            lo = t;
        } else {
            hi = t;
        }
    }
    Err(Error::NoConvergence {
        reason: "ancillary temperature bisection exhausted",
    })
}

/// Finds a boiling state at a known pressure with fitted curves to supply the starting values.
/// Use it when you do not have starting densities.
///
/// Solve saturation at pressure using three caller ancillary fits for starts.
///
/// # How it fits
///
/// This joins [`crate::saturation_p::ancillary_temperature`], the density fits and
/// [`crate::saturation_p::saturation_p`]. Use [`crate::critical::saturation_t_from_ancillary`]
/// when temperature is known instead. Background reading:
/// [bisection](https://en.wikipedia.org/wiki/Bisection_method).
///
/// # Usage
///
/// Fits supply molar SI starts close enough for [`saturation_p`] to converge.
///
/// # Errors
///
/// Propagates errors from [`ancillary_temperature`], the density fits and
/// [`saturation_p`], in that order. See those functions for input rules.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::{AncillaryTerm, Float, Fluid, Error};
/// use ricemath_helmholtz::saturation_p::{saturation_p_from_ancillary, SaturationP};
/// fn solve<T: Float>(f: &Fluid<'_, T>, fits: [&[AncillaryTerm<T>]; 3], t_min: T, p: T)
///     -> Result<SaturationP<T>, Error> {
///     saturation_p_from_ancillary(f, fits[0], fits[1], fits[2], t_min, p)
/// }
/// ```
///
/// # See also
///
/// [`saturation_p`] accepts explicit starts.
/// # References
///
/// - Method: `docs/methods/saturation_p.md#saturation_p_from_ancillary`.
/// - Status: complete (definition).
pub fn saturation_p_from_ancillary<T: Float>(
    fluid: &Fluid<'_, T>,
    pressure: &[AncillaryTerm<T>],
    liquid: &[AncillaryTerm<T>],
    vapor: &[AncillaryTerm<T>],
    t_min: T,
    p: T,
) -> Result<SaturationP<T>, Error> {
    let t0 = ancillary_temperature(pressure, fluid.t_crit, fluid.p_crit, t_min, p)?;
    let rho_l0 = ancillary_liquid_density(liquid, fluid.t_crit, fluid.rho_crit, t0)?;
    let vapor_start = ancillary_vapor_density(vapor, fluid.t_crit, fluid.rho_crit, t0)?;
    saturation_p(fluid, p, t0, rho_l0, vapor_start)
}

#[rustfmt::skip]
#[path = "generated/saturation_p.rs"]
mod forms;
pub use forms::*;

use num_core::measured::{Measured, Uncertain, UncertainError};

/// Inverse ancillary temperature with independent measured critical values and pressure.
/// Use it to propagate independent measurement standard deviations through this calculation.
///
/// The fit coefficients and lower search bound `t_min` are fixed settings.
/// Precision: f64; the value retains the bits of [`ancillary_temperature`].
///
/// # Errors
///
/// Returns `Unavailable` if the plain call fails or no single finite slope exists.
///
/// # Examples
///
/// ```
/// use num_core::measured::Measured;
/// use ricemath_helmholtz::{AncillaryTerm, saturation_p::ancillary_temperature_u};
/// let fit = [AncillaryTerm { n: -1.0, t: 1.0 }];
/// let result = ancillary_temperature_u(&fit, Measured::exact(10.0),
///     Measured::exact(2.0), 1.0, Measured::new(1.0, 0.001).unwrap()).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
/// # Usage
///
/// Pass measured inputs in the same SI units as [`ancillary_temperature`].
///
/// # See also
///
/// [`ancillary_temperature`] evaluates exact input values.
///
/// # How it fits
///
/// It wraps [`ancillary_temperature`] using [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # References
///
/// Same method as `ancillary_temperature`; its entry holds the sources.
pub fn ancillary_temperature_u(
    terms: &[AncillaryTerm<f64>],
    t_crit: Measured<f64>,
    p_crit: Measured<f64>,
    t_min: f64,
    p: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    crate::numeric_slope::scalar(
        |&[tc, pc, p]| ancillary_temperature(terms, tc, pc, t_min, p),
        &["t_crit", "p_crit", "p"],
        &[t_crit, p_crit, p],
    )
}

#[cfg(test)]
mod tests {
    use super::{det3, halve_step, parts};
    use crate::error::Error;
    use crate::fluid::{Fluid, Ideal, PowerTerm, Residual};

    #[test]
    fn determinant_with_zero_diagonal_and_singular_matrix() {
        let m = [[0.0_f64, 2.0, 3.0], [4.0, 0.0, 6.0], [7.0, 8.0, 0.0]];
        assert_eq!(det3(m).to_bits(), 180.0_f64.to_bits());
        let singular = [[1.0_f32, 2.0, 3.0], [2.0, 4.0, 6.0], [3.0, 6.0, 9.0]];
        assert_eq!(det3(singular).to_bits(), 0.0_f32.to_bits());
    }

    #[test]
    fn step_halving_preserves_the_domain() {
        let (new, e) = halve_step([0.5_f64, 3.0, 1.0], [0.0, -3.0, 1.0], 1.0).unwrap();
        assert_eq!(
            new.map(f64::to_bits),
            [0.5_f64, 2.25, 1.25].map(f64::to_bits)
        );
        assert_eq!(e.to_bits(), (1.0_f64 / 3.0).to_bits());
        assert!(matches!(
            halve_step([0.5_f32, 3.0, 1.0], [f32::NAN, 0.0, 0.0], 1.0),
            Err(Error::NoConvergence { .. })
        ));
    }

    /// Given a step landing on a domain boundary, when halved, then it stays strictly inside.
    #[test]
    fn step_halving_rejects_exact_boundaries() {
        for (step, expected) in [
            ([-0.5, 0.0, 0.0], [0.25, 3.0, 1.0]),
            ([0.5, 0.0, 0.0], [0.75, 3.0, 1.0]),
            ([0.0, 0.0, -1.0], [0.5, 3.0, 0.5]),
        ] {
            let (new, _) = halve_step([0.5_f64, 3.0, 1.0], step, 1.0).unwrap();
            assert_eq!(new.map(f64::to_bits), expected.map(f64::to_bits));
        }
    }

    /// Given a temperature-independent residual pressure, when differentiated, then only ideal pressure contributes.
    #[test]
    fn pressure_temperature_derivative_cancels_residual() {
        let power = [PowerTerm {
            n: 1.0_f64,
            d: 1,
            t: 1.0,
            l: 0,
            gamma: 0.0,
        }];
        let fluid = Fluid {
            t_red: 4.0,
            rho_red: 2.0,
            r: 3.0,
            molar_mass: 1.0,
            t_crit: 4.0,
            p_crit: 1.0,
            rho_crit: 2.0,
            rho_max: 8.0,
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
        // alphar = delta*tau gives p = 3*rho*T + 6*rho^2, hence dp/dT = 3*rho.
        let result = parts(&fluid, 2.0, 4.0).unwrap();
        assert_eq!(result.pt.to_bits(), 12.0_f64.to_bits());
        // With alphar = delta instead, p = (3*rho + 1.5*rho^2)*T.
        let power = [PowerTerm { t: 0.0, ..power[0] }];
        let fluid = Fluid {
            residual: Residual {
                power: &power,
                ..fluid.residual
            },
            ..fluid
        };
        assert_eq!(
            parts(&fluid, 2.0, 4.0).unwrap().pt.to_bits(),
            36.0_f64.to_bits()
        );
    }
}
