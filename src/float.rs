//! The float trait of the crate: the operations that the formulas need, for `f32` and `f64`.
//!
//! Design point G1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
    + num_core::measured::MeasuredFloat
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// The circle constant pi.
    const PI: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// Converts a 64-bit number to the number type used by your calculation. Use it to share
    /// constants between 32-bit and 64-bit code.
    ///
    /// The value nearest to `v`.
    ///
    ///
    /// # How it fits
    ///
    /// Use [`crate::Float::from_u32`] for counts and [`crate::Float::to_f64`] to widen an output
    /// for reporting. Background reading: [rounding](https://en.wikipedia.org/wiki/Rounding).
    ///
    #[must_use]
    fn from_f64(v: f64) -> Self;
    /// Converts a number to 64-bit form. Use it when an output routine needs a 64-bit number.
    ///
    /// The value as `f64` (exact).
    ///
    ///
    /// # How it fits
    ///
    /// Use [`crate::Float::from_f64`] to convert constants in the opposite direction.
    /// [`crate::Float::is_finite`] can check a value before reporting it. Background reading:
    /// [floating-point conversion](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
    ///
    #[must_use]
    fn to_f64(self) -> f64;
    /// Finds the size of a number without its sign. Use it to compare an error with an allowed
    /// size.
    ///
    /// The absolute value.
    ///
    ///
    /// # How it fits
    ///
    /// Solvers use this to compare step sizes; use [`crate::Float::is_finite`] to reject invalid
    /// numeric values first. [`crate::Float::sqrt`] is another non-negative-result operation with
    /// a different domain. Background reading:
    /// [absolute-value](https://en.wikipedia.org/wiki/Absolute_value).
    ///
    #[must_use]
    fn abs(self) -> Self;
    /// Finds a number whose square is the input. Use it when a calculation needs a square root.
    ///
    /// The square root (libm).
    ///
    ///
    /// # How it fits
    ///
    /// [`crate::state::state`] uses this to turn squared sound speed into speed. Use
    /// [`crate::Float::is_finite`] when checking a directly computed result. Background reading:
    /// [square-root](https://en.wikipedia.org/wiki/Square_root).
    ///
    #[must_use]
    fn sqrt(self) -> Self;
    /// Raises the constant e to the power you give. Use it to convert a natural logarithm back to
    /// a value.
    ///
    /// `e` raised to the power `self` (libm).
    ///
    ///
    /// # How it fits
    ///
    /// Use [`crate::Float::ln`] for the inverse operation and [`crate::Float::exp_m1`] for a
    /// small difference from one. [`crate::ideal::alpha0`] uses stable exponential forms
    /// internally. Background reading: [exponential
    /// function](https://en.wikipedia.org/wiki/Exponential_function).
    ///
    #[must_use]
    fn exp(self) -> Self;
    /// Finds how far an exponential is above one. Use it for small inputs where direct
    /// subtraction loses useful digits.
    ///
    /// `e^self - 1`, exact also for small `self` (libm).
    ///
    ///
    /// # How it fits
    ///
    /// Use [`crate::Float::exp`] when the full exponential is needed. [`crate::ideal::alpha0`]
    /// and [`crate::ideal::sinh_cosh_terms`] use this small-difference form. Background reading:
    /// [cancellation](https://en.wikipedia.org/wiki/Catastrophic_cancellation).
    ///
    #[must_use]
    fn exp_m1(self) -> Self;
    /// Finds a natural logarithm. Use it when your model expresses ratios on a logarithmic scale.
    ///
    /// The natural logarithm (libm).
    ///
    ///
    /// # How it fits
    ///
    /// Use [`crate::Float::exp`] for the inverse operation. Use [`crate::Float::ln_1p`] when your
    /// input is naturally expressed as one plus a small change. Background reading: [natural
    /// logarithm](https://en.wikipedia.org/wiki/Natural_logarithm).
    ///
    #[must_use]
    fn ln(self) -> Self;
    /// Finds the natural logarithm of one plus a number. Use it for small changes from one to
    /// preserve useful digits.
    ///
    /// `ln(1 + self)`, exact also for small `self` (libm).
    ///
    ///
    /// # How it fits
    ///
    /// Use [`crate::Float::ln`] for a general positive value. [`crate::state::state`] uses this
    /// small-change form for the fugacity coefficient near ideal-gas behavior. Background
    /// reading: [cancellation](https://en.wikipedia.org/wiki/Catastrophic_cancellation).
    ///
    #[must_use]
    fn ln_1p(self) -> Self;
    /// Raises a number to a real power. Use it for a model term with a non-integer exponent.
    ///
    /// `self` raised to the real power `y` (libm `pow`; `pow(0, 0) = 1`, `pow(0, y > 0) = 0`).
    ///
    ///
    /// # How it fits
    ///
    /// Use [`crate::Float::powi`] for a non-negative integer exponent. The residual evaluators
    /// such as [`crate::residual::power_terms`] use real powers for temperature dependence.
    /// Background reading: [exponentiation](https://en.wikipedia.org/wiki/Exponentiation).
    ///
    #[must_use]
    fn powf(self, y: Self) -> Self;
    /// Multiplies two numbers and adds a third with one rounding step. Use it when this rounding
    /// rule is required by your calculation.
    ///
    /// `self * a + b` with one rounding (libm `fma`).
    ///
    ///
    /// # How it fits
    ///
    /// Use [`crate::Float::is_finite`] to check the numeric result.
    /// [`crate::fluid::Derivs::plus`] uses ordinary field addition instead of this fused
    /// operation. Background reading: [fused
    /// multiply-add](https://en.wikipedia.org/wiki/Multiply%E2%80%93accumulate_operation).
    ///
    #[must_use]
    fn mul_add(self, a: Self, b: Self) -> Self;
    /// Checks whether a number is finite. Use it to detect overflow or an invalid numeric result.
    ///
    /// True when the value is neither infinite nor NaN.
    ///
    ///
    /// # How it fits
    ///
    /// [`crate::fluid::Fluid::check`] combines finite checks with physical-constant domain rules.
    /// Use [`crate::Float::abs`] when a valid number's magnitude is needed. Background reading:
    /// [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
    ///
    #[must_use]
    fn is_finite(self) -> bool;
    /// Converts a non-negative whole number to the type used by your calculation. Use it for
    /// counts or integer exponents.
    ///
    /// The value of an integer as this type (exact for `k < 2^24`).
    ///
    ///
    /// # How it fits
    ///
    /// Use [`crate::Float::from_f64`] for non-integer constants. [`crate::Float::powi`] accepts
    /// the integer exponent directly without this conversion. Background reading:
    /// [rounding](https://en.wikipedia.org/wiki/Rounding).
    ///
    #[must_use]
    fn from_u32(k: u32) -> Self;

    /// Raises a number to a non-negative whole-number power. Use it for integer powers in model
    /// terms.
    ///
    /// `self` raised to the integer power `k` by `k` multiplications in order:
    /// `r = 1; repeat k times: r = r * self`. `powi(x, 0) = 1`, also for `x = 0`.
    ///
    ///
    /// # How it fits
    ///
    /// Use [`crate::Float::powf`] for a general real exponent. [`crate::residual::power_terms`]
    /// uses bounded integer density powers. Background reading:
    /// [exponentiation](https://en.wikipedia.org/wiki/Exponentiation).
    ///
    #[must_use]
    fn powi(self, k: u32) -> Self {
        let mut r = Self::ONE;
        for _ in 0..k {
            r = r * self;
        }
        r
    }
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $pi:expr, $from:path, $to:path, $sqrt:path, $expm1:path, $exp:path,
     $ln:path, $ln1p:path, $pow:path, $fma:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const PI: Self = $pi;
            const EPSILON: Self = <$t>::EPSILON;
            const MAX: Self = <$t>::MAX;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                $from(v)
            }
            #[inline]
            fn to_f64(self) -> f64 {
                $to(self)
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn exp(self) -> Self {
                $exp(self)
            }
            #[inline]
            fn exp_m1(self) -> Self {
                $expm1(self)
            }
            #[inline]
            fn ln(self) -> Self {
                $ln(self)
            }
            #[inline]
            fn ln_1p(self) -> Self {
                $ln1p(self)
            }
            #[inline]
            fn powf(self, y: Self) -> Self {
                $pow(self, y)
            }
            #[inline]
            fn mul_add(self, a: Self, b: Self) -> Self {
                $fma(self, a, b)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
            #[inline]
            fn from_u32(k: u32) -> Self {
                $from(f64::from(k))
            }
        }
    };
}

/// The `f32` nearest to `v` (IEEE 754 round to nearest, even on a tie).
fn f32_from_f64(v: f64) -> f32 {
    let bits = v.to_bits();
    let sign = u32::from(v.is_sign_negative()) << 31;
    let exponent = (bits >> 52) & 0x7ff;
    let fraction = bits & 0x000f_ffff_ffff_ffff;
    if exponent == 0x7ff {
        // Keep the high payload bits and quiet NaNs, as with a narrowing cast.
        let payload = u32::try_from(fraction >> 29).unwrap_or_default();
        let quiet = if fraction == 0 { 0 } else { 0x0040_0000 };
        return f32::from_bits(sign | 0x7f80_0000 | payload | quiet);
    }
    if exponent > 1150 {
        return f32::from_bits(sign | 0x7f80_0000);
    }
    if exponent < 873 {
        return f32::from_bits(sign);
    }
    // A normal f64 has 53 significand bits. Discard 29 for a normal
    // f32, or more for a subnormal; the exponent bounds keep shifts <= 53.
    let significand = fraction | (1 << 52);
    let shift = if exponent < 897 { 926 - exponent } else { 29 };
    let retained = significand >> shift;
    let discarded = significand & ((1 << shift) - 1);
    let halfway = 1 << (shift - 1);
    let round_up = discarded > halfway || (discarded == halfway && retained & 1 != 0);
    let rounded = retained + u64::from(round_up);
    // Include the hidden bit in the addition, so rounding carries into the
    // exponent at normal/subnormal boundaries and at overflow alike.
    let biased = exponent.saturating_sub(897) << 23;
    let magnitude = u32::try_from(biased + rounded).unwrap_or_default();
    f32::from_bits(sign | magnitude)
}

/// The identity: the `f64` value itself.
fn f64_from_f64(v: f64) -> f64 {
    v
}

impl_float!(
    f32,
    u32,
    core::f32::consts::PI,
    f32_from_f64,
    f64::from,
    libm::sqrtf,
    libm::expm1f,
    libm::expf,
    libm::logf,
    libm::log1pf,
    libm::powf,
    libm::fmaf
);
impl_float!(
    f64,
    u64,
    core::f64::consts::PI,
    f64_from_f64,
    f64_from_f64,
    libm::sqrt,
    libm::expm1,
    libm::exp,
    libm::log,
    libm::log1p,
    libm::pow,
    libm::fma
);

#[cfg(test)]
mod tests {
    use super::Float;

    fn same<T: Float>(a: T, b: T) -> bool {
        a.to_f64().to_bits() == b.to_f64().to_bits()
    }

    #[test]
    fn libm_functions_are_used() {
        assert!(same(Float::sqrt(4.0_f64), 2.0));
        assert!(same(Float::exp_m1(0.0_f32), 0.0));
        assert!(same(Float::powf(2.0_f64, 3.0), 8.0));
        assert!(same(Float::powf(0.0_f64, 0.0), 1.0));
        assert!(same(Float::powf(0.0_f32, 0.5), 0.0));
        assert!(same(Float::powi(3.0_f64, 3), 27.0));
        assert!(same(Float::powi(0.0_f32, 0), 1.0));
        assert!(same(<f32 as Float>::from_u32(7), 7.0));
        assert!(same(Float::ln(1.0_f64), 0.0));
        assert!(same(Float::exp(0.0_f32), 1.0));
        assert!(same(Float::ln_1p(0.0_f64), 0.0));
        assert!(same(Float::mul_add(2.0_f64, 3.0, 1.0), 7.0));
        assert!(same(Float::mul_add(0.5_f32, 4.0, -2.0), 0.0));
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert!(same(Float::abs(-2.5_f32), 2.5));
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert!(same(<f32 as Float>::from_f64(0.1), 0.1_f32));
        assert!(same(<f64 as Float>::from_f64(0.1), 0.1_f64));
        assert!(same(<f32 as Float>::to_f64(0.5_f32), 0.5));
        assert!(!Float::is_finite(f64::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert!(same(<f64 as Float>::MAX, f64::MAX));
        assert!(same(<f32 as Float>::EPSILON, f32::EPSILON));
        assert!(same(<f64 as Float>::TWO * <f64 as Float>::HALF, 1.0));
        assert!(same(
            <f64 as Float>::ONE + <f64 as Float>::ZERO,
            <f64 as Float>::ONE
        ));
        assert!(same(<f64 as Float>::PI, core::f64::consts::PI));
    }
}
