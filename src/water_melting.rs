//! Melting pressure of ice Ih, III, V, VI and VII and sublimation pressure of ice Ih for
//! ordinary water, as functions of temperature.
//!
//! Status: implemented. Source: IAPWS R14-08(2011), "Revised Release on the Pressure along the
//! Melting and Sublimation Curves of Ordinary Water Substance"
//! (IAPWS R14-08; link and SHA-256 in `PROVENANCE.md`). Temperatures `t` are in K (ITS-90); pressures
//! are in Pa. The equations are Eq. (1) to (6) of the release, read directly. The ice form is
//! an input, because a temperature at the end of a range belongs to two forms (251.165 K,
//! 256.164 K, 273.31 K and 355 K).
//!
//! ```text
//! pub enum IceForm { Ih, III, V, VI, VII }
//! pub fn melting_pressure<T: Float>(ice: IceForm, t: T) -> Result<T, Error>
//! pub fn melting_range<T: Float>(ice: IceForm) -> (T, T)
//! pub fn sublimation_pressure<T: Float>(t: T) -> Result<T, Error>
//! ```

use crate::dual::{Dual, Inp, check_inputs, finish};
use crate::error::{Error, check_rule};
use crate::float::Float;
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError};

/// The solid phase of ordinary water on a melting curve.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IceForm {
    /// Ice Ih, 251.165 K to 273.16 K, Eq. (1).
    Ih,
    /// Ice III, 251.165 K to 256.164 K, Eq. (2).
    III,
    /// Ice V, 256.164 K to 273.31 K, Eq. (3).
    V,
    /// Ice VI, 273.31 K to 355 K, Eq. (4).
    VI,
    /// Ice VII, 355 K to 715 K, Eq. (5).
    VII,
}

/// Triple point temperature of the reducing state of Eq. (1) and (6), K.
const T_TRIPLE: f64 = 273.16;
/// Triple point pressure of the reducing state of Eq. (1) and (6), Pa.
const P_TRIPLE: f64 = 611.657;

/// Gives the lowest and highest temperature for which the melting curve of an ice form is valid.
/// Use it to check a temperature before calculating melting pressure.
///
/// The temperature range (K) of the melting curve of `ice`, ends included.
///
/// # How it fits
///
/// Use these limits before [`crate::water_melting::melting_pressure`].
/// [`crate::water_melting::sublimation_pressure`] has its own fixed temperature interval.
/// Background reading: [interval](https://en.wikipedia.org/wiki/Interval_(mathematics)).
///
/// # Usage
///
/// Call it with the ice form. The result is `(lowest, highest)` temperature in K, from
/// Section 3 of IAPWS R14-08(2011). The highest value for ice VII is the highest
/// temperature with measurements, not the end of the curve.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::water_melting::{IceForm, melting_range};
/// let (lo, hi) = melting_range::<f64>(IceForm::Ih);
/// assert_eq!((lo, hi), (251.165, 273.16));
/// ```
///
/// # See also
///
/// [`melting_pressure`] uses this range for its input check.
#[must_use]
pub fn melting_range<T: Float>(ice: IceForm) -> (T, T) {
    let (lo, hi) = match ice {
        IceForm::Ih => (251.165, T_TRIPLE),
        IceForm::III => (251.165, 256.164),
        IceForm::V => (256.164, 273.31),
        IceForm::VI => (273.31, 355.0),
        IceForm::VII => (355.0, 715.0),
    };
    (T::from_f64(lo), T::from_f64(hi))
}

/// Finds the pressure at which ordinary water ice melts at a given temperature. Use it to find
/// the ice-liquid boundary for a selected ice form.
///
/// Melting pressure (Pa) of `ice` at temperature `t` (K).
///
/// # How it fits
///
/// Call [`crate::water_melting::melting_range`] to obtain the permitted temperatures first.
/// [`crate::water_melting::sublimation_pressure`] gives the ice-to-vapor boundary instead.
/// Background reading: [melting](https://en.wikipedia.org/wiki/Melting).
///
/// # Usage
///
/// `t` must be finite and inside [`melting_range`] of `ice`, ends included. With
/// `theta = t / T*` and `pi = p / p*` the equations are: Ih, `pi = 1 + sum a_i (1 - theta^b_i)`
/// (Eq. 1, `T* = 273.16 K`, `p* = 611.657 Pa`); III, `pi = 1 - 0.299948 (1 - theta^60)`
/// (`251.165 K`, `208.566 MPa`); V, `pi = 1 - 1.18721 (1 - theta^8)` (`256.164 K`, `350.1 MPa`);
/// VI, `pi = 1 - 1.07476 (1 - theta^4.6)` (`273.31 K`, `632.4 MPa`); VII,
/// `ln pi = 1.73683 (1 - 1/theta) - 0.0544606 (1 - theta^5) + 8.06106e-8 (1 - theta^22)`
/// (`355 K`, `2216 MPa`). The uncertainty is 2 % for Ih, 3 % for III, V and VI, 7 % for VII.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `t` when `t` is NaN, infinite or outside the range;
/// [`Error::NoValue`] when the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::water_melting::{IceForm, melting_pressure};
/// let p = melting_pressure::<f64>(IceForm::Ih, 260.0).unwrap();
/// assert!((p - 138.268e6).abs() < 1e3);
/// ```
///
/// # See also
///
/// [`sublimation_pressure`] gives the ice Ih curve below the triple point.
pub fn melting_pressure<T: Float>(ice: IceForm, t: T) -> Result<T, Error> {
    let (lo, hi) = melting_range::<T>(ice);
    check_rule(
        "t",
        t.is_finite() && t >= lo && t <= hi,
        "must be finite and inside the melting range of the ice form",
    )?;
    let one = T::ONE;
    let f = T::from_f64;
    let p = match ice {
        IceForm::Ih => {
            let theta = t / f(T_TRIPLE);
            let terms = [
                (1.195_393_37e6, 3.0),
                (8.081_831_59e4, 25.75),
                (3.338_268_60e3, 103.75),
            ];
            let mut pi = one;
            for (a, b) in terms {
                pi = pi + f(a) * (one - theta.powf(f(b)));
            }
            pi * f(P_TRIPLE)
        }
        IceForm::III => {
            let theta = t / f(251.165);
            (one - f(0.299_948) * (one - theta.powf(f(60.0)))) * f(208.566e6)
        }
        IceForm::V => {
            let theta = t / f(256.164);
            (one - f(1.187_21) * (one - theta.powf(f(8.0)))) * f(350.1e6)
        }
        IceForm::VI => {
            let theta = t / f(273.31);
            (one - f(1.074_76) * (one - theta.powf(f(4.6)))) * f(632.4e6)
        }
        IceForm::VII => {
            let theta = t / f(355.0);
            let ln_pi = f(1.736_83) * (one - one / theta)
                - f(5.446_06e-2) * (one - theta.powf(f(5.0)))
                + f(8.061_06e-8) * (one - theta.powf(f(22.0)));
            ln_pi.exp() * f(2216e6)
        }
    };
    if p.is_finite() {
        Ok(p)
    } else {
        Err(Error::NoValue {
            reason: "melting pressure is not finite",
        })
    }
}

/// Finds the pressure at which ordinary water ice Ih turns directly to vapour at a given
/// temperature. Use it to find the ice-vapor boundary within the stated temperature range.
///
/// Sublimation pressure (Pa) of ice Ih at temperature `t` (K), 50 K to 273.16 K.
///
/// # How it fits
///
/// Use [`crate::water_melting::melting_pressure`] for an ice-liquid boundary or
/// [`crate::saturation::saturation_t`] for liquid-vapor balance with a caller fluid model.
/// Background reading:
/// [sublimation](https://en.wikipedia.org/wiki/Sublimation_(phase_transition)).
///
/// # Usage
///
/// `t` must be finite and in 50 K to 273.16 K, ends included. With `theta = t / 273.16 K`,
/// `ln(p / 611.657 Pa) = (1 / theta) sum a_i theta^b_i` (Eq. 6 of IAPWS R14-08(2011)).
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `t` when `t` is NaN, infinite or outside the range;
/// [`Error::NoValue`] when the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::water_melting::sublimation_pressure;
/// let p = sublimation_pressure::<f64>(230.0).unwrap();
/// assert!((p - 8.94735).abs() < 1e-4);
/// ```
///
/// # See also
///
/// [`melting_pressure`] gives the ice Ih melting curve above 251.165 K.
pub fn sublimation_pressure<T: Float>(t: T) -> Result<T, Error> {
    let f = T::from_f64;
    check_rule(
        "t",
        t.is_finite() && t >= f(50.0) && t <= f(T_TRIPLE),
        "must be finite and in 50 K to 273.16 K",
    )?;
    let theta = t / f(T_TRIPLE);
    let terms = [
        (-21.214_400_6, 3.333_333_33e-3),
        (27.320_381_9, 1.206_666_67),
        (-6.105_981_30, 1.703_333_33),
    ];
    let mut sum = T::ZERO;
    for (a, b) in terms {
        sum = sum + f(a) * theta.powf(f(b));
    }
    let p = (sum / theta).exp() * f(P_TRIPLE);
    if p.is_finite() && p > T::ZERO {
        Ok(p)
    } else {
        Err(Error::NoValue {
            reason: "sublimation pressure is not finite",
        })
    }
}

// ---- Uncertain forms: `_u`, `_u_f32` and `_propagate` ------------------------------------
// The slope is the exact derivative of Eq. (1) to (6) with respect to `t`. The ice form is chosen
// by the caller, so the changes between two curves (M1 to M4) are never inside one call; the
// ends of the range are domain limits and give the `near_limit` warning.

/// The pressure and its derivative with respect to `t` for an ice form, in `f64`.
fn melting_dual(ice: IceForm, t: Dual<1>) -> Dual<1> {
    let one = Dual::konst(1.0);
    match ice {
        IceForm::Ih => {
            let theta = t / T_TRIPLE;
            let mut pi = one;
            for (a, b) in [
                (1.195_393_37e6, 3.0),
                (8.081_831_59e4, 25.75),
                (3.338_268_60e3, 103.75),
            ] {
                pi = pi + (one - theta.powf(b)) * a;
            }
            pi * P_TRIPLE
        }
        IceForm::III => {
            let theta = t / 251.165;
            (one - (one - theta.powf(60.0)) * 0.299_948) * 208.566e6
        }
        IceForm::V => {
            let theta = t / 256.164;
            (one - (one - theta.powf(8.0)) * 1.187_21) * 350.1e6
        }
        IceForm::VI => {
            let theta = t / 273.31;
            (one - (one - theta.powf(4.6)) * 1.074_76) * 632.4e6
        }
        IceForm::VII => {
            let theta = t / 355.0;
            let ln_pi = (one - one / theta) * 1.736_83 - (one - theta.powf(5.0)) * 5.446_06e-2
                + (one - theta.powf(22.0)) * 8.061_06e-8;
            ln_pi.exp() * 2216e6
        }
    }
}

fn melting_pressure_core<T: Float>(
    ice: IceForm,
    x: [T; 1],
    u: [T; 1],
    corr: Option<&[[f64; 1]; 1]>,
    strict: bool,
) -> Result<(Uncertain<T>, [f64; 1]), UncertainError> {
    let (lo, hi) = melting_range::<f64>(ice);
    let inp = [Inp {
        name: "t",
        x: x[0].to_f64(),
        u: u[0].to_f64(),
        lo,
        hi,
        open_lo: false,
    }];
    check_inputs(&inp, corr)?;
    let value = melting_pressure(ice, x[0])?;
    let p = melting_dual(ice, Dual::var(0, inp[0].x));
    finish(value, p.d, &inp, corr, strict, None, None)
}

fn sublimation_pressure_core<T: Float>(
    x: [T; 1],
    u: [T; 1],
    corr: Option<&[[f64; 1]; 1]>,
    strict: bool,
) -> Result<(Uncertain<T>, [f64; 1]), UncertainError> {
    let inp = [Inp {
        name: "t",
        x: x[0].to_f64(),
        u: u[0].to_f64(),
        lo: 50.0,
        hi: T_TRIPLE,
        open_lo: false,
    }];
    check_inputs(&inp, corr)?;
    let value = sublimation_pressure(x[0])?;
    let theta = Dual::<1>::var(0, inp[0].x) / T_TRIPLE;
    let mut sum = Dual::konst(0.0);
    for (a, b) in [
        (-21.214_400_6, 3.333_333_33e-3),
        (27.320_381_9, 1.206_666_67),
        (-6.105_981_30, 1.703_333_33),
    ] {
        sum = sum + theta.powf(b) * a;
    }
    let p = (sum / theta).exp() * P_TRIPLE;
    finish(value, p.d, &inp, corr, strict, None, None)
}

/// Gives the melting pressure in Pa with its standard deviation, from measured inputs (t). The value has
/// the bits of [`melting_pressure`].
/// Use it when the inputs have an uncertainty.
///
/// # Errors
///
/// `BadStdDev`; `Plain` for the plain input errors; `Unavailable` when a slope is not finite for an input with a standard deviation above 0, or at a jump of the formula.
///
/// # Usage
///
/// Use it for a measured `t`; the ice form stays plain. A warning `near_limit` names `t` when `t` plus or minus 2 standard deviations leaves the melting range of the ice form. The curves of two ice forms meet at a corner (M1 to M4), but the caller picks the form, so no corner lies inside one call.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::water_melting::{IceForm, melting_pressure, melting_pressure_u};
/// use ricemath_helmholtz::uncertain::Measured;
/// let t = Measured::new(260.0_f64, 0.5).unwrap();
/// let r = melting_pressure_u(IceForm::Ih, t).unwrap();
/// assert_eq!(r.value.to_bits(), melting_pressure(IceForm::Ih, 260.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`melting_pressure`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`melting_pressure`]. The slopes are exact (chain rule). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
pub fn melting_pressure_u(
    ice: IceForm,
    t: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    melting_pressure_core(ice, [t.value()], [t.std_dev()], None, false).map(|(r, _)| r)
}

/// Gives the melting pressure in Pa with its standard deviation, from measured inputs (t). The value has
/// the bits of [`melting_pressure`].
/// It calculates in `f64` and rounds once at the end.
/// Use it when the inputs have an uncertainty.
///
/// # Errors
///
/// `BadStdDev`; `Plain` for the plain input errors; `Unavailable` when a slope is not finite for an input with a standard deviation above 0, or at a jump of the formula.
///
/// # Usage
///
/// Use it for a measured `t`; the ice form stays plain. A warning `near_limit` names `t` when `t` plus or minus 2 standard deviations leaves the melting range of the ice form. The curves of two ice forms meet at a corner (M1 to M4), but the caller picks the form, so no corner lies inside one call.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::water_melting::{IceForm, melting_pressure, melting_pressure_u_f32};
/// use ricemath_helmholtz::uncertain::Measured;
/// let t = Measured::new(260.0_f32, 0.5).unwrap();
/// let r = melting_pressure_u_f32(IceForm::Ih, t).unwrap();
/// assert_eq!(r.value.to_bits(), melting_pressure(IceForm::Ih, 260.0_f32).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`melting_pressure`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`melting_pressure`]. The slopes are exact (chain rule). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
pub fn melting_pressure_u_f32(
    ice: IceForm,
    t: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    melting_pressure_core(ice, [t.value()], [t.std_dev()], None, false).map(|(r, _)| r)
}

/// Gives the melting pressure in Pa with its standard deviation and the full gradient, from arrays of
/// value and standard deviation of t and an optional 1 by 1 correlation table.
/// Use it when the inputs have an uncertainty.
///
/// # Errors
///
/// `BadStdDev`, `BadCorrelation`, `Plain` for the plain input errors, and `Unavailable` when a slope is not finite, also for an exact input.
///
/// # Usage
///
/// Use it for a measured `t`; the ice form stays plain. A warning `near_limit` names `t` when `t` plus or minus 2 standard deviations leaves the melting range of the ice form. The curves of two ice forms meet at a corner (M1 to M4), but the caller picks the form, so no corner lies inside one call.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::water_melting::melting_pressure_propagate;
/// use ricemath_helmholtz::water_melting::IceForm;
/// let r = melting_pressure_propagate(IceForm::Ih, [260.0], [0.5], None).unwrap();
/// assert!(r.output.std_dev > 0.0 && r.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// [`melting_pressure`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`melting_pressure`]. The slopes are exact (chain rule). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
pub fn melting_pressure_propagate(
    ice: IceForm,
    x: [f64; 1],
    std_dev: [f64; 1],
    corr: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    let (output, gradient) = melting_pressure_core(ice, x, std_dev, corr, true)?;
    Ok(Propagated { output, gradient })
}

/// Gives the sublimation pressure in Pa with its standard deviation, from measured inputs (t). The value has
/// the bits of [`sublimation_pressure`].
/// Use it when the inputs have an uncertainty.
///
/// # Errors
///
/// `BadStdDev`; `Plain` for the plain input errors; `Unavailable` when a slope is not finite for an input with a standard deviation above 0, or at a jump of the formula.
///
/// # Usage
///
/// Use it for a measured `t`. A warning `near_limit` names `t` when `t` plus or minus 2 standard deviations leaves 50 K to 273.16 K.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::water_melting::{sublimation_pressure, sublimation_pressure_u};
/// use ricemath_helmholtz::uncertain::Measured;
/// let t = Measured::new(230.0_f64, 0.5).unwrap();
/// let r = sublimation_pressure_u(t).unwrap();
/// assert_eq!(r.value.to_bits(), sublimation_pressure(230.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`sublimation_pressure`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`sublimation_pressure`]. The slopes are exact (chain rule). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
pub fn sublimation_pressure_u(t: Measured<f64>) -> Result<Uncertain<f64>, UncertainError> {
    sublimation_pressure_core([t.value()], [t.std_dev()], None, false).map(|(r, _)| r)
}

/// Gives the sublimation pressure in Pa with its standard deviation, from measured inputs (t). The value has
/// the bits of [`sublimation_pressure`].
/// It calculates in `f64` and rounds once at the end.
/// Use it when the inputs have an uncertainty.
///
/// # Errors
///
/// `BadStdDev`; `Plain` for the plain input errors; `Unavailable` when a slope is not finite for an input with a standard deviation above 0, or at a jump of the formula.
///
/// # Usage
///
/// Use it for a measured `t`. A warning `near_limit` names `t` when `t` plus or minus 2 standard deviations leaves 50 K to 273.16 K.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::water_melting::{sublimation_pressure, sublimation_pressure_u_f32};
/// use ricemath_helmholtz::uncertain::Measured;
/// let t = Measured::new(230.0_f32, 0.5).unwrap();
/// let r = sublimation_pressure_u_f32(t).unwrap();
/// assert_eq!(r.value.to_bits(), sublimation_pressure(230.0_f32).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`sublimation_pressure`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`sublimation_pressure`]. The slopes are exact (chain rule). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
pub fn sublimation_pressure_u_f32(t: Measured<f32>) -> Result<Uncertain<f32>, UncertainError> {
    sublimation_pressure_core([t.value()], [t.std_dev()], None, false).map(|(r, _)| r)
}

/// Gives the sublimation pressure in Pa with its standard deviation and the full gradient, from arrays of
/// value and standard deviation of t and an optional 1 by 1 correlation table.
/// Use it when the inputs have an uncertainty.
///
/// # Errors
///
/// `BadStdDev`, `BadCorrelation`, `Plain` for the plain input errors, and `Unavailable` when a slope is not finite, also for an exact input.
///
/// # Usage
///
/// Use it for a measured `t`. A warning `near_limit` names `t` when `t` plus or minus 2 standard deviations leaves 50 K to 273.16 K.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::water_melting::sublimation_pressure_propagate;
/// let r = sublimation_pressure_propagate([230.0], [0.5], None).unwrap();
/// assert!(r.output.std_dev > 0.0 && r.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// [`sublimation_pressure`] is the plain call.
///
/// # How it fits
///
/// It takes its value from [`sublimation_pressure`]. The slopes are exact (chain rule). Background reading: [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
pub fn sublimation_pressure_propagate(
    x: [f64; 1],
    std_dev: [f64; 1],
    corr: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    let (output, gradient) = sublimation_pressure_core(x, std_dev, corr, true)?;
    Ok(Propagated { output, gradient })
}

#[rustfmt::skip]
#[path = "generated/water_melting.rs"]
mod forms;
pub use forms::*;
