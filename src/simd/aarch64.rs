//! NEON kernels: 2 lanes of `f64` or 4 lanes of `f32`. NEON is always present on ARM64.
//!
//! Lanes pass between Rust and the registers as `f64` arrays, exact also for `f32` values.
//! Multiply and add are separate (`vmulq`, `vaddq`): there is no fused multiply-add.

use core::arch::aarch64::{
    float32x4_t, float64x2_t, vaddq_f32, vaddq_f64, vcombine_f32, vcvt_f32_f64, vcvt_f64_f32,
    vdivq_f32, vdivq_f64, vdupq_n_f64, vget_high_f32, vget_low_f32, vld1q_f64, vmulq_f32,
    vmulq_f64, vst1q_f64, vsubq_f32, vsubq_f64,
};

use crate::error::Error;
use crate::float::Float;

pub(crate) use super::Sum;

// One `unsafe` block with one unsafe operation.
macro_rules! neon {
    ($operation:expr) => {
        // SAFETY: NEON is part of every ARM64 processor, and each pointer is valid for the
        // `f64` values of a load or store.
        unsafe { $operation }
    };
}

/// The register operations of one element type.
trait Lanes<const N: usize> {
    type Reg: Copy;
    fn load(v: &[f64; N]) -> Self::Reg;
    fn store(r: Self::Reg) -> [f64; N];
    fn splat(v: f64) -> Self::Reg;
    fn add(a: Self::Reg, b: Self::Reg) -> Self::Reg;
    fn sub(a: Self::Reg, b: Self::Reg) -> Self::Reg;
    fn mul(a: Self::Reg, b: Self::Reg) -> Self::Reg;
    fn div(a: Self::Reg, b: Self::Reg) -> Self::Reg;
}

struct Double;
struct Single;

impl Lanes<2> for Double {
    type Reg = float64x2_t;

    fn load(v: &[f64; 2]) -> float64x2_t {
        neon!(vld1q_f64(v.as_ptr()))
    }

    fn store(r: float64x2_t) -> [f64; 2] {
        let mut v = [0.0; 2];
        neon!(vst1q_f64(v.as_mut_ptr(), r));
        v
    }

    fn splat(v: f64) -> float64x2_t {
        neon!(vdupq_n_f64(v))
    }

    fn add(a: float64x2_t, b: float64x2_t) -> float64x2_t {
        neon!(vaddq_f64(a, b))
    }

    fn sub(a: float64x2_t, b: float64x2_t) -> float64x2_t {
        neon!(vsubq_f64(a, b))
    }

    fn mul(a: float64x2_t, b: float64x2_t) -> float64x2_t {
        neon!(vmulq_f64(a, b))
    }

    fn div(a: float64x2_t, b: float64x2_t) -> float64x2_t {
        neon!(vdivq_f64(a, b))
    }
}

impl Lanes<4> for Single {
    type Reg = float32x4_t;

    fn load(v: &[f64; 4]) -> float32x4_t {
        let (low, high) = v.split_at(2);
        let low = neon!(vcvt_f32_f64(vld1q_f64(low.as_ptr())));
        let high = neon!(vcvt_f32_f64(vld1q_f64(high.as_ptr())));
        neon!(vcombine_f32(low, high))
    }

    fn store(r: float32x4_t) -> [f64; 4] {
        let low = neon!(vcvt_f64_f32(vget_low_f32(r)));
        let high = neon!(vcvt_f64_f32(vget_high_f32(r)));
        let mut v = [0.0; 4];
        let (first, last) = v.split_at_mut(2);
        neon!(vst1q_f64(first.as_mut_ptr(), low));
        neon!(vst1q_f64(last.as_mut_ptr(), high));
        v
    }

    fn splat(v: f64) -> float32x4_t {
        Self::load(&[v; 4])
    }

    fn add(a: float32x4_t, b: float32x4_t) -> float32x4_t {
        neon!(vaddq_f32(a, b))
    }

    fn sub(a: float32x4_t, b: float32x4_t) -> float32x4_t {
        neon!(vsubq_f32(a, b))
    }

    fn mul(a: float32x4_t, b: float32x4_t) -> float32x4_t {
        neon!(vmulq_f32(a, b))
    }

    fn div(a: float32x4_t, b: float32x4_t) -> float32x4_t {
        neon!(vdivq_f32(a, b))
    }
}

// The values of one full chunk of valid temperatures.
fn chunk<T: Float, L: Lanes<N>, const N: usize>(sum: &Sum<'_, T>, t: &[f64; N]) -> [f64; N] {
    let tc = L::splat(sum.1.to_f64());
    let theta = L::store(L::div(L::sub(tc, L::load(t)), tc));
    // `s` starts at +0, as in the scalar sum.
    let mut s = L::splat(0.0);
    for term in sum.0 {
        let power = theta.map(|x| T::from_f64(x).powf(term.t).to_f64());
        let product = L::mul(L::splat(term.n.to_f64()), L::load(&power));
        s = L::add(s, product);
    }
    if let Some(rho_crit) = sum.2 {
        s = L::mul(L::splat(rho_crit.to_f64()), L::add(L::splat(1.0), s));
    }
    L::store(s)
}

// Full chunks of valid temperatures use the registers; all other lanes use `lane`.
fn kernel<T: Float, L: Lanes<N>, const N: usize>(
    sum: &Sum<'_, T>,
    t: &[T],
    out: &mut [Result<T, Error>],
    lane: &impl Fn(T) -> Result<T, Error>,
) {
    for (t, out) in t.chunks(N).zip(out.chunks_mut(N)) {
        let full = t.first_chunk::<N>();
        let valid = |x: &T| x.is_finite() && *x > T::ZERO && *x <= sum.1;
        if let Some(full) = full.filter(|full| full.iter().all(valid)) {
            let values = chunk::<T, L, N>(sum, &full.map(T::to_f64));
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

/// Run the NEON kernel when the constants pass the checks of the scalar function `lane`. Else
/// write nothing and return false. `t` and `out` have equal lengths.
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
    if !(constants && super::neon()) {
        return false;
    }
    if T::MANTISSA_DIGITS == f64::MANTISSA_DIGITS {
        kernel::<T, Double, 2>(sum, t, out, lane);
    } else {
        kernel::<T, Single, 4>(sum, t, out, lane);
    }
    true
}
