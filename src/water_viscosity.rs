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
use crate::error::{check_non_negative, check_positive};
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
/// Use [`water_viscosity_enhanced`](crate::water_viscosity::water_viscosity_enhanced) when stable
/// water-model derivatives are available.
/// [`water_conductivity`](crate::water_conductivity::water_conductivity) gives the separate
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
/// This extends [`water_viscosity`](crate::water_viscosity::water_viscosity). Its enhanced
/// viscosity can supply the viscosity input of
/// [`water_conductivity_enhanced`](crate::water_conductivity::water_conductivity_enhanced).
/// Background reading: [correlation length](https://en.wikipedia.org/wiki/Correlation_length).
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
