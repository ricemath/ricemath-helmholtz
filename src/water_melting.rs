//! Melting pressure of ice Ih, III, V, VI and VII and sublimation pressure of ice Ih for
//! ordinary water, as functions of temperature.
//!
//! Status: implemented. Source: IAPWS R14-08(2011), "Revised Release on the Pressure along the
//! Melting and Sublimation Curves of Ordinary Water Substance"
//! (`docs/sources/iapws-r14-08-melting.pdf`). Temperatures `t` are in K (ITS-90); pressures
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

use crate::error::{Error, check_rule};
use crate::float::Float;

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
/// Use these limits before [`melting_pressure`](crate::water_melting::melting_pressure).
/// [`sublimation_pressure`](crate::water_melting::sublimation_pressure) has its own fixed
/// temperature interval. Background reading:
/// [interval](https://en.wikipedia.org/wiki/Interval_(mathematics)).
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
/// Call [`melting_range`](crate::water_melting::melting_range) to obtain the permitted
/// temperatures first. [`sublimation_pressure`](crate::water_melting::sublimation_pressure) gives
/// the ice-to-vapor boundary instead. Background reading:
/// [melting](https://en.wikipedia.org/wiki/Melting).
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
/// Use [`melting_pressure`](crate::water_melting::melting_pressure) for an ice-liquid boundary or
/// [`saturation_t`](crate::saturation::saturation_t) for liquid-vapor balance with a caller fluid
/// model. Background reading:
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
