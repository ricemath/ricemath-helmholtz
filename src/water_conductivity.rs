//! Ordinary-water thermal conductivity, attributed to IAPWS R15-11 (2011).
//!
//! Mass units are used here, unlike the molar EOS API. Mathematical domain:
//! finite T > 0, rho >= 0. Physical validity requires stable fluid states in
//! release section 2.4: above the melting line, up to 1173.15 K at p <= 100 `MPa`,
//! 874 K at 250 `MPa`, 573 K at 687 `MPa`, 403 K at 785 `MPa` and 348 K at
//! 1000 `MPa` (273.16 K minimum below triple-point pressure). The caller checks
//! phase and pressure. The base call omits enhancement; the enhanced call
//! takes the EOS properties and viscosity from the caller.
use crate::error::{check_non_negative, check_positive, check_rule};
use crate::water_viscosity::{correlation_length, transport_result};
use crate::{Error, Float};

// IAPWS R15-11 table 2, read: direct. Rows are powers of (1/Tr - 1).
const L: [[f64; 6]; 5] = [
    [
        1.603_973_57,
        -0.646_013_523,
        0.111_443_906,
        0.102_997_357,
        -0.050_412_363_4,
        0.006_098_592_58,
    ],
    [
        2.337_718_42,
        -2.788_437_78,
        1.536_161_67,
        -0.463_045_512,
        0.083_282_701_9,
        -0.007_192_012_45,
    ],
    [
        2.196_505_29,
        -4.545_807_85,
        3.557_772_44,
        -1.409_449_78,
        0.275_418_278,
        -0.020_593_881_6,
    ],
    [
        -1.210_513_78,
        1.608_129_89,
        -0.621_178_141,
        0.071_637_322_4,
        0.0,
        0.0,
    ],
    [
        -2.720_337_0,
        4.575_863_31,
        -3.183_692_45,
        1.116_834_8,
        -0.192_683_05,
        0.012_913_842,
    ],
];

/// Caller-supplied inputs for the scientific critical enhancement.
/// All fields must be finite; cp >= cv > 0, viscosity > 0, derivatives >= 0.
#[derive(Clone, Copy, Debug)]
pub struct WaterConductivityCritical<T> {
    /// Isobaric specific heat capacity in J/(kg K).
    pub cp: T,
    /// Isochoric specific heat capacity in J/(kg K).
    pub cv: T,
    /// Dynamic viscosity including enhancement in Pa·s.
    pub viscosity: T,
    /// (∂rho/∂p)T in kg·m⁻³·Pa⁻¹ at the input state.
    pub drho_dp: T,
    /// (∂rho/∂p)T in kg·m⁻³·Pa⁻¹ at 970.644 K and the same density.
    pub drho_dp_ref: T,
}

/// Finds how well ordinary water conducts heat, without the extra effect near its critical point.
/// Use it for the base water heat-transport calculation.
///
/// Thermal conductivity of ordinary water in W/(m K), without critical enhancement.
///
/// `t` is finite and > 0 in K; `rho` is finite and >= 0 in kg/m³.
/// See the module's physical range. Zero density gives the dilute-gas limit.
/// IAPWS R15-11 equations (1)-(17), tables 1-2, read: direct.
///
/// # How it fits
///
/// Use [`water_conductivity_enhanced`](crate::water_conductivity::water_conductivity_enhanced)
/// when the required water-model properties are available.
/// [`water_viscosity`](crate::water_viscosity::water_viscosity) gives resistance to flow instead.
/// Background reading: [thermal
/// conductivity](https://en.wikipedia.org/wiki/Thermal_conductivity).
///
/// # Usage
/// Supply temperature and mass density, then EOS inputs for the enhanced call.
///
/// # See also
/// [`crate::water_viscosity()`]
///
/// # Errors
/// `InvalidInput` for a domain violation; `NoValue` for a nonpositive or nonfinite result.
///
/// # Examples
/// ```
/// let lambda = ricemath_helmholtz::water_conductivity(298.15_f64, 998.0)?;
/// assert!(lambda > 0.60 && lambda < 0.62);
/// # Ok::<(), ricemath_helmholtz::Error>(())
/// ```
pub fn water_conductivity<T: Float>(t: T, rho: T) -> Result<T, Error> {
    check_positive("t", t)?;
    check_non_negative("rho", rho)?;
    let tr = t / T::from_f64(647.096);
    let r = rho / T::from_f64(322.0);
    let inv = T::ONE / tr;
    let gas = T::from_f64(0.002_443_221)
        + inv
            * (T::from_f64(0.013_230_95)
                + inv
                    * (T::from_f64(0.006_770_357)
                        + inv
                            * (T::from_f64(-0.003_454_586) + inv * T::from_f64(0.000_409_626_6))));
    let mut sum = T::ZERO;
    for row in L.iter().rev() {
        let poly = row
            .iter()
            .rev()
            .fold(T::ZERO, |p, &c| p * (r - T::ONE) + T::from_f64(c));
        sum = sum * (inv - T::ONE) + poly;
    }
    transport_result(T::from_f64(0.001) * tr.sqrt() / gas * (r * sum).exp())
}

/// Finds how well ordinary water conducts heat, including the extra effect near its critical
/// point. Use it near the critical point when the required water-model inputs are available.
///
/// Thermal conductivity in W/(m K), including critical enhancement.
///
/// `t` (K) and `rho` (kg/m³) have the base call's domain and physical range.
/// `critical` supplies mass-specific EOS properties (see its field units).
/// Validation order is t, rho, cp, cv, viscosity, `drho_dp`, `drho_dp_ref`.
/// IAPWS R15-11 equations (18)-(24), table 3, read: direct.
///
/// # How it fits
///
/// This extends [`water_conductivity`](crate::water_conductivity::water_conductivity). Obtain its
/// viscosity input from
/// [`water_viscosity_enhanced`](crate::water_viscosity::water_viscosity_enhanced) when applying
/// the full enhanced model. Background reading: [critical
/// enhancement](https://en.wikipedia.org/wiki/Critical_phenomena).
///
/// # Usage
/// Supply temperature and mass density, then EOS inputs for the enhanced call.
///
/// # See also
/// [`crate::water_viscosity()`]
///
/// # Errors
/// `InvalidInput` for a domain violation (including cp < cv); `NoValue` for
/// a nonfinite correlation length or a nonpositive or nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_helmholtz::{WaterConductivityCritical, water_conductivity_enhanced};
/// // Illustrative inputs; obtain actual values from a water EOS and viscosity call.
/// let critical = WaterConductivityCritical { cp: 4200.0_f64, cv: 4000.0,
///     viscosity: 0.001, drho_dp: 0.000_001, drho_dp_ref: 0.000_001 };
/// let lambda = water_conductivity_enhanced(298.15, 998.0, &critical)?;
/// assert!(lambda > 0.0);
/// # Ok::<(), ricemath_helmholtz::Error>(())
/// ```
pub fn water_conductivity_enhanced<T: Float>(
    t: T,
    rho: T,
    critical: &WaterConductivityCritical<T>,
) -> Result<T, Error> {
    check_positive("t", t)?;
    check_non_negative("rho", rho)?;
    check_positive("cp", critical.cp)?;
    check_positive("cv", critical.cv)?;
    check_rule("cv", critical.cv <= critical.cp, "must not exceed cp")?;
    check_positive("viscosity", critical.viscosity)?;
    check_non_negative("drho_dp", critical.drho_dp)?;
    check_non_negative("drho_dp_ref", critical.drho_dp_ref)?;
    let xi = correlation_length(t, rho, critical.drho_dp, critical.drho_dp_ref)?;
    let y = xi / 0.40;
    let base = water_conductivity(t, rho)?;
    // R15-11 (21): explicitly suppress cancellation for tiny y; rho=0 has xi=0.
    if y < 1.2e-7 || rho == T::ZERO {
        return Ok(base);
    }
    let r = rho.to_f64() / 322.0;
    let ratio = critical.cv.to_f64() / critical.cp.to_f64();
    let z = 2.0 / (core::f64::consts::PI * y)
        * ((1.0 - ratio) * libm::atan(y)
            + ratio * y
            + libm::expm1(-1.0 / (1.0 / y + y * y / (3.0 * r * r))));
    let enhancement =
        0.001 * 177.8514 * r * (critical.cp.to_f64() / 461.51805) * (t.to_f64() / 647.096)
            / (critical.viscosity.to_f64() / 1e-6)
            * z;
    transport_result(base + T::from_f64(enhancement))
}
