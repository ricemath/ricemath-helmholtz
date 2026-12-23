//! Ordinary-water shear viscosity, attributed to IAPWS R12-08 (2008).
//!
//! Unlike the molar EOS API, density here is mass density in kg/m³. The base call
//! omits critical enhancement (release section 2.8); the enhanced call accepts
//! EOS derivatives at the state and at 970.644 K at the same density.
//! Mathematical domain: finite T > 0 and rho >= 0. Physical validity requires
//! stable fluid states within the pressure-dependent limits of release section 2.4:
//! up to 1173.15 K at p <= 300 `MPa`, 873.15 K at 350 `MPa`, 433.15 K at
//! 500 `MPa` and 373.15 K at 1000 `MPa`, above the melting line (273.16 K
//! below triple-point pressure). Pressure and phase validity are caller checks.
use crate::dual::{Alt, Dual, Inp, check_inputs, driver, finish, sd_of};
use crate::error::{check_non_negative, check_positive};
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError};
use crate::{Error, Float};

// IAPWS R12-08, table 2, read: direct. Sparse polynomial coefficients.
const H: [(u32, u32, f64); 21] = [
    (0, 0, 0.520_094),
    (1, 0, 0.085_089_5),
    (2, 0, -1.08374),
    (3, 0, -0.289_555),
    (0, 1, 0.222_531),
    (1, 1, 0.999_115),
    (2, 1, 1.88797),
    (3, 1, 1.26613),
    (5, 1, 0.120_573),
    (0, 2, -0.281_378),
    (1, 2, -0.906_851),
    (2, 2, -0.772_479),
    (3, 2, -0.489_837),
    (4, 2, -0.257_040),
    (0, 3, 0.161_913),
    (1, 3, 0.257_399),
    (0, 4, -0.032_537_2),
    (3, 4, 0.069_845_2),
    (4, 5, 0.008_721_02),
    (3, 6, -0.004_356_73),
    (5, 6, -0.000_593_264),
];

/// Finds how strongly ordinary water resists flow, without the extra effect near its critical
/// point. Use it for the base water flow-resistance calculation.
///
/// Shear viscosity of ordinary water in Pa·s, without critical enhancement.
///
/// Inputs: `t` in K, finite and > 0; `rho` in kg/m³, finite and >= 0.
/// See the module's physical validity limits; rho = 0 gives the dilute-gas limit.
/// IAPWS R12-08 equations (1)-(12), tables 1-2, read: direct.
///
/// # How it fits
///
/// Use [`crate::water_viscosity::water_viscosity_enhanced`] when stable water-model derivatives
/// are available. [`crate::water_conductivity::water_conductivity`] gives the separate
/// heat-transport property. Background reading:
/// [viscosity](https://en.wikipedia.org/wiki/Viscosity).
///
/// # Usage
/// Supply temperature and mass density, then EOS inputs for the enhanced call.
///
/// # See also
/// [`crate::water_conductivity()`]
///
/// # Errors
/// `InvalidInput` for a domain violation; `NoValue` for a nonpositive or nonfinite result.
///
/// # Examples
/// ```
/// let mu = ricemath_helmholtz::water_viscosity(298.15_f64, 998.0)?;
/// assert!(mu > 0.0008 && mu < 0.001);
/// # Ok::<(), ricemath_helmholtz::Error>(())
/// ```
pub fn water_viscosity<T: Float>(t: T, rho: T) -> Result<T, Error> {
    check_positive("t", t)?;
    check_non_negative("rho", rho)?;
    let tr = t / T::from_f64(647.096);
    let r = rho / T::from_f64(322.0);
    let inv = T::ONE / tr;
    let gas = T::from_f64(1.67752)
        + inv
            * (T::from_f64(2.20462)
                + inv * (T::from_f64(0.636_656_4) - inv * T::from_f64(0.241_605)));
    let sum = H.iter().fold(T::ZERO, |s, &(i, j, h)| {
        s + T::from_f64(h) * (inv - T::ONE).powi(i) * (r - T::ONE).powi(j)
    });
    transport_result(T::from_f64(1e-4) * tr.sqrt() / gas * (r * sum).exp())
}

/// Finds how strongly ordinary water resists flow, including the extra effect near its critical
/// point. Use it near the critical point when the required water-model inputs are available.
///
/// Shear viscosity in Pa·s including the IAPWS critical enhancement.
///
/// `t` (K) and `rho` (kg/m³) have the base call's domain and physical validity.
/// `drho_dp` and `drho_dp_ref` are finite nonnegative (∂rho/∂p)T in
/// kg·m⁻³·Pa⁻¹, respectively at `t` and at 970.644 K at the same density.
/// Use an EOS for stable ordinary water; no EOS coefficients are supplied here.
/// IAPWS R12-08 equations (14)-(21a), table 3, read: direct.
///
/// # How it fits
///
/// This extends [`crate::water_viscosity::water_viscosity`]. Its enhanced viscosity can supply
/// the viscosity input of [`crate::water_conductivity::water_conductivity_enhanced`]. Background
/// reading: [correlation length](https://en.wikipedia.org/wiki/Correlation_length).
///
/// # Usage
/// Supply temperature and mass density, then EOS inputs for the enhanced call.
///
/// # See also
/// [`crate::water_conductivity()`]
///
/// # Errors
/// `InvalidInput` for invalid arguments, in signature order; `NoValue` for a
/// nonfinite correlation length or a nonpositive or nonfinite result.
///
/// # Examples
/// ```
/// // Illustrative caller-supplied derivatives, not a water EOS calculation.
/// let mu = ricemath_helmholtz::water_viscosity_enhanced(
///     647.35_f64, 322.0, 0.001, 0.00001)?;
/// assert!(mu > 0.0);
/// # Ok::<(), ricemath_helmholtz::Error>(())
/// ```
pub fn water_viscosity_enhanced<T: Float>(
    t: T,
    rho: T,
    drho_dp: T,
    drho_dp_ref: T,
) -> Result<T, Error> {
    check_positive("t", t)?;
    check_non_negative("rho", rho)?;
    check_non_negative("drho_dp", drho_dp)?;
    check_non_negative("drho_dp_ref", drho_dp_ref)?;
    let xi = correlation_length(t, rho, drho_dp, drho_dp_ref)?;
    let y = viscosity_y(xi);
    transport_result(water_viscosity(t, rho)? * T::from_f64(libm::exp(0.068 * y)))
}

/// Correlation length in nm, R12-08 (20)-(21a), table 3; also R15-11 (22)-(24).
pub(crate) fn correlation_length<T: Float>(
    t: T,
    rho: T,
    derivative: T,
    reference: T,
) -> Result<f64, Error> {
    let chi = rho.to_f64() / 322.0
        * (22.064e6 / 322.0)
        * (derivative.to_f64() - reference.to_f64() * 970.644 / t.to_f64());
    if !chi.is_finite() {
        return Err(Error::NoValue {
            reason: "nonfinite susceptibility difference",
        });
    }
    let xi = if chi <= 0.0 {
        0.0
    } else {
        0.13 * libm::pow(chi / 0.06, 0.630 / 1.239)
    };
    if xi.is_finite() {
        Ok(xi)
    } else {
        Err(Error::NoValue {
            reason: "nonfinite correlation length",
        })
    }
}

/// R12-08 equations (15)-(19), table 3, read: direct. Work in f64 to
/// avoid cancellation in the long-correlation expression for f32 callers.
fn viscosity_y(xi: f64) -> f64 {
    let a = xi / 1.9;
    let b = xi / 1.1;
    if xi <= 0.381_701_641_6 {
        return a * libm::pow(b, 5.0) / 5.0 * (1.0 - a + a * a - 765.0 / 504.0 * b * b);
    }
    // psi = atan(b) is identical to acos(1/sqrt(1+b²)) without cancellation.
    let psi = libm::atan(b);
    let s = b / libm::sqrt(1.0 + b * b);
    let cos = 1.0 / libm::sqrt(1.0 + b * b);
    let w = libm::sqrt(libm::fabs((a - 1.0) / (a + 1.0))) * b / (libm::sqrt(1.0 + b * b) + 1.0);
    let l = if a > 1.0 {
        libm::log1p(w) - libm::log1p(-w)
    } else {
        2.0 * libm::atan(w)
    };
    (3.0 * s - 4.0 * s * s * s) / 12.0 - (2.0 * s * cos) / (4.0 * a)
        + (1.0 - 1.25 * a * a) * s / (a * a)
        - ((1.0 - 1.5 * a * a) * psi - libm::pow(libm::fabs(a * a - 1.0), 1.5) * l) / (a * a * a)
}

/// Shared positive finite transport-result check.
pub(crate) fn transport_result<T: Float>(value: T) -> Result<T, Error> {
    if value.is_finite() && value > T::ZERO {
        Ok(value)
    } else {
        Err(Error::NoValue {
            reason: "nonpositive or nonfinite transport property",
        })
    }
}

// ---- Uncertain forms: `_u`, `_u_f32` and `_propagate` ------------------------------------
// The slopes are exact (chain rule over the formulas above, in `f64`). Seams: the clamp
// `chi <= 0` (S2, slope 0 on both sides, a corner) and the change of `y(xi)` at
// `xi = 0.3817016416 nm` (S1, a corner). At S1 the full gradient of each side is built.

/// The viscosity with the gradient, mirroring [`water_viscosity`].
fn mu_dual<const N: usize>(t: Dual<N>, rho: Dual<N>) -> Dual<N> {
    let one = Dual::konst(1.0);
    let tr = t / 647.096;
    let r = rho / 322.0;
    let inv = one / tr;
    let g3 = Dual::konst(0.636_656_4) - inv * 0.241_605;
    let g2 = Dual::konst(2.20462) + inv * g3;
    let gas = Dual::konst(1.67752) + inv * g2;
    let mut sum = Dual::konst(0.0);
    for &(i, j, h) in &H {
        sum = sum + (inv - 1.0).powi(i) * (r - 1.0).powi(j) * h;
    }
    tr.sqrt() / gas * (r * sum).exp() * 1e-4
}

/// The susceptibility difference and the correlation length with their gradients.
pub(crate) fn chi_xi<const N: usize>(
    t: Dual<N>,
    rho: Dual<N>,
    dp: Dual<N>,
    rf: Dual<N>,
) -> (Dual<N>, Dual<N>) {
    let chi = rho / 322.0 * (22.064e6 / 322.0) * (dp - rf * 970.644 / t);
    let xi = if chi.v <= 0.0 {
        Dual::konst(0.0)
    } else {
        (chi / 0.06).powf(0.630 / 1.239) * 0.13
    };
    (chi, xi)
}

/// The change of the formula of `y(xi)`, in nm.
const XI_SEAM: f64 = 0.381_701_641_6;

fn y_series<const N: usize>(xi: Dual<N>) -> Dual<N> {
    let a = xi / 1.9;
    let b = xi / 1.1;
    a * b.powi(5) / 5.0 * (Dual::konst(1.0) - a + a * a - b * b * (765.0 / 504.0))
}

fn y_closed<const N: usize>(xi: Dual<N>) -> Dual<N> {
    let one = Dual::konst(1.0);
    let a = xi / 1.9;
    let b = xi / 1.1;
    let psi = b.atan();
    let root = (b * b + 1.0).sqrt();
    let s = b / root;
    let cos = one / root;
    let w = ((a - 1.0) / (a + 1.0)).abs().sqrt() * b / (root + 1.0);
    let l = if a.v > 1.0 {
        w.log1p() - (-w).log1p()
    } else {
        w.atan() * 2.0
    };
    (s * 3.0 - s * s * s * 4.0) / 12.0 - (s * cos * 2.0) / (a * 4.0)
        + (one - a * a * 1.25) * s / (a * a)
        - ((one - a * a * 1.5) * psi - (a * a - 1.0).abs().powf(1.5) * l) / (a * a * a)
}

fn visc_inputs<T: Float, const N: usize>(
    names: [&'static str; N],
    x: [T; N],
    u: [T; N],
) -> [Inp; N] {
    let mut k = 0;
    names.map(|name| {
        let i = k;
        k += 1;
        Inp {
            name,
            x: x[i].to_f64(),
            u: u[i].to_f64(),
            lo: 0.0,
            hi: f64::INFINITY,
            open_lo: name == "t",
        }
    })
}

fn water_viscosity_core<T: Float>(
    x: [T; 2],
    u: [T; 2],
    corr: Option<&[[f64; 2]; 2]>,
    strict: bool,
) -> Result<(Uncertain<T>, [f64; 2]), UncertainError> {
    let inp = visc_inputs(["t", "rho"], x, u);
    check_inputs(&inp, corr)?;
    let value = water_viscosity(x[0], x[1])?;
    let mu = mu_dual(Dual::var(0, inp[0].x), Dual::var(1, inp[1].x));
    finish(value, mu.d, &inp, corr, strict, None, None)
}

fn water_viscosity_enhanced_core<T: Float>(
    x: [T; 4],
    u: [T; 4],
    corr: Option<&[[f64; 4]; 4]>,
    strict: bool,
) -> Result<(Uncertain<T>, [f64; 4]), UncertainError> {
    let names = ["t", "rho", "drho_dp", "drho_dp_ref"];
    let inp = visc_inputs(names, x, u);
    check_inputs(&inp, corr)?;
    let value = water_viscosity_enhanced(x[0], x[1], x[2], x[3])?;
    let sd = inp.map(|i| i.u);
    let t = Dual::<4>::var(0, inp[0].x);
    let rho = Dual::<4>::var(1, inp[1].x);
    let dp = Dual::<4>::var(2, inp[2].x);
    let rf = Dual::<4>::var(3, inp[3].x);
    let mu0 = mu_dual(t, rho);
    let (chi, xi) = chi_xi(t, rho, dp, rf);
    let with = |y: Dual<4>| mu0 * (y * 0.068).exp();
    let (near, other) = if xi.v <= XI_SEAM {
        (with(y_series(xi)), with(y_closed(xi)))
    } else {
        (with(y_closed(xi)), with(y_series(xi)))
    };
    let mut alt = None;
    let sd_xi = sd_of(&xi.d, &sd, corr);
    if sd_xi > 0.0 && (xi.v - XI_SEAM).abs() <= 2.0 * sd_xi {
        let seam = Dual::<4>::konst(XI_SEAM);
        let step = mu0.v
            * libm::fabs(libm::exp(0.068 * y_series(seam).v) - libm::exp(0.068 * y_closed(seam).v));
        alt = Some(Alt {
            gradient: other.d,
            step,
            input: names[driver(&xi.d, &sd)],
        });
    }
    let mut warn = None;
    let sd_chi = sd_of(&chi.d, &sd, corr);
    if sd_chi > 0.0 && libm::fabs(chi.v) <= 2.0 * sd_chi {
        warn = Some(names[driver(&chi.d, &sd)]);
    }
    finish(value, near.d, &inp, corr, strict, alt, warn)
}
/// Gives the dynamic viscosity in Pa s with its standard deviation, from measured inputs (t, rho). The value has
/// the bits of [`water_viscosity`].
/// Use it when the inputs have an uncertainty.
///
/// # Errors
///
/// `BadStdDev`; `Plain` for the plain input errors; `Unavailable` when a slope is not finite for an input with a standard deviation above 0, or at a jump of the formula.
///
/// # Usage
///
/// Use it for a measured `t` and `rho`. A warning `near_limit` names the input when its value plus or minus 2 standard deviations leaves `t > 0` or `rho >= 0`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::water_viscosity::{water_viscosity, water_viscosity_u};
/// use ricemath_helmholtz::uncertain::Measured;
/// let t = Measured::new(400.0_f64, 0.5).unwrap();
/// let rho = Measured::new(900.0_f64, 2.0).unwrap();
/// let r = water_viscosity_u(t, rho).unwrap();
/// assert_eq!(r.value.to_bits(), water_viscosity(400.0_f64, 900.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`water_viscosity`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`water_viscosity`]. The slopes are exact (chain rule). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
pub fn water_viscosity_u(
    t: Measured<f64>,
    rho: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    water_viscosity_core(
        [t.value(), rho.value()],
        [t.std_dev(), rho.std_dev()],
        None,
        false,
    )
    .map(|(r, _)| r)
}

/// Gives the dynamic viscosity in Pa s with its standard deviation, from measured inputs (t, rho). The value has
/// the bits of [`water_viscosity`].
/// It calculates in `f64` and rounds once at the end.
/// Use it when the inputs have an uncertainty.
///
/// # Errors
///
/// `BadStdDev`; `Plain` for the plain input errors; `Unavailable` when a slope is not finite for an input with a standard deviation above 0, or at a jump of the formula.
///
/// # Usage
///
/// Use it for a measured `t` and `rho`. A warning `near_limit` names the input when its value plus or minus 2 standard deviations leaves `t > 0` or `rho >= 0`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::water_viscosity::{water_viscosity, water_viscosity_u_f32};
/// use ricemath_helmholtz::uncertain::Measured;
/// let t = Measured::new(400.0_f32, 0.5).unwrap();
/// let rho = Measured::new(900.0_f32, 2.0).unwrap();
/// let r = water_viscosity_u_f32(t, rho).unwrap();
/// assert_eq!(r.value.to_bits(), water_viscosity(400.0_f32, 900.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`water_viscosity`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`water_viscosity`]. The slopes are exact (chain rule). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
pub fn water_viscosity_u_f32(
    t: Measured<f32>,
    rho: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    water_viscosity_core(
        [t.value(), rho.value()],
        [t.std_dev(), rho.std_dev()],
        None,
        false,
    )
    .map(|(r, _)| r)
}

/// Gives the dynamic viscosity in Pa s with its standard deviation and the full gradient, from arrays of
/// value and standard deviation of t, rho and an optional 2 by 2 correlation table.
/// Use it when the inputs have an uncertainty.
///
/// # Errors
///
/// `BadStdDev`, `BadCorrelation`, `Plain` for the plain input errors, and `Unavailable` when a slope is not finite, also for an exact input.
///
/// # Usage
///
/// Use it for a measured `t` and `rho`. A warning `near_limit` names the input when its value plus or minus 2 standard deviations leaves `t > 0` or `rho >= 0`.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::water_viscosity::water_viscosity_propagate;
/// let r = water_viscosity_propagate([400.0, 900.0], [0.5, 2.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0 && r.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// [`water_viscosity`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`water_viscosity`]. The slopes are exact (chain rule). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
pub fn water_viscosity_propagate(
    x: [f64; 2],
    std_dev: [f64; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    let (output, gradient) = water_viscosity_core(x, std_dev, corr, true)?;
    Ok(Propagated { output, gradient })
}

/// Gives the dynamic viscosity with critical enhancement in Pa s with its standard deviation, from measured inputs (t, rho, drho_dp, drho_dp_ref). The value has
/// the bits of [`water_viscosity_enhanced`].
/// Use it when the inputs have an uncertainty.
///
/// # Errors
///
/// `BadStdDev`; `Plain` for the plain input errors; `Unavailable` when a slope is not finite for an input with a standard deviation above 0, or at a jump of the formula.
///
/// # Usage
///
/// Use it for measured `t`, `rho`, `drho_dp` and `drho_dp_ref`. The correlation length is clamped at `chi = 0` (slope 0 on both sides) and the formula of `y` changes at `xi = 0.3817016416 nm`; both are corners: the result has a `near_limit` warning when the nominal point is within 2 standard deviations of one.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::water_viscosity::{water_viscosity_enhanced, water_viscosity_enhanced_u};
/// use ricemath_helmholtz::uncertain::Measured;
/// let t = Measured::new(400.0_f64, 0.5).unwrap();
/// let rho = Measured::new(900.0_f64, 2.0).unwrap();
/// let drho_dp = Measured::new(1.0e-6_f64, 1.0e-8).unwrap();
/// let drho_dp_ref = Measured::new(1.0e-7_f64, 1.0e-9).unwrap();
/// let r = water_viscosity_enhanced_u(t, rho, drho_dp, drho_dp_ref).unwrap();
/// assert_eq!(r.value.to_bits(), water_viscosity_enhanced(400.0_f64, 900.0, 1.0e-6, 1.0e-7).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`water_viscosity_enhanced`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`water_viscosity_enhanced`]. The slopes are exact (chain rule). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
pub fn water_viscosity_enhanced_u(
    t: Measured<f64>,
    rho: Measured<f64>,
    drho_dp: Measured<f64>,
    drho_dp_ref: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    water_viscosity_enhanced_core(
        [t.value(), rho.value(), drho_dp.value(), drho_dp_ref.value()],
        [
            t.std_dev(),
            rho.std_dev(),
            drho_dp.std_dev(),
            drho_dp_ref.std_dev(),
        ],
        None,
        false,
    )
    .map(|(r, _)| r)
}

/// Gives the dynamic viscosity with critical enhancement in Pa s with its standard deviation, from measured inputs (t, rho, drho_dp, drho_dp_ref). The value has
/// the bits of [`water_viscosity_enhanced`].
/// It calculates in `f64` and rounds once at the end.
/// Use it when the inputs have an uncertainty.
///
/// # Errors
///
/// `BadStdDev`; `Plain` for the plain input errors; `Unavailable` when a slope is not finite for an input with a standard deviation above 0, or at a jump of the formula.
///
/// # Usage
///
/// Use it for measured `t`, `rho`, `drho_dp` and `drho_dp_ref`. The correlation length is clamped at `chi = 0` (slope 0 on both sides) and the formula of `y` changes at `xi = 0.3817016416 nm`; both are corners: the result has a `near_limit` warning when the nominal point is within 2 standard deviations of one.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::water_viscosity::{water_viscosity_enhanced, water_viscosity_enhanced_u_f32};
/// use ricemath_helmholtz::uncertain::Measured;
/// let t = Measured::new(400.0_f32, 0.5).unwrap();
/// let rho = Measured::new(900.0_f32, 2.0).unwrap();
/// let drho_dp = Measured::new(1.0e-6_f32, 1.0e-8).unwrap();
/// let drho_dp_ref = Measured::new(1.0e-7_f32, 1.0e-9).unwrap();
/// let r = water_viscosity_enhanced_u_f32(t, rho, drho_dp, drho_dp_ref).unwrap();
/// assert_eq!(r.value.to_bits(), water_viscosity_enhanced(400.0_f32, 900.0, 1.0e-6, 1.0e-7).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`water_viscosity_enhanced`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`water_viscosity_enhanced`]. The slopes are exact (chain rule). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
pub fn water_viscosity_enhanced_u_f32(
    t: Measured<f32>,
    rho: Measured<f32>,
    drho_dp: Measured<f32>,
    drho_dp_ref: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    water_viscosity_enhanced_core(
        [t.value(), rho.value(), drho_dp.value(), drho_dp_ref.value()],
        [
            t.std_dev(),
            rho.std_dev(),
            drho_dp.std_dev(),
            drho_dp_ref.std_dev(),
        ],
        None,
        false,
    )
    .map(|(r, _)| r)
}

/// Gives the dynamic viscosity with critical enhancement in Pa s with its standard deviation and the full gradient, from arrays of
/// value and standard deviation of t, rho, drho_dp, drho_dp_ref and an optional 4 by 4 correlation table.
/// Use it when the inputs have an uncertainty.
///
/// # Errors
///
/// `BadStdDev`, `BadCorrelation`, `Plain` for the plain input errors, and `Unavailable` when a slope is not finite, also for an exact input.
///
/// # Usage
///
/// Use it for measured `t`, `rho`, `drho_dp` and `drho_dp_ref`. The correlation length is clamped at `chi = 0` (slope 0 on both sides) and the formula of `y` changes at `xi = 0.3817016416 nm`; both are corners: the result has a `near_limit` warning when the nominal point is within 2 standard deviations of one.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::water_viscosity::water_viscosity_enhanced_propagate;
/// let r = water_viscosity_enhanced_propagate([400.0, 900.0, 1.0e-6, 1.0e-7], [0.5, 2.0, 1.0e-8, 1.0e-9], None).unwrap();
/// assert!(r.output.std_dev > 0.0 && r.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// [`water_viscosity_enhanced`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`water_viscosity_enhanced`]. The slopes are exact (chain rule). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
pub fn water_viscosity_enhanced_propagate(
    x: [f64; 4],
    std_dev: [f64; 4],
    corr: Option<&[[f64; 4]; 4]>,
) -> Result<Propagated<f64, 4>, UncertainError> {
    let (output, gradient) = water_viscosity_enhanced_core(x, std_dev, corr, true)?;
    Ok(Propagated { output, gradient })
}
