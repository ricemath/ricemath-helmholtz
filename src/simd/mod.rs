//! Vector kernels of the batch functions (cargo feature `simd`).
//!
//! The scalar function is the definition: a vector kernel does its operations in the same order
//! in each lane, with no fused multiply-add and no reordered sum. `powf` stays the scalar
//! `libm` call of each lane. A result that is not finite comes from the scalar function.

use crate::fluid::AncillaryTerm;

/// One batch call: the terms, `t_crit` and `rho_crit`. The value is the sum `s` of powers of
/// `theta`, then `rho_crit (1 + s)` when `rho_crit` is given, else `s`.
pub(crate) struct Sum<'a, T>(
    pub(crate) &'a [AncillaryTerm<T>],
    pub(crate) T,
    pub(crate) Option<T>,
);

#[cfg(target_arch = "aarch64")]
mod aarch64;
#[cfg(target_arch = "aarch64")]
pub(crate) use aarch64::run;
#[cfg(target_arch = "x86_64")]
mod x86_64;
#[cfg(target_arch = "x86_64")]
pub(crate) use x86_64::run;

#[cfg(all(feature = "std", any(target_arch = "x86_64", target_arch = "aarch64")))]
std::thread_local! {
    static FORCE_SCALAR: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

/// Selects whether batch calls use the scalar kernel on this thread. Use it to compare scalar and
/// vector results in tests.
///
/// Test hook: force the scalar kernel on the calling thread, or end the force.
///
/// # How it fits
///
/// Use [`crate::batch::batch_kernel`] to check the selected kernel before calling
/// [`crate::batch::surface_tension_batch`]. Background reading:
/// [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data).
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
/// `batch::batch_kernel` names the kernel in use.
pub fn force_scalar_kernel(force: bool) {
    #[cfg(all(feature = "std", any(target_arch = "x86_64", target_arch = "aarch64")))]
    FORCE_SCALAR.set(force);
    #[cfg(not(all(feature = "std", any(target_arch = "x86_64", target_arch = "aarch64"))))]
    let _ = force;
}

/// True when the AVX2 kernel runs on this thread. Without `std` there is no run-time check.
pub(crate) fn avx2() -> bool {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        !FORCE_SCALAR.get() && std::arch::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(all(feature = "std", target_arch = "x86_64")))]
    {
        false
    }
}

/// True when the NEON kernel runs on this thread. Every ARM64 processor has NEON.
pub(crate) fn neon() -> bool {
    #[cfg(all(feature = "std", target_arch = "aarch64"))]
    {
        !FORCE_SCALAR.get()
    }
    #[cfg(not(all(feature = "std", target_arch = "aarch64")))]
    {
        cfg!(target_arch = "aarch64")
    }
}
