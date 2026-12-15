//! Vector kernels of the batch functions (cargo feature `simd`).
//!
//! The scalar function is the definition: a vector kernel does the operations of the scalar
//! code in the same order in each lane, with no fused multiply-add and no reordered sum.
//! `powf` stays the scalar `libm` call of each lane. A lane that is not a valid finite result
//! goes to the scalar function, so its error is the scalar error.

use crate::error::Error;
use crate::float::Float;
use crate::fluid::AncillaryTerm;

#[cfg(target_arch = "x86_64")]
mod x86_64;

/// One batch call: a sum `s` of powers of `theta`, then `rho_crit (1 + s)` when `rho_crit`
/// is given, else `s`.
pub(crate) struct Sum<'a, T> {
    pub(crate) terms: &'a [AncillaryTerm<T>],
    pub(crate) t_crit: T,
    pub(crate) rho_crit: Option<T>,
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
std::thread_local! {
    static FORCE_SCALAR: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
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
/// `batch::batch_kernel` names the kernel in use.
pub fn force_scalar_kernel(force: bool) {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    FORCE_SCALAR.set(force);
    #[cfg(not(all(feature = "std", target_arch = "x86_64")))]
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

/// Fill `out` with a vector kernel. False when no vector kernel applies and nothing is written.
/// `lane` is the scalar function and the lengths of `t` and `out` are equal.
pub(crate) fn run<T: Float>(
    sum: &Sum<'_, T>,
    t: &[T],
    out: &mut [Result<T, Error>],
    lane: &impl Fn(T) -> Result<T, Error>,
) -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        x86_64::run(sum, t, out, lane)
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        let _ = (sum.terms, sum.t_crit, sum.rho_crit, t, out, lane);
        false
    }
}
