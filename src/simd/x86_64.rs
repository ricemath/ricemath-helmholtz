//! AVX2 kernels: 4 lanes of `f64` or 8 lanes of `f32`.
//!
//! Lanes pass between Rust and the registers as `f64` arrays. For `f32` the conversions to
//! and from `f32` registers are exact, because each value is an `f32` value. The helpers have
//! no `target_feature` of their own: they are inlined into the two AVX2 entry functions.

use core::arch::x86_64::{
    __m256, __m256d, _mm256_add_pd, _mm256_add_ps, _mm256_castps128_ps256, _mm256_castps256_ps128,
    _mm256_cvtpd_ps, _mm256_cvtps_pd, _mm256_div_pd, _mm256_div_ps, _mm256_extractf128_ps,
    _mm256_insertf128_ps, _mm256_loadu_pd, _mm256_mul_pd, _mm256_mul_ps, _mm256_set1_pd,
    _mm256_set1_ps, _mm256_setzero_pd, _mm256_storeu_pd, _mm256_sub_pd, _mm256_sub_ps,
};

use super::Sum;
use crate::error::Error;
use crate::float::Float;

/// The register operations of one element type. Each function needs a processor with AVX2.
trait Lanes<const N: usize> {
    type Reg: Copy;
    unsafe fn load(v: &[f64; N]) -> Self::Reg;
    unsafe fn store(r: Self::Reg) -> [f64; N];
    unsafe fn splat(v: f64) -> Self::Reg;
    unsafe fn add(a: Self::Reg, b: Self::Reg) -> Self::Reg;
    unsafe fn sub(a: Self::Reg, b: Self::Reg) -> Self::Reg;
    unsafe fn mul(a: Self::Reg, b: Self::Reg) -> Self::Reg;
    unsafe fn div(a: Self::Reg, b: Self::Reg) -> Self::Reg;
}

struct Double;
struct Single;

impl Lanes<4> for Double {
    type Reg = __m256d;

    #[inline]
    unsafe fn load(v: &[f64; 4]) -> __m256d {
        // SAFETY: `v` is valid for reads of 4 `f64`; the load needs no alignment; AVX2 is present.
        unsafe { _mm256_loadu_pd(v.as_ptr()) }
    }

    #[inline]
    unsafe fn store(r: __m256d) -> [f64; 4] {
        let mut v = [0.0; 4];
        // SAFETY: `v` is valid for writes of 4 `f64`; the store needs no alignment.
        unsafe { _mm256_storeu_pd(v.as_mut_ptr(), r) };
        v
    }

    #[inline]
    unsafe fn splat(v: f64) -> __m256d {
        // SAFETY: the caller checked AVX2.
        unsafe { _mm256_set1_pd(v) }
    }

    #[inline]
    unsafe fn add(a: __m256d, b: __m256d) -> __m256d {
        // SAFETY: the caller checked AVX2.
        unsafe { _mm256_add_pd(a, b) }
    }

    #[inline]
    unsafe fn sub(a: __m256d, b: __m256d) -> __m256d {
        // SAFETY: the caller checked AVX2.
        unsafe { _mm256_sub_pd(a, b) }
    }

    #[inline]
    unsafe fn mul(a: __m256d, b: __m256d) -> __m256d {
        // SAFETY: the caller checked AVX2.
        unsafe { _mm256_mul_pd(a, b) }
    }

    #[inline]
    unsafe fn div(a: __m256d, b: __m256d) -> __m256d {
        // SAFETY: the caller checked AVX2.
        unsafe { _mm256_div_pd(a, b) }
    }
}

impl Lanes<8> for Single {
    type Reg = __m256;

    #[inline]
    unsafe fn load(v: &[f64; 8]) -> __m256 {
        let mut zero = [0.0_f64; 4];
        let mut high = [0.0_f64; 4];
        for (d, s) in zero.iter_mut().zip(v) {
            *d = *s;
        }
        for (d, s) in high.iter_mut().zip(v.iter().skip(4)) {
            *d = *s;
        }
        // SAFETY: the caller checked AVX2; `zero` holds 4 `f64`.
        let low = unsafe { Double::load(&zero) };
        // SAFETY: as above, for `high`.
        let high = unsafe { Double::load(&high) };
        // SAFETY: the caller checked AVX2.
        let low = unsafe { _mm256_cvtpd_ps(low) };
        // SAFETY: the caller checked AVX2.
        let high = unsafe { _mm256_cvtpd_ps(high) };
        // SAFETY: the caller checked AVX2.
        let both = unsafe { _mm256_castps128_ps256(low) };
        // SAFETY: the caller checked AVX2.
        unsafe { _mm256_insertf128_ps::<1>(both, high) }
    }

    #[inline]
    unsafe fn store(r: __m256) -> [f64; 8] {
        // SAFETY: the caller checked AVX2.
        let low = unsafe { _mm256_castps256_ps128(r) };
        // SAFETY: the caller checked AVX2.
        let high = unsafe { _mm256_extractf128_ps::<1>(r) };
        // SAFETY: the caller checked AVX2.
        let low = unsafe { _mm256_cvtps_pd(low) };
        // SAFETY: the caller checked AVX2.
        let high = unsafe { _mm256_cvtps_pd(high) };
        // SAFETY: the caller checked AVX2.
        let low = unsafe { Double::store(low) };
        // SAFETY: the caller checked AVX2.
        let high = unsafe { Double::store(high) };
        let mut v = [0.0; 8];
        for (d, s) in v.iter_mut().zip(low.iter().chain(&high)) {
            *d = *s;
        }
        v
    }

    #[inline]
    unsafe fn splat(v: f64) -> __m256 {
        // SAFETY: the caller checked AVX2.
        let wide = unsafe { Self::load(&[v; 8]) };
        wide
    }

    #[inline]
    unsafe fn add(a: __m256, b: __m256) -> __m256 {
        // SAFETY: the caller checked AVX2.
        unsafe { _mm256_add_ps(a, b) }
    }

    #[inline]
    unsafe fn sub(a: __m256, b: __m256) -> __m256 {
        // SAFETY: the caller checked AVX2.
        unsafe { _mm256_sub_ps(a, b) }
    }

    #[inline]
    unsafe fn mul(a: __m256, b: __m256) -> __m256 {
        // SAFETY: the caller checked AVX2.
        unsafe { _mm256_mul_ps(a, b) }
    }

    #[inline]
    unsafe fn div(a: __m256, b: __m256) -> __m256 {
        // SAFETY: the caller checked AVX2.
        unsafe { _mm256_div_ps(a, b) }
    }
}

// The values of one full chunk of valid temperatures. Needs AVX2.
#[inline]
unsafe fn chunk<T: Float, L: Lanes<N>, const N: usize>(sum: &Sum<'_, T>, t: &[f64; N]) -> [f64; N] {
    // SAFETY: the caller checked AVX2.
    let tc = unsafe { L::splat(sum.t_crit.to_f64()) };
    // SAFETY: the caller checked AVX2.
    let t = unsafe { L::load(t) };
    // SAFETY: the caller checked AVX2.
    let difference = unsafe { L::sub(tc, t) };
    // SAFETY: the caller checked AVX2.
    let theta = unsafe { L::div(difference, tc) };
    // SAFETY: the caller checked AVX2.
    let theta = unsafe { L::store(theta) };
    // SAFETY: the caller checked AVX2. `s` starts at +0, as in the scalar sum.
    let mut s = unsafe { L::splat(0.0) };
    for term in sum.terms {
        let power = theta.map(|x| T::from_f64(x).powf(term.t).to_f64());
        // SAFETY: the caller checked AVX2.
        let power = unsafe { L::load(&power) };
        // SAFETY: the caller checked AVX2.
        let n = unsafe { L::splat(term.n.to_f64()) };
        // SAFETY: the caller checked AVX2.
        let product = unsafe { L::mul(n, power) };
        // SAFETY: the caller checked AVX2.
        s = unsafe { L::add(s, product) };
    }
    if let Some(rho_crit) = sum.rho_crit {
        // SAFETY: the caller checked AVX2.
        let one = unsafe { L::splat(1.0) };
        // SAFETY: the caller checked AVX2.
        let factor = unsafe { L::add(one, s) };
        // SAFETY: the caller checked AVX2.
        let rho = unsafe { L::splat(rho_crit.to_f64()) };
        // SAFETY: the caller checked AVX2.
        s = unsafe { L::mul(rho, factor) };
    }
    // SAFETY: the caller checked AVX2.
    unsafe { L::store(s) }
}

// Full chunks of valid temperatures use the registers; all other lanes use `lane`.
#[inline]
unsafe fn kernel<T: Float, L: Lanes<N>, const N: usize>(
    sum: &Sum<'_, T>,
    t: &[T],
    out: &mut [Result<T, Error>],
    lane: &impl Fn(T) -> Result<T, Error>,
) {
    for (t, out) in t.chunks(N).zip(out.chunks_mut(N)) {
        let valid = t.len() == N
            && t.iter()
                .all(|&x| x.is_finite() && x > T::ZERO && x <= sum.t_crit);
        if valid {
            let mut wide = [0.0; N];
            for (d, s) in wide.iter_mut().zip(t) {
                *d = s.to_f64();
            }
            // SAFETY: the caller checked AVX2.
            let values = unsafe { chunk::<T, L, N>(sum, &wide) };
            for ((o, &x), v) in out.iter_mut().zip(t).zip(values) {
                let v = T::from_f64(v);
                *o = if v.is_finite() { Ok(v) } else { lane(x) };
            }
        } else {
            for (o, &x) in out.iter_mut().zip(t) {
                *o = lane(x);
            }
        }
    }
}

#[target_feature(enable = "avx2")]
unsafe fn kernel_f64<T: Float>(
    sum: &Sum<'_, T>,
    t: &[T],
    out: &mut [Result<T, Error>],
    lane: &impl Fn(T) -> Result<T, Error>,
) {
    // SAFETY: this function is called only on a processor with AVX2.
    unsafe { kernel::<T, Double, 4>(sum, t, out, lane) }
}

#[target_feature(enable = "avx2")]
unsafe fn kernel_f32<T: Float>(
    sum: &Sum<'_, T>,
    t: &[T],
    out: &mut [Result<T, Error>],
    lane: &impl Fn(T) -> Result<T, Error>,
) {
    // SAFETY: this function is called only on a processor with AVX2.
    unsafe { kernel::<T, Single, 8>(sum, t, out, lane) }
}

/// Run the AVX2 kernel when the processor has AVX2 and the constants pass the checks of the
/// scalar function. Else write nothing and return false.
pub(super) fn run<T: Float>(
    sum: &Sum<'_, T>,
    t: &[T],
    out: &mut [Result<T, Error>],
    lane: &impl Fn(T) -> Result<T, Error>,
) -> bool {
    let positive = |x: T| x.is_finite() && x > T::ZERO;
    let constants = sum.terms.iter().all(|x| x.n.is_finite() && positive(x.t))
        && positive(sum.t_crit)
        && sum.rho_crit.is_none_or(positive);
    if !(constants && super::avx2()) {
        return false;
    }
    if T::MANTISSA_DIGITS == f64::MANTISSA_DIGITS {
        // SAFETY: `avx2()` is true only after the run-time check of the processor.
        unsafe { kernel_f64(sum, t, out, lane) }
    } else {
        // SAFETY: as above.
        unsafe { kernel_f32(sum, t, out, lane) }
    }
    true
}
