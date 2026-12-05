//! Bit-level regression coverage for narrowing conversions.

use ricemath_helmholtz::Float;

#[test]
fn narrowing_preserves_exact_values_and_rounds_midpoints_to_even() {
    // Given adjacent finite f32 values, when their f64 midpoint and its neighbors
    // are narrowed, then ties select the even significand and neighbors select
    // the nearest value, including subnormal and exponent transitions.
    for exponent in 0..255_u32 {
        for fraction in [0, 1, 2, 0x003f_ffff, 0x007f_fffe] {
            let lower_bits = (exponent << 23) | fraction;
            let lower = f32::from_bits(lower_bits);
            let upper = f32::from_bits(lower_bits + 1);
            let midpoint = f64::from(lower).midpoint(f64::from(upper));
            let tie = if lower_bits & 1 == 0 {
                lower_bits
            } else {
                lower_bits + 1
            };
            for sign in [0, 0x8000_0000] {
                let signed = |value: f64| if sign == 0 { value } else { -value };
                for (value, expected) in [
                    (f64::from(lower), lower_bits),
                    (f64::from(upper), lower_bits + 1),
                    (f64::from_bits(midpoint.to_bits() - 1), lower_bits),
                    (midpoint, tie),
                    (f64::from_bits(midpoint.to_bits() + 1), lower_bits + 1),
                ] {
                    assert_eq!(
                        <f32 as Float>::from_f64(signed(value)).to_bits(),
                        expected | sign,
                        "input: {value:e}, sign: {sign:x}"
                    );
                }
            }
        }
    }
}

#[test]
fn narrowing_handles_signed_zero_underflow_overflow_and_nonfinite_values() {
    // Given representational limits, when narrowing, then zero retains its sign,
    // overflow produces infinity, and infinities and NaNs remain nonfinite.
    let largest = f64::from(f32::MAX);
    let preceding = f64::from(f32::from_bits(f32::MAX.to_bits() - 1));
    let overflow_tie = largest + (largest - preceding) * 0.5;
    for sign in [0, 0x8000_0000] {
        let signed = |value: f64| if sign == 0 { value } else { -value };
        for (value, expected) in [
            (0.0, 0),
            (f64::MIN_POSITIVE, 0),
            (f64::from_bits(1), 0),
            (largest, f32::MAX.to_bits()),
            (
                f64::from_bits(overflow_tie.to_bits() - 1),
                f32::MAX.to_bits(),
            ),
            (overflow_tie, f32::INFINITY.to_bits()),
            (f64::MAX, f32::INFINITY.to_bits()),
            (f64::INFINITY, f32::INFINITY.to_bits()),
        ] {
            assert_eq!(
                <f32 as Float>::from_f64(signed(value)).to_bits(),
                expected | sign
            );
        }
        for payload in [1, 1 << 29, 0x000f_ffff_ffff_ffff] {
            let nan = signed(f64::from_bits(0x7ff0_0000_0000_0000 | payload));
            let converted = <f32 as Float>::from_f64(nan);
            assert!(converted.is_nan());
            assert_eq!(converted.to_bits() & 0x8000_0000, sign);
            assert_ne!(converted.to_bits() & 0x0040_0000, 0);
        }
    }
}
