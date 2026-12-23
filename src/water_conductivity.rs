//! Ordinary-water thermal conductivity, attributed to IAPWS R15-11 (2011).
//!
//! Mass units are used here, unlike the molar EOS API. Mathematical domain:
//! finite T > 0, rho >= 0. Physical validity requires stable fluid states in
//! release section 2.4: above the melting line, up to 1173.15 K at p <= 100 `MPa`,
//! 874 K at 250 `MPa`, 573 K at 687 `MPa`, 403 K at 785 `MPa` and 348 K at
//! 1000 `MPa` (273.16 K minimum below triple-point pressure). The caller checks
//! phase and pressure. The base call omits enhancement; the enhanced call
//! takes the EOS properties and viscosity from the caller.
use crate::dual::{Alt, Dual, Inp, check_inputs, driver, finish, sd_of};
use crate::error::{check_non_negative, check_positive, check_rule};
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError};
use crate::water_viscosity::{chi_xi, correlation_length, transport_result};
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
/// Use [`crate::water_conductivity::water_conductivity_enhanced`] when the required water-model
/// properties are available. [`crate::water_viscosity::water_viscosity`] gives resistance to flow
/// instead. Background reading: [thermal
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
/// This extends [`crate::water_conductivity::water_conductivity`]. Obtain its viscosity input
/// from [`crate::water_viscosity::water_viscosity_enhanced`] when applying the full enhanced
/// model. Background reading: [critical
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

// ---- Uncertain forms: `_u`, `_u_f32` and `_propagate` ------------------------------------
// The slopes are exact (chain rule over the formulas above, in `f64`). Seams: the clamp
// `chi <= 0` (S2, a corner with slope 0 on both sides), the enhancement set to 0 for
// `y < 1.2e-7` (S3) and `rho = 0` (S4). At S3 the full gradient of each side is built.

/// The five measured numbers of [`WaterConductivityCritical`], each with a standard deviation.
#[derive(Clone, Copy, Debug)]
pub struct WaterConductivityCriticalU<T: Float> {
    /// Isobaric specific heat capacity in J/(kg K).
    pub cp: Measured<T>,
    /// Isochoric specific heat capacity in J/(kg K).
    pub cv: Measured<T>,
    /// Dynamic viscosity including enhancement in Pa·s.
    pub viscosity: Measured<T>,
    /// (∂rho/∂p)T in kg·m⁻³·Pa⁻¹ at the input state.
    pub drho_dp: Measured<T>,
    /// (∂rho/∂p)T in kg·m⁻³·Pa⁻¹ at 970.644 K and the same density.
    pub drho_dp_ref: Measured<T>,
}

impl<T: Float> WaterConductivityCriticalU<T> {
    /// Gives the five measured numbers for [`water_conductivity_enhanced_u`], in the order of the
    /// fields of [`WaterConductivityCritical`].
    ///
    /// # Usage
    ///
    /// Pass one [`Measured`] for each field. The range of each field is checked by the call
    /// that uses them, as in the plain call.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_helmholtz::uncertain::Measured;
    /// use ricemath_helmholtz::water_conductivity::WaterConductivityCriticalU;
    /// let m = |v: f64| Measured::new(v, 0.0).unwrap();
    /// let c = WaterConductivityCriticalU::new_u(m(4200.0), m(3800.0), m(2.5e-4), m(1e-6), m(1e-7));
    /// assert_eq!(c.cp.value(), 4200.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`water_conductivity_enhanced_u`] takes this record.
    ///
    /// # How it fits
    ///
    /// It is the uncertain counterpart of the plain record [`WaterConductivityCritical`], which does not change.
    /// Background reading: [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
    pub fn new_u(
        cp: Measured<T>,
        cv: Measured<T>,
        viscosity: Measured<T>,
        drho_dp: Measured<T>,
        drho_dp_ref: Measured<T>,
    ) -> Self {
        Self {
            cp,
            cv,
            viscosity,
            drho_dp,
            drho_dp_ref,
        }
    }
}

/// The base conductivity with the gradient, mirroring [`water_conductivity`].
fn lambda_dual<const N: usize>(t: Dual<N>, rho: Dual<N>) -> Dual<N> {
    let tr = t / 647.096;
    let r = rho / 322.0;
    let inv = Dual::konst(1.0) / tr;
    let mut gas = Dual::konst(0.000_409_626_6);
    for c in [-0.003_454_586, 0.006_770_357, 0.013_230_95, 0.002_443_221] {
        gas = gas * inv + c;
    }
    let mut sum = Dual::konst(0.0);
    for row in L.iter().rev() {
        let mut poly = Dual::konst(0.0);
        for &c in row.iter().rev() {
            poly = poly * (r - 1.0) + c;
        }
        sum = sum * (inv - 1.0) + poly;
    }
    tr.sqrt() * 0.001 / gas * (r * sum).exp()
}

/// The enhancement for a given `y`, mirroring the plain formula.
fn enhancement_dual<const N: usize>(
    t: Dual<N>,
    rho: Dual<N>,
    cp: Dual<N>,
    cv: Dual<N>,
    visc: Dual<N>,
    y: Dual<N>,
) -> Dual<N> {
    let r = rho / 322.0;
    let ratio = cv / cp;
    let one = Dual::konst(1.0);
    let inner = -(one / (one / y + y * y / (r * r * 3.0)));
    let z = Dual::konst(2.0) / (y * core::f64::consts::PI)
        * ((one - ratio) * y.atan() + ratio * y + inner.expm1());
    r * (0.001 * 177.8514) * (cp / 461.51805) * (t / 647.096) / (visc / 1e-6) * z
}

fn water_conductivity_core<T: Float>(
    x: [T; 2],
    u: [T; 2],
    corr: Option<&[[f64; 2]; 2]>,
    strict: bool,
) -> Result<(Uncertain<T>, [f64; 2]), UncertainError> {
    let inp = cond_inputs(["t", "rho"], x, u);
    check_inputs(&inp, corr)?;
    let value = water_conductivity(x[0], x[1])?;
    let l = lambda_dual(Dual::var(0, inp[0].x), Dual::var(1, inp[1].x));
    finish(value, l.d, &inp, corr, strict, None, None)
}

fn cond_inputs<T: Float, const N: usize>(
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
            open_lo: matches!(name, "t" | "cp" | "cv" | "viscosity"),
        }
    })
}

/// The enhancement is set to 0 below this `y` (S3).
const Y_SEAM: f64 = 1.2e-7;

fn water_conductivity_enhanced_core<T: Float>(
    x: [T; 7],
    u: [T; 7],
    corr: Option<&[[f64; 7]; 7]>,
    strict: bool,
) -> Result<(Uncertain<T>, [f64; 7]), UncertainError> {
    let names = [
        "t",
        "rho",
        "cp",
        "cv",
        "viscosity",
        "drho_dp",
        "drho_dp_ref",
    ];
    let inp = cond_inputs(names, x, u);
    check_inputs(&inp, corr)?;
    let critical = WaterConductivityCritical {
        cp: x[2],
        cv: x[3],
        viscosity: x[4],
        drho_dp: x[5],
        drho_dp_ref: x[6],
    };
    let value = water_conductivity_enhanced(x[0], x[1], &critical)?;
    let sd = inp.map(|i| i.u);
    let v = |i: usize| Dual::<7>::var(i, inp[i].x);
    let (t, rho, cp, cv, visc) = (v(0), v(1), v(2), v(3), v(4));
    let (chi, xi) = chi_xi(t, rho, v(5), v(6));
    let y = xi / 0.40;
    let base = lambda_dual(t, rho);
    let mut warn = None;
    let sd_chi = sd_of(&chi.d, &sd, corr);
    if sd_chi > 0.0 && libm::fabs(chi.v) <= 2.0 * sd_chi {
        warn = Some(names[driver(&chi.d, &sd)]);
    }
    let on_base = y.v < Y_SEAM || rho.v == 0.0;
    if y.v <= 0.0 || rho.v == 0.0 {
        return finish(value, base.d, &inp, corr, strict, None, warn);
    }
    let full = base + enhancement_dual(t, rho, cp, cv, visc, y);
    let mut alt = None;
    let sd_y = sd_of(&y.d, &sd, corr);
    if sd_y > 0.0 && libm::fabs(y.v - Y_SEAM) <= 2.0 * sd_y {
        let step = libm::fabs(enhancement_dual(t, rho, cp, cv, visc, Dual::konst(Y_SEAM)).v);
        alt = Some(Alt {
            gradient: if on_base { full.d } else { base.d },
            step,
            input: names[driver(&y.d, &sd)],
        });
    }
    let near = if on_base { base.d } else { full.d };
    finish(value, near, &inp, corr, strict, alt, warn)
}
/// Gives the thermal conductivity in W/(m K) with its standard deviation, from measured inputs (t, rho). The value has
/// the bits of [`water_conductivity`].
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
/// use ricemath_helmholtz::water_conductivity::{water_conductivity, water_conductivity_u};
/// use ricemath_helmholtz::uncertain::Measured;
/// let t = Measured::new(400.0_f64, 0.5).unwrap();
/// let rho = Measured::new(900.0_f64, 2.0).unwrap();
/// let r = water_conductivity_u(t, rho).unwrap();
/// assert_eq!(r.value.to_bits(), water_conductivity(400.0_f64, 900.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`water_conductivity`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`water_conductivity`]. The slopes are exact (chain rule). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
pub fn water_conductivity_u(
    t: Measured<f64>,
    rho: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    water_conductivity_core(
        [t.value(), rho.value()],
        [t.std_dev(), rho.std_dev()],
        None,
        false,
    )
    .map(|(r, _)| r)
}

/// Gives the thermal conductivity in W/(m K) with its standard deviation, from measured inputs (t, rho). The value has
/// the bits of [`water_conductivity`].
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
/// use ricemath_helmholtz::water_conductivity::{water_conductivity, water_conductivity_u_f32};
/// use ricemath_helmholtz::uncertain::Measured;
/// let t = Measured::new(400.0_f32, 0.5).unwrap();
/// let rho = Measured::new(900.0_f32, 2.0).unwrap();
/// let r = water_conductivity_u_f32(t, rho).unwrap();
/// assert_eq!(r.value.to_bits(), water_conductivity(400.0_f32, 900.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`water_conductivity`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`water_conductivity`]. The slopes are exact (chain rule). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
pub fn water_conductivity_u_f32(
    t: Measured<f32>,
    rho: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    water_conductivity_core(
        [t.value(), rho.value()],
        [t.std_dev(), rho.std_dev()],
        None,
        false,
    )
    .map(|(r, _)| r)
}

/// Gives the thermal conductivity in W/(m K) with its standard deviation and the full gradient, from arrays of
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
/// use ricemath_helmholtz::water_conductivity::water_conductivity_propagate;
/// let r = water_conductivity_propagate([400.0, 900.0], [0.5, 2.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0 && r.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// [`water_conductivity`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`water_conductivity`]. The slopes are exact (chain rule). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
pub fn water_conductivity_propagate(
    x: [f64; 2],
    std_dev: [f64; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    let (output, gradient) = water_conductivity_core(x, std_dev, corr, true)?;
    Ok(Propagated { output, gradient })
}

/// Gives the thermal conductivity with critical enhancement in W/(m K) with its standard deviation, from measured inputs (t, rho, cp, cv, viscosity, drho_dp, drho_dp_ref). The value has
/// the bits of [`water_conductivity_enhanced`].
/// Use it when the inputs have an uncertainty.
///
/// # Errors
///
/// `BadStdDev`; `Plain` for the plain input errors; `Unavailable` when a slope is not finite for an input with a standard deviation above 0, or at a jump of the formula.
///
/// # Usage
///
/// Use it for a measured `t`, `rho` and the five numbers of `critical`. The enhancement is set to 0 where `y < 1.2e-7` (S3) and the correlation length is clamped at `chi = 0` (S2); both are corners: the result has a `near_limit` warning when the nominal point is within 2 standard deviations of one.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::water_conductivity::{WaterConductivityCritical, WaterConductivityCriticalU, water_conductivity_enhanced, water_conductivity_enhanced_u};
/// use ricemath_helmholtz::uncertain::Measured;
/// let t = Measured::new(400.0_f64, 0.5).unwrap();
/// let rho = Measured::new(900.0_f64, 2.0).unwrap();
/// let cp = Measured::new(4200.0_f64, 10.0).unwrap();
/// let cv = Measured::new(3800.0_f64, 10.0).unwrap();
/// let viscosity = Measured::new(2.5e-4_f64, 1.0e-6).unwrap();
/// let drho_dp = Measured::new(1.0e-6_f64, 1.0e-8).unwrap();
/// let drho_dp_ref = Measured::new(1.0e-7_f64, 1.0e-9).unwrap();
/// let critical = WaterConductivityCriticalU::new_u(cp, cv, viscosity, drho_dp, drho_dp_ref);
/// let r = water_conductivity_enhanced_u(t, rho, &critical).unwrap();
/// assert_eq!(r.value.to_bits(), water_conductivity_enhanced(400.0_f64, 900.0, &WaterConductivityCritical { cp: 4200.0, cv: 3800.0, viscosity: 2.5e-4, drho_dp: 1.0e-6, drho_dp_ref: 1.0e-7 }).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`water_conductivity_enhanced`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`water_conductivity_enhanced`]. The slopes are exact (chain rule). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
pub fn water_conductivity_enhanced_u(
    t: Measured<f64>,
    rho: Measured<f64>,
    critical: &WaterConductivityCriticalU<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    water_conductivity_enhanced_core(
        [
            t.value(),
            rho.value(),
            critical.cp.value(),
            critical.cv.value(),
            critical.viscosity.value(),
            critical.drho_dp.value(),
            critical.drho_dp_ref.value(),
        ],
        [
            t.std_dev(),
            rho.std_dev(),
            critical.cp.std_dev(),
            critical.cv.std_dev(),
            critical.viscosity.std_dev(),
            critical.drho_dp.std_dev(),
            critical.drho_dp_ref.std_dev(),
        ],
        None,
        false,
    )
    .map(|(r, _)| r)
}

/// Gives the thermal conductivity with critical enhancement in W/(m K) with its standard deviation, from measured inputs (t, rho, cp, cv, viscosity, drho_dp, drho_dp_ref). The value has
/// the bits of [`water_conductivity_enhanced`].
/// It calculates in `f64` and rounds once at the end.
/// Use it when the inputs have an uncertainty.
///
/// # Errors
///
/// `BadStdDev`; `Plain` for the plain input errors; `Unavailable` when a slope is not finite for an input with a standard deviation above 0, or at a jump of the formula.
///
/// # Usage
///
/// Use it for a measured `t`, `rho` and the five numbers of `critical`. The enhancement is set to 0 where `y < 1.2e-7` (S3) and the correlation length is clamped at `chi = 0` (S2); both are corners: the result has a `near_limit` warning when the nominal point is within 2 standard deviations of one.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::water_conductivity::{WaterConductivityCritical, WaterConductivityCriticalU, water_conductivity_enhanced, water_conductivity_enhanced_u_f32};
/// use ricemath_helmholtz::uncertain::Measured;
/// let t = Measured::new(400.0_f32, 0.5).unwrap();
/// let rho = Measured::new(900.0_f32, 2.0).unwrap();
/// let cp = Measured::new(4200.0_f32, 10.0).unwrap();
/// let cv = Measured::new(3800.0_f32, 10.0).unwrap();
/// let viscosity = Measured::new(2.5e-4_f32, 1.0e-6).unwrap();
/// let drho_dp = Measured::new(1.0e-6_f32, 1.0e-8).unwrap();
/// let drho_dp_ref = Measured::new(1.0e-7_f32, 1.0e-9).unwrap();
/// let critical = WaterConductivityCriticalU::new_u(cp, cv, viscosity, drho_dp, drho_dp_ref);
/// let r = water_conductivity_enhanced_u_f32(t, rho, &critical).unwrap();
/// assert_eq!(r.value.to_bits(), water_conductivity_enhanced(400.0_f32, 900.0, &WaterConductivityCritical { cp: 4200.0, cv: 3800.0, viscosity: 2.5e-4, drho_dp: 1.0e-6, drho_dp_ref: 1.0e-7 }).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`water_conductivity_enhanced`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`water_conductivity_enhanced`]. The slopes are exact (chain rule). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
pub fn water_conductivity_enhanced_u_f32(
    t: Measured<f32>,
    rho: Measured<f32>,
    critical: &WaterConductivityCriticalU<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    water_conductivity_enhanced_core(
        [
            t.value(),
            rho.value(),
            critical.cp.value(),
            critical.cv.value(),
            critical.viscosity.value(),
            critical.drho_dp.value(),
            critical.drho_dp_ref.value(),
        ],
        [
            t.std_dev(),
            rho.std_dev(),
            critical.cp.std_dev(),
            critical.cv.std_dev(),
            critical.viscosity.std_dev(),
            critical.drho_dp.std_dev(),
            critical.drho_dp_ref.std_dev(),
        ],
        None,
        false,
    )
    .map(|(r, _)| r)
}

/// Gives the thermal conductivity with critical enhancement in W/(m K) with its standard deviation and the full gradient, from arrays of
/// value and standard deviation of t, rho, cp, cv, viscosity, drho_dp, drho_dp_ref and an optional 7 by 7 correlation table.
/// Use it when the inputs have an uncertainty.
///
/// # Errors
///
/// `BadStdDev`, `BadCorrelation`, `Plain` for the plain input errors, and `Unavailable` when a slope is not finite, also for an exact input.
///
/// # Usage
///
/// Use it for a measured `t`, `rho` and the five numbers of `critical`. The enhancement is set to 0 where `y < 1.2e-7` (S3) and the correlation length is clamped at `chi = 0` (S2); both are corners: the result has a `near_limit` warning when the nominal point is within 2 standard deviations of one.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::water_conductivity::water_conductivity_enhanced_propagate;
/// let r = water_conductivity_enhanced_propagate([400.0, 900.0, 4200.0, 3800.0, 2.5e-4, 1.0e-6, 1.0e-7], [0.5, 2.0, 10.0, 10.0, 1.0e-6, 1.0e-8, 1.0e-9], None).unwrap();
/// assert!(r.output.std_dev > 0.0 && r.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// [`water_conductivity_enhanced`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`water_conductivity_enhanced`]. The slopes are exact (chain rule). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
pub fn water_conductivity_enhanced_propagate(
    x: [f64; 7],
    std_dev: [f64; 7],
    corr: Option<&[[f64; 7]; 7]>,
) -> Result<Propagated<f64, 7>, UncertainError> {
    let (output, gradient) = water_conductivity_enhanced_core(x, std_dev, corr, true)?;
    Ok(Propagated { output, gradient })
}
