//! Batch functions: slices in, slices out.
//!
//! Each `<name>_batch` gives, for each lane, the value or the error of the scalar function
//! `<name>`, with the same bits. The scalar function is the definition. A length error is
//! checked first and nothing is written then. The work runs in chunks of at most 64 lanes;
//! nothing is allocated.
//!
//! Chosen: [`ancillary_liquid_density_batch`] and [`surface_tension_batch`]. Their work is a
//! fixed sum of powers, with no `exp` or `ln` after it and no iteration. Left out:
//! `ancillary_pressure` and `ancillary_vapor_density` (an `exp` after the sum),
//! `saturation_t`, `saturation_p`, `density_pt` and `flash_*` (iterations with early stop),
//! `state` and `alphar` (many `exp` and `powf` calls per lane), `virial_b` and `virial_c`
//! (mostly `exp`).

mod kernel;

use core::fmt;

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
        match self {
            BatchError::LengthMismatch { expected, got } => {
                write!(
                    f,
                    "output length {got} differs from input length {expected}"
                )
            }
        }
    }
}

/// The name of the kernel in use. It is `"scalar"`.
///
/// # Usage
///
/// Log it with a benchmark result to know which kernel ran.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_helmholtz::batch::batch_kernel(), "scalar");
/// ```
///
/// # See also
///
/// [`ancillary_liquid_density_batch`] and [`surface_tension_batch`] use this kernel.
#[must_use]
pub fn batch_kernel() -> &'static str {
    "scalar"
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
/// `out[i]` is the result of the scalar function for `t[i]`, with the same bits or the same
/// error.
///
/// # Usage
///
/// Pass one fitted set and a slice of temperatures in K. `out` must have the length of `t`.
/// Do not use it for one temperature: call the scalar function.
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
/// let t = [125.0, 250.0];
/// let mut out = [Err(Error::NoValue { reason: "unset" }); 2];
/// ancillary_liquid_density_batch(&terms, 250.0, 800.0, &t, &mut out).unwrap();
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
    for (x, o) in t.chunks(kernel::CHUNK).zip(out.chunks_mut(kernel::CHUNK)) {
        kernel::liquid_density_chunk(terms, t_crit, rho_crit, x, o);
    }
    Ok(())
}

/// [`crate::ancillary::surface_tension`] for many temperatures.
///
/// `out[i]` is the result of the scalar function for `t[i]`, with the same bits or the same
/// error.
///
/// # Usage
///
/// Pass one fitted set and a slice of temperatures in K. `out` must have the length of `t`.
/// Do not use it for one temperature: call the scalar function.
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
    for (x, o) in t.chunks(kernel::CHUNK).zip(out.chunks_mut(kernel::CHUNK)) {
        kernel::surface_tension_chunk(terms, t_crit, x, o);
    }
    Ok(())
}
