//! The thermodynamic state from `(T, rho)`: pressure, energies, entropy, heat capacities,
//! speed of sound, pressure derivatives and the fugacity coefficient.
//!
//! Status: implemented. Row `STATE-PROPERTIES-FROM-T-RHO`; spec `spec/state.yaml`,
//! tests `tests/state.rs`.
//!
//! Type and function to write (keep each signature exactly; the spec file holds the formula,
//! the input rules, the citations and the routes). Molar SI units: `t` in K, `rho` in
//! mol/m^3; energies in J/mol; `s`, `cv`, `cp` in J/(mol K); `w` in m/s.
//!
//! ```text
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub struct State<T> { pub p: T, pub z: T, pub u: T, pub h: T, pub s: T, pub a: T, pub g: T,
//!     pub cv: T, pub cp: T, pub w: T, pub dp_drho: T, pub dp_dt: T, pub ln_phi: T }
//! impl<T: Float> State<T> { pub fn to_array(self) -> [T; 13] }   // the fields in this order
//! pub fn state<T: Float>(fluid: &Fluid<'_, T>, t: T, rho: T) -> Result<State<T>, Error>
//! ```
//!
//! | Spec | Functions | Fixture (arguments; output) |
//! |---|---|---|
//! | `spec/state.yaml` | `state` | `state (fluid, t, rho, out)`: `to_array()[out]`, out 0 `p` ... 12 `ln_phi` |
//!
//! Input rules (checked first, in this order): `fluid.check()`; `t` and `rho` finite and
//! greater than 0 (`crate::error::check_positive`, names `t`, `rho`).
//!
//! Method (keep it and its order of operations: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). `i = alpha0`,
//! `r = alphar` (the seed functions), `R = fluid.r`, `M = fluid.molar_mass`:
//!
//! ```text
//! delta = rho / rho_red;  tau = t_red / t;  i = alpha0(&fluid.ideal, delta, tau)?;
//! r = alphar(&fluid.residual, delta, tau)?   (its NoValue passes on)
//! rt = R t;  x1 = delta r.a_d;  x2 = delta delta r.a_dd;  x3 = delta tau r.a_dt
//! dpr = 1 + 2 x1 + x2;  z = 1 + x1
//! dpr <= 0 or z <= 0: Error::NoValue (mechanically unstable, or p <= 0)
//! tat = tau (i.a_t + r.a_t);  ctt = tau tau (i.a_tt + r.a_tt);  y = 1 + x1 - x3
//! w2 = rt / M (dpr - y y / ctt);  w2 <= 0: Error::NoValue
//! ar = i.a + r.a;  cv = -R ctt
//! p = rho rt z;  u = rt tat;  h = rt (z + tat);  s = R (tat - ar);  a = rt ar;  g = rt (ar + z)
//! cp = cv + R (y y / dpr);  w = sqrt(w2);  dp_drho = rt dpr;  dp_dt = rho R y
//! ln_phi = r.a + x1 - ln_1p(x1)
//! each field not finite: Error::NoValue
//! ```
//!
//! `ln_1p(x1)` keeps `ln_phi` accurate near the ideal gas (small `x1`), where `ln(z)` loses
//! the digits.

use crate::error::{Error, check_positive};
use crate::float::Float;
use crate::fluid::Fluid;
use crate::ideal::alpha0;
use crate::residual::alphar;

/// Thermodynamic properties from `alpha = alpha0 + alphar`, in molar SI units.
///
/// Construct with [`state`], which checks the fluid and positive finite temperature and
/// density. For example, `h = u + p / rho` and `g = h - t s`.
///
/// # Errors
///
/// This value stores fields without validation; [`state`] reports invalid inputs and
/// unavailable properties.
///
/// # Examples
///
/// See [`state`] for a made-up fluid and a bound on `cp - cv`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State<T> {
    /// Pressure, `rho R T z`, in Pa.
    pub p: T,
    /// Compressibility factor, `1 + delta alphar_d`.
    pub z: T,
    /// Internal energy, `R T tau alpha_t`, in J/mol.
    pub u: T,
    /// Enthalpy, `R T (z + tau alpha_t)`, in J/mol.
    pub h: T,
    /// Entropy, `R (tau alpha_t - alpha)`, in J/(mol K).
    pub s: T,
    /// Helmholtz energy, `R T alpha`, in J/mol.
    pub a: T,
    /// Gibbs energy, `R T (alpha + z)`, in J/mol.
    pub g: T,
    /// Isochoric heat capacity, `-R tau^2 alpha_tt`, in J/(mol K).
    pub cv: T,
    /// Isobaric heat capacity, `cv + R y^2 / dpr`, in J/(mol K).
    pub cp: T,
    /// Speed of sound, `sqrt(R T / M (dpr - y^2 / ctt))`, in m/s.
    pub w: T,
    /// Isothermal pressure derivative, `R T dpr`.
    pub dp_drho: T,
    /// Isochoric pressure derivative, `rho R y`, in Pa/K.
    pub dp_dt: T,
    /// Log fugacity coefficient, `alphar + x1 - ln_1p(x1)`.
    pub ln_phi: T,
}

/// Derived response properties from a mechanically stable thermodynamic state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StateDerived<T> {
    /// Isothermal compressibility, in 1/Pa.
    pub kappa_t: T,
    /// Isobaric thermal expansion coefficient, in 1/K.
    pub alpha_p: T,
    /// Joule-Thomson coefficient, in K/Pa.
    pub mu_jt: T,
    /// Isentropic compressibility, in 1/Pa.
    pub kappa_s: T,
    /// Heat capacity ratio, `cp / cv`.
    pub gamma: T,
    /// Isentropic exponent, `rho M w^2 / p`.
    pub kappa_isentropic: T,
}

impl<T: Float> StateDerived<T> {
    /// Puts the six response properties into a fixed list. Use it when your output code needs a
    /// fixed field order.
    ///
    /// The six fields in fixture order.
    ///
    /// # How it fits
    ///
    /// Obtain the response set from [`crate::state::state_derived`]. Use
    /// [`crate::state::State::to_array`] for the basic state properties instead. Background
    /// reading: [array](https://en.wikipedia.org/wiki/Array_(data_structure)).
    ///
    /// # Usage
    ///
    /// Use it to iterate over the response properties as `f32` or `f64`, in the order
    /// `kappa_t, alpha_p, mu_jt, kappa_s, gamma, kappa_isentropic`. Values retain the
    /// molar SI units documented on [`StateDerived`]; the conversion copies them
    /// without validation or arithmetic.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_helmholtz::state::StateDerived;
    /// // Made-up values to demonstrate the field order.
    /// let response = StateDerived {
    ///     kappa_t: 0.0_f64, alpha_p: 1.0, mu_jt: 2.0,
    ///     kappa_s: 3.0, gamma: 4.0, kappa_isentropic: 5.0,
    /// };
    /// assert_eq!(response.to_array(), [0.0, 1.0, 2.0, 3.0, 4.0, 5.0]);
    /// ```
    ///
    /// # See also
    ///
    /// - [`state_derived`]: computes the response properties.
    /// - [`State::to_array`]: converts the underlying thermodynamic properties.
    /// # References
    ///
    /// - Method: `docs/methods/state.md#statederived-accessors`.
    /// - Status: complete (definition).
    #[must_use]
    pub fn to_array(self) -> [T; 6] {
        [
            self.kappa_t,
            self.alpha_p,
            self.mu_jt,
            self.kappa_s,
            self.gamma,
            self.kappa_isentropic,
        ]
    }
}

/// Finds how a substance responds to changes in temperature and pressure. Use it to study
/// expansion, compression or cooling during a pressure drop.
///
/// Evaluate derived state properties from the checked state at `(t, rho)`.
///
/// # How it fits
///
/// This calls [`crate::state::state`] first. Use [`crate::state::StateDerived::to_array`] to
/// export the response values in a fixed order. Background reading: [thermodynamic
/// relations](https://en.wikipedia.org/wiki/Thermodynamic_potential).
///
/// # Usage
///
/// Use it to compute compressibilities, thermal expansion, the Joule-Thomson
/// coefficient and heat capacity ratios from a temperature and molar density.
/// Supply finite, positive `t` in K and `rho` in mol/m^3, in either `f32` or `f64`.
/// The function calls [`state`] to check the fluid and evaluate the underlying
/// properties. Results use the units documented on [`StateDerived`].
///
/// # Errors
///
/// Returns the input or state error from [`state`], or [`Error::NoValue`] if a derived
/// property is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::state::state_derived;
/// use ricemath_helmholtz::{Fluid, Ideal, Residual};
/// // A made-up ideal gas with constant heat capacities.
/// let fluid = Fluid {
///     t_red: 300.0_f64, rho_red: 1000.0, r: 8.314, molar_mass: 0.03,
///     t_crit: 300.0, p_crit: 1e6, rho_crit: 1000.0, rho_max: 4000.0,
///     ideal: Ideal { a1: 0.0, a2: 0.0, c: 2.5, power: &[], planck: &[] },
///     residual: Residual { power: &[], gauss: &[], nonanalytic: &[] },
/// };
/// let response = state_derived(&fluid, 450.0, 100.0).unwrap();
/// assert!((response.gamma - 1.4).abs() <= 1e-12);
/// assert!((450.0 * response.alpha_p - 1.0).abs() <= 1e-12);
/// assert!(response.to_array().iter().all(|v| v.is_finite()));
/// ```
///
/// # See also
///
/// - [`state`]: the underlying thermodynamic properties at `(t, rho)`.
/// - [`StateDerived::to_array`]: the six response properties as an array.
/// - [`joule_thomson_zero_density`](crate::virial::joule_thomson_zero_density):
///   the limiting Joule-Thomson coefficient at zero density.
/// # References
///
/// - Method: `docs/methods/state.md#state_derived`.
/// - Status: complete (derived).
pub fn state_derived<T: Float>(
    fluid: &Fluid<'_, T>,
    t: T,
    rho: T,
) -> Result<StateDerived<T>, Error> {
    let s = state(fluid, t, rho)?;
    let m = fluid.molar_mass;
    let result = StateDerived {
        kappa_t: T::ONE / (rho * s.dp_drho),
        alpha_p: s.dp_dt / (rho * s.dp_drho),
        mu_jt: (t * (s.dp_dt / (rho * s.dp_drho)) - T::ONE) / (rho * s.cp),
        kappa_s: T::ONE / (rho * m * s.w * s.w),
        gamma: s.cp / s.cv,
        kappa_isentropic: rho * m * s.w * s.w / s.p,
    };
    if result.to_array().iter().all(|v| v.is_finite()) {
        Ok(result)
    } else {
        Err(Error::NoValue {
            reason: "a derived state property is not finite",
        })
    }
}

impl<T: Float> State<T> {
    /// Puts a set of state properties into a fixed list. Use it to pass results to code that
    /// reads values in order.
    ///
    /// The thirteen fields in fixture order: `p, z, u, h, s, a, g, cv, cp, w,
    /// dp_drho, dp_dt, ln_phi`. Values are copied without checks or arithmetic.
    ///
    /// # How it fits
    ///
    /// Use this after [`crate::state::state`] or [`crate::flash::flash_pt`] when output code
    /// expects positional fields; [`crate::state::StateDerived::to_array`] exports the separate
    /// response set. Background reading:
    /// [array](https://en.wikipedia.org/wiki/Array_(data_structure)).
    ///
    /// # Usage
    ///
    /// Use it to loop over all properties or to compare them by position; for one property,
    /// read the named field. The input is the [`State`] itself, in molar SI units (the field
    /// docs give them), as `f32` or `f64`. A common mistake is to count the output from 1:
    /// index 0 is `p` and index 12 is `ln_phi`.
    ///
    /// # Errors
    ///
    /// This conversion cannot fail and accepts every stored value.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_helmholtz::State;
    /// // made-up values 0, 1, ..., 12, to show the order
    /// let s = State {
    ///     p: 0.0_f64, z: 1.0, u: 2.0, h: 3.0, s: 4.0, a: 5.0, g: 6.0,
    ///     cv: 7.0, cp: 8.0, w: 9.0, dp_drho: 10.0, dp_dt: 11.0, ln_phi: 12.0,
    /// };
    /// let v = s.to_array();
    /// assert_eq!(v, [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0]);
    /// ```
    ///
    /// # See also
    ///
    /// - [`state`]: computes the [`State`] that this method converts.
    /// - [`Derivs::to_array`](crate::Derivs::to_array): the same for the six derivatives of
    ///   a Helmholtz part.
    /// # References
    ///
    /// - Method: `docs/methods/state.md#state-accessors`.
    /// - Status: complete (definition).
    #[must_use]
    pub fn to_array(self) -> [T; 13] {
        [
            self.p,
            self.z,
            self.u,
            self.h,
            self.s,
            self.a,
            self.g,
            self.cv,
            self.cp,
            self.w,
            self.dp_drho,
            self.dp_dt,
            self.ln_phi,
        ]
    }
}

/// Finds pressure and other properties when you know temperature and density. For example, use it
/// to check the pressure of gas in a closed tank. Use it for properties of a uniform phase at
/// specified temperature and density.
///
/// Evaluate the state at temperature `t` (K) and molar density `rho` (mol/m^3).
///
/// Uses the Helmholtz relations in the module doc, including `p = rho R T z` and
/// `ln_phi = alphar + x1 - ln_1p(x1)`. Checks [`Fluid::check`] first, then finite,
/// positive `t` and `rho`, in that order.
///
/// # How it fits
///
/// Use [`crate::density::density_pt`] first when density is unknown, or
/// [`crate::flash::flash_pt`] for a stable state with a phase label. Use
/// [`crate::state::state_derived`] for additional response properties. Background reading:
/// [thermodynamic relations](https://en.wikipedia.org/wiki/Thermodynamic_potential).
///
/// # Usage
///
/// Use it when you know `t` and `rho`. From `(p, T)`, use [`density_pt`](crate::density_pt()) or
/// [`flash_pt`](crate::flash_pt()); for saturation, use [`saturation_t`](crate::saturation_t()).
/// Inputs: `t` in K and molar density `rho` in mol/m^3, both finite and greater than 0.
/// The fixtures cover `T / Tc` 0.5 to 3 and `rho / rho_c` 1e-4 to 2.5, in `f32` and `f64`.
/// Common mistakes: a temperature in °C, or a mass density in kg/m^3 as `rho` (divide it by
/// `molar_mass` first). A two-phase `(t, rho)` is not detected: a metastable point still
/// gives values.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: a bad field of `fluid` (named); `t` or `rho` not finite or
///   not greater than 0; or `delta = rho / rho_red` or `tau = t_red / t` leaves the range
///   of the type (named `delta` or `tau`).
/// - [`Error::NoValue`]: the state is mechanically unstable (`dp/drho <= 0`), `p <= 0` or
///   `w^2 <= 0`; a derivative has no finite value (for example `delta = 1` and `tau = 1`
///   exactly with a non-analytic term); or a property is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::state;
/// use ricemath_helmholtz::{Fluid, Ideal, PowerTerm, Residual};
/// // a made-up fluid (no real fluid)
/// let terms = [PowerTerm { n: 0.05_f64, d: 1, t: 0.0, l: 0, gamma: 0.0 }];
/// let fluid = Fluid {
///     t_red: 300.0, rho_red: 1000.0, r: 8.314, molar_mass: 0.03,
///     t_crit: 300.0, p_crit: 1e6, rho_crit: 1000.0, rho_max: 4000.0,
///     ideal: Ideal { a1: 0.0, a2: 0.0, c: 2.5, power: &[], planck: &[] },
///     residual: Residual { power: &terms, gauss: &[], nonanalytic: &[] },
/// };
/// let s = state(&fluid, 450.0, 100.0).unwrap();
/// assert!(s.cp > s.cv && s.cp - s.cv < 2.0 * fluid.r);
/// assert!(s.to_array().iter().all(|v| v.is_finite()));
/// ```
///
/// # See also
///
/// - [`density_pt`](crate::density_pt()): the inverse in density, `rho` from `(p, T)`.
/// - [`flash_pt`](crate::flash_pt()): from `(p, T)`, also finds the phase.
/// - [`saturation_t`](crate::saturation_t()): the two phases in equilibrium at `T`.
/// - [`alphar`]: only the residual Helmholtz derivatives that this uses.
/// - [`State::to_array`]: the thirteen properties as an array.
/// # References
///
/// - Method: `docs/methods/state.md#state`.
/// - Status: gap, listed in `docs/missing-citations.txt`.
/// - Span (2000), role formula: not read; the locator is missing.
pub fn state<T: Float>(fluid: &Fluid<'_, T>, t: T, rho: T) -> Result<State<T>, Error> {
    fluid.check()?;
    check_positive("t", t)?;
    check_positive("rho", rho)?;
    let delta = rho / fluid.rho_red;
    let tau = fluid.t_red / t;
    let i = alpha0(&fluid.ideal, delta, tau)?;
    let r = alphar(&fluid.residual, delta, tau)?;
    let rt = fluid.r * t;
    let x1 = delta * r.a_d;
    let x2 = delta * delta * r.a_dd;
    let x3 = delta * tau * r.a_dt;
    let dpr = T::ONE + T::TWO * x1 + x2;
    let z = T::ONE + x1;
    if dpr <= T::ZERO || z <= T::ZERO {
        return Err(Error::NoValue {
            reason: "mechanically unstable state or nonpositive pressure",
        });
    }
    let tat = tau * (i.a_t + r.a_t);
    let ctt = tau * tau * (i.a_tt + r.a_tt);
    let y = T::ONE + x1 - x3;
    let w2 = rt / fluid.molar_mass * (dpr - y * y / ctt);
    if w2 <= T::ZERO {
        return Err(Error::NoValue {
            reason: "nonpositive squared speed of sound",
        });
    }
    let ar = i.a + r.a;
    let cv = -fluid.r * ctt;
    let result = State {
        p: rho * rt * z,
        z,
        u: rt * tat,
        h: rt * (z + tat),
        s: fluid.r * (tat - ar),
        a: rt * ar,
        g: rt * (ar + z),
        cv,
        cp: cv + fluid.r * (y * y / dpr),
        w: w2.sqrt(),
        dp_drho: rt * dpr,
        dp_dt: rho * fluid.r * y,
        ln_phi: r.a + x1 - x1.ln_1p(),
    };
    if result.to_array().iter().all(|v| v.is_finite()) {
        Ok(result)
    } else {
        Err(Error::NoValue {
            reason: "a state property is not a finite value of the type",
        })
    }
}

#[rustfmt::skip]
#[path = "generated/state.rs"]
mod forms;
pub use forms::*;
