//! AVX2 kernels: 4 lanes of `f64` or 8 lanes of `f32`.
//!
//! Lanes pass between Rust and the registers as `f64` arrays, exact also for `f32` values. The
//! helpers have no `target_feature`: they are inlined into the AVX2 function `kernel`.

use core::arch::x86_64::{
    __m256, __m256d, _mm256_add_pd, _mm256_add_ps, _mm256_castps128_ps256, _mm256_castps256_ps128,
    _mm256_cvtpd_ps, _mm256_cvtps_pd, _mm256_div_pd, _mm256_div_ps, _mm256_extractf128_ps,
    _mm256_insertf128_ps, _mm256_loadu_pd, _mm256_mul_pd, _mm256_mul_ps, _mm256_set1_pd,
    _mm256_storeu_pd, _mm256_sub_pd, _mm256_sub_ps,
};

use crate::error::Error;
use crate::float::Float;
use crate::fluid::AncillaryTerm;

/// One batch call: the terms, `t_crit` and `rho_crit`. The value is the sum `s` of powers of
/// `theta`, then `rho_crit (1 + s)` when `rho_crit` is given, else `s`.
pub(crate) struct Sum<'a, T>(
    pub(crate) &'a [AncillaryTerm<T>],
    pub(crate) T,
    pub(crate) Option<T>,
);

// One `unsafe` block with one unsafe operation.
macro_rules! avx2 {
    ($operation:expr) => {
        // SAFETY: the processor has AVX2 (checked by `run`), and each pointer is valid for
        // the 4 `f64` of an unaligned load or store.
        unsafe { $operation }
    };
}

// The four arithmetic operations of one register type.
macro_rules! arithmetic {
    ($reg:ty: $($name:ident = $intrinsic:ident),*) => {$(
        #[inline]
        unsafe fn $name(a: $reg, b: $reg) -> $reg {
            avx2!($intrinsic(a, b))
        }
    )*};
}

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
    arithmetic!(__m256d: add = _mm256_add_pd, sub = _mm256_sub_pd, mul = _mm256_mul_pd,
        div = _mm256_div_pd);

    #[inline]
    unsafe fn load(v: &[f64; 4]) -> __m256d {
        avx2!(_mm256_loadu_pd(v.as_ptr()))
    }

    #[inline]
    unsafe fn store(r: __m256d) -> [f64; 4] {
        let mut v = [0.0; 4];
        avx2!(_mm256_storeu_pd(v.as_mut_ptr(), r));
        v
    }

    #[inline]
    unsafe fn splat(v: f64) -> __m256d {
        avx2!(_mm256_set1_pd(v))
    }
}

impl Lanes<8> for Single {
    type Reg = __m256;
    arithmetic!(__m256: add = _mm256_add_ps, sub = _mm256_sub_ps, mul = _mm256_mul_ps,
        div = _mm256_div_ps);

    #[inline]
    unsafe fn load(v: &[f64; 8]) -> __m256 {
        let (low, high) = v.split_at(4);
        let low = avx2!(_mm256_loadu_pd(low.as_ptr()));
        let high = avx2!(_mm256_loadu_pd(high.as_ptr()));
        let low = avx2!(_mm256_cvtpd_ps(low));
        let high = avx2!(_mm256_cvtpd_ps(high));
        let both = avx2!(_mm256_castps128_ps256(low));
        avx2!(_mm256_insertf128_ps::<1>(both, high))
    }

    #[inline]
    unsafe fn store(r: __m256) -> [f64; 8] {
        let low = avx2!(_mm256_castps256_ps128(r));
        let high = avx2!(_mm256_extractf128_ps::<1>(r));
        let low = avx2!(_mm256_cvtps_pd(low));
        let high = avx2!(_mm256_cvtps_pd(high));
        let mut v = [0.0; 8];
        let (first, last) = v.split_at_mut(4);
        avx2!(_mm256_storeu_pd(first.as_mut_ptr(), low));
        avx2!(_mm256_storeu_pd(last.as_mut_ptr(), high));
        v
    }

    #[inline]
    unsafe fn splat(v: f64) -> __m256 {
        avx2!(Self::load(&[v; 8]))
    }
}

// The values of one full chunk of valid temperatures. Needs AVX2.
#[inline]
unsafe fn chunk<T: Float, L: Lanes<N>, const N: usize>(sum: &Sum<'_, T>, t: &[f64; N]) -> [f64; N] {
    let tc = avx2!(L::splat(sum.1.to_f64()));
    let t = avx2!(L::load(t));
    let difference = avx2!(L::sub(tc, t));
    let theta = avx2!(L::div(difference, tc));
    let theta = avx2!(L::store(theta));
    // `s` starts at +0, as in the scalar sum.
    let mut s = avx2!(L::splat(0.0));
    for term in sum.0 {
        let power = theta.map(|x| T::from_f64(x).powf(term.t).to_f64());
        let power = avx2!(L::load(&power));
        let n = avx2!(L::splat(term.n.to_f64()));
        let product = avx2!(L::mul(n, power));
        s = avx2!(L::add(s, product));
    }
    if let Some(rho_crit) = sum.2 {
        let one = avx2!(L::splat(1.0));
        let factor = avx2!(L::add(one, s));
        let rho = avx2!(L::splat(rho_crit.to_f64()));
        s = avx2!(L::mul(rho, factor));
    }
    avx2!(L::store(s))
}

// Full chunks of valid temperatures use the registers; all other lanes use `lane`.
#[target_feature(enable = "avx2")]
unsafe fn kernel<T: Float, L: Lanes<N>, const N: usize>(
    sum: &Sum<'_, T>,
    t: &[T],
    out: &mut [Result<T, Error>],
    lane: &impl Fn(T) -> Result<T, Error>,
) {
    for (t, out) in t.chunks(N).zip(out.chunks_mut(N)) {
        let full = t.first_chunk::<N>();
        let valid = |x: &T| x.is_finite() && *x > T::ZERO && *x <= sum.1;
        if let Some(full) = full.filter(|full| full.iter().all(valid)) {
            let values = avx2!(chunk::<T, L, N>(sum, &full.map(T::to_f64)));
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

/// Run the AVX2 kernel when the processor has AVX2 and the constants pass the checks of the
/// scalar function `lane`. Else write nothing and return false. `t` and `out` have equal lengths.
pub(crate) fn run<T: Float>(
    sum: &Sum<'_, T>,
    t: &[T],
    out: &mut [Result<T, Error>],
    lane: &impl Fn(T) -> Result<T, Error>,
) -> bool {
    let positive = |x: T| x.is_finite() && x > T::ZERO;
    let constants = sum.0.iter().all(|x| x.n.is_finite() && positive(x.t))
        && positive(sum.1)
        && sum.2.is_none_or(positive);
    if !(constants && super::avx2()) {
        return false;
    }
    if T::MANTISSA_DIGITS == f64::MANTISSA_DIGITS {
        avx2!(kernel::<T, Double, 4>(sum, t, out, lane));
    } else {
        avx2!(kernel::<T, Single, 8>(sum, t, out, lane));
    }
    true
}
