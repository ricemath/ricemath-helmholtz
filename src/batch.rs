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

#[cfg(feature = "simd")]
use crate::simd;
#[cfg(feature = "simd")]
#[doc(hidden)]
pub use crate::simd::force_scalar_kernel;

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

/// Tells you which kernel the batch functions use. Use it to log the kernel in a benchmark.
///
/// The name of the kernel in use: `"avx2"`, `"neon"` or `"scalar"`.
///
/// `"avx2"` needs the features `simd` and `std` and an `x86_64` processor with AVX2.
/// `"neon"` needs the feature `simd` and an ARM64 processor.
///
/// # How it fits
///
/// Record this with measurements of [`crate::batch::ancillary_liquid_density_batch`] or
/// [`crate::batch::surface_tension_batch`]. Background reading:
/// [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data).
///
/// # Usage
///
/// Log it with a benchmark result to know which kernel ran.
///
/// # Examples
///
/// ```
/// let name = ricemath_helmholtz::batch::batch_kernel();
/// assert!(matches!(name, "scalar" | "avx2" | "neon"));
/// ```
///
/// # See also
///
/// [`ancillary_liquid_density_batch`] and [`surface_tension_batch`] use this kernel.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    if simd::avx2() {
        return "avx2";
    }
    #[cfg(feature = "simd")]
    if simd::neon() {
        return "neon";
    }
    "scalar"
}

fn check_len(expected: usize, got: usize) -> Result<(), BatchError> {
    if expected == got {
        Ok(())
    } else {
        Err(BatchError::LengthMismatch { expected, got })
    }
}

/// Finds the liquid density for many temperatures in one call. Use it when you have a list of
/// temperatures for one fitted set.
///
/// [`crate::ancillary_liquid_density`] for many temperatures.
///
/// # How it fits
///
/// Use [`crate::ancillary::ancillary_liquid_density`] for one temperature.
/// [`crate::batch::batch_kernel`] identifies the selected implementation for a performance
/// measurement. Background reading: [scalar](https://en.wikipedia.org/wiki/Scalar_processor).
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
    #[cfg(all(feature = "simd", any(target_arch = "x86_64", target_arch = "aarch64")))]
    if simd::run(&simd::Sum(terms, t_crit, Some(rho_crit)), t, out, &lane) {
        return Ok(());
    }
    kernel::run(t, out, lane);
    Ok(())
}

/// Finds the surface tension for many temperatures in one call. Use it when you have a list of
/// temperatures for one fitted set.
///
/// [`crate::ancillary::surface_tension`] for many temperatures.
///
/// # How it fits
///
/// Use [`crate::ancillary::surface_tension`] for one temperature and
/// [`crate::batch::batch_kernel`] to identify the selected implementation. Background reading:
/// [scalar](https://en.wikipedia.org/wiki/Scalar_processor).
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
    #[cfg(all(feature = "simd", any(target_arch = "x86_64", target_arch = "aarch64")))]
    if simd::run(&simd::Sum(terms, t_crit, None), t, out, &lane) {
        return Ok(());
    }
    kernel::run(t, out, lane);
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
