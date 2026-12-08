//! Boundary regressions for the seventh mutation group: `f32` narrowing at the
//! normal/subnormal exponent limit and the sign bit of the special values.
use ricemath_helmholtz::Float;

fn narrow(v: f64) -> u32 {
    <f32 as Float>::from_f64(v).to_bits()
}

/// Given f64 values at the smallest normal `f32` (f64 exponent field 897), when narrowed,
/// then the bits are the exact IEEE 754 round-to-nearest-even results of both signs.
#[test]
fn narrowing_at_the_smallest_normal_exponent() {
    let min_normal = 2.0_f64.powi(-126);
    let ulp = 2.0_f64.powi(-149);
    for (wide, bits) in [
        (min_normal, 0x0080_0000_u32),
        (min_normal + ulp, 0x0080_0001),
        // Exact tie between 0x0080_0000 and 0x0080_0001: the even significand.
        (min_normal + ulp / 2.0, 0x0080_0000),
        // Exact tie between 0x0080_0001 and 0x0080_0002: the even significand.
        (min_normal + 3.0 * ulp / 2.0, 0x0080_0002),
        // Largest subnormal plus half an ulp carries into the smallest normal.
        (min_normal - ulp / 2.0, 0x0080_0000),
        (min_normal - ulp, 0x007f_ffff),
    ] {
        assert_eq!(narrow(wide), bits, "{wide:e}");
        assert_eq!(narrow(-wide), bits | 0x8000_0000, "-{wide:e}");
    }
}

/// Given infinities, overflowing values and negative values, when narrowed, then the sign
/// bit is set once and the exponent field is all ones only for the special values.
#[test]
fn narrowing_sets_sign_and_exponent_bits_once() {
    let max_f32 = f64::from(f32::MAX);
    for (wide, bits) in [
        (f64::INFINITY, 0x7f80_0000_u32),
        (f64::NEG_INFINITY, 0xff80_0000),
        (f64::MAX, 0x7f80_0000),
        (-f64::MAX, 0xff80_0000),
        (max_f32, 0x7f7f_ffff),
        (-max_f32, 0xff7f_ffff),
        (-1.0, 0xbf80_0000),
        (-0.0, 0x8000_0000),
        (-f64::MIN_POSITIVE, 0x8000_0000),
    ] {
        assert_eq!(narrow(wide), bits, "{wide:e}");
    }
    let nan = narrow(-f64::NAN);
    assert_eq!(nan & 0xff80_0000, 0xff80_0000);
    assert_ne!(nan & 0x0040_0000, 0);
}
