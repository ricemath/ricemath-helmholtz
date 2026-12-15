//! Batch functions: slices in, slices out.
//!
//! Each `<name>_batch` gives, for each lane, the bits or the error of the scalar function
//! `<name>`. A wrong length is an error and nothing is written. Nothing is allocated.
//!
//! Chosen: the liquid ancillary density and the surface tension. Each is a fixed sum of
//! powers, with no `exp` or `ln` after it and no iteration. Left out: `ancillary_pressure`
//! and `ancillary_vapor_density` (an `exp` after the sum), `saturation_t`, `saturation_p`,
//! `density_pt` and `flash_*` (iterations with early stop), `state`, `alphar`, `virial_b`
//! and `virial_c` (mostly `exp` and `powf`).

mod kernel;

use core::fmt;

use crate::ancillary::{ancillary_liquid_density, surface_tension};
use crate::error::Error;
use crate::float::Float;
use crate::fluid::AncillaryTerm;

/// A batch call with slices of different lengths.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// `out` does not have the length of the input slice.
    LengthMismatch {
        /// The length of the input slice.
        expected: usize,
        /// The length of `out`.
        got: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let BatchError::LengthMismatch { expected, got } = self;
        write!(
            f,
            "output length {got} differs from input length {expected}"
        )
    }
}

/// The name of the kernel in use: `"avx2"` or `"scalar"`.
///
/// It is `"avx2"` only with the cargo features `simd` and `std` on an `x86_64` processor with
/// AVX2. Both kernels give the same bits.
///
/// # Usage
///
/// Log it with a benchmark result to know which kernel ran.
///
/// # Examples
///
/// ```
/// let name = ricemath_helmholtz::batch::batch_kernel();
/// assert!(name == "scalar" || name == "avx2");
/// ```
///
/// # See also
///
/// [`ancillary_liquid_density_batch`] and [`surface_tension_batch`] use this kernel.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    if crate::simd::avx2() {
        return "avx2";
    }
    "scalar"
}

/// Test hook: force the scalar kernel on the calling thread, or end the force.
///
/// # Usage
///
/// Tests use it to compare the two kernels. It is not part of the stable API.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::batch::{batch_kernel, force_scalar_kernel};
/// force_scalar_kernel(true);
/// assert_eq!(batch_kernel(), "scalar");
/// force_scalar_kernel(false);
/// ```
///
/// # See also
///
/// [`batch_kernel`] names the kernel in use.
#[cfg(feature = "simd")]
#[doc(hidden)]
pub fn force_scalar_kernel(force: bool) {
    crate::simd::force_scalar(force);
}

fn check_len(expected: usize, got: usize) -> Result<(), BatchError> {
    if expected == got {
        Ok(())
    } else {
        Err(BatchError::LengthMismatch { expected, got })
    }
}

/// [`crate::ancillary_liquid_density`] for many temperatures.
///
/// # Usage
///
/// Pass one fitted set and temperatures `t` in K. Lane `out[i]` is the result for `t[i]`.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when `out.len() != t.len()`; `out` is not changed.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::{AncillaryTerm, Error, ancillary_liquid_density};
/// use ricemath_helmholtz::batch::ancillary_liquid_density_batch;
/// let terms = [AncillaryTerm { n: 1.0_f64, t: 1.0 }];
/// let mut out = [Err(Error::NoValue { reason: "unset" }); 1];
/// ancillary_liquid_density_batch(&terms, 250.0, 800.0, &[125.0], &mut out).unwrap();
/// let one = ancillary_liquid_density(&terms, 250.0, 800.0, 125.0);
/// assert_eq!(out[0].unwrap().to_bits(), one.unwrap().to_bits());
/// ```
///
/// # See also
///
/// [`crate::ancillary_liquid_density`] is the scalar function.
pub fn ancillary_liquid_density_batch<T: Float>(
    terms: &[AncillaryTerm<T>],
    t_crit: T,
    rho_crit: T,
    t: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    check_len(t.len(), out.len())?;
    let lane = |x| ancillary_liquid_density(terms, t_crit, rho_crit, x);
    #[cfg(feature = "simd")]
    {
        let sum = crate::simd::Sum {
            terms,
            t_crit,
            rho_crit: Some(rho_crit),
        };
        if crate::simd::run(&sum, t, out, &lane) {
            return Ok(());
        }
    }
    kernel::run(t, out, lane);
    Ok(())
}

/// [`crate::ancillary::surface_tension`] for many temperatures.
///
/// # Usage
///
/// Pass one fitted set and temperatures `t` in K. Lane `out[i]` is the result for `t[i]`.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when `out.len() != t.len()`; `out` is not changed.
///
/// # Examples
///
/// ```
/// use ricemath_helmholtz::{AncillaryTerm, Error};
/// use ricemath_helmholtz::batch::surface_tension_batch;
/// let terms = [AncillaryTerm { n: 0.125_f64, t: 1.25 }];
/// let mut out = [Err(Error::NoValue { reason: "unset" }); 1];
/// surface_tension_batch(&terms, 400.0, &[400.0], &mut out).unwrap();
/// assert_eq!(out[0].unwrap().to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # See also
///
/// [`crate::ancillary::surface_tension`] is the scalar function.
pub fn surface_tension_batch<T: Float>(
    terms: &[AncillaryTerm<T>],
    t_crit: T,
    t: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    check_len(t.len(), out.len())?;
    let lane = |x| surface_tension(terms, t_crit, x);
    #[cfg(feature = "simd")]
    {
        let sum = crate::simd::Sum {
            terms,
            t_crit,
            rho_crit: None,
        };
        if crate::simd::run(&sum, t, out, &lane) {
            return Ok(());
        }
    }
    kernel::run(t, out, lane);
    Ok(())
}
