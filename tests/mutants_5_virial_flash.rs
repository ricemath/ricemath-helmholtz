//! Bit-level narrowing and exact boundary regressions for the fifth mutation group.
use ricemath_helmholtz::Float;

#[test]
fn narrowing_preserves_nan_payload_and_quiets_signaling_nan() {
    // Given signed NaNs, when narrowed, then payload and quiet bits follow IEEE 754.
    for (wide, narrow) in [
        (0x7ff8_0000_2000_0000, 0x7fc0_0001),
        (0xfff8_0000_2000_0000, 0xffc0_0001),
        (0x7ff0_0000_2000_0000, 0x7fc0_0001),
        (0xfff0_0000_0000_0001, 0xffc0_0000),
    ] {
        assert_eq!(
            <f32 as Float>::from_f64(f64::from_bits(wide)).to_bits(),
            narrow
        );
    }
}

#[test]
fn narrowing_rounds_subnormal_normal_and_overflow_ties_to_even() {
    // Given exact binary ties, when narrowed, then the even significand is chosen.
    for (wide, narrow) in [
        (0.0, 0),
        (-0.0, 0x8000_0000),
        (libm::ldexp(1.0, -150), 0),
        (libm::ldexp(3.0, -150), 2),
        (libm::ldexp(1.0, -126), 0x0080_0000),
        (1.0 + libm::ldexp(1.0, -24), 0x3f80_0000),
        (1.0 + libm::ldexp(3.0, -24), 0x3f80_0002),
        (libm::ldexp(1.0, 128), 0x7f80_0000),
    ] {
        assert_eq!(<f32 as Float>::from_f64(wide).to_bits(), narrow);
    }
}
