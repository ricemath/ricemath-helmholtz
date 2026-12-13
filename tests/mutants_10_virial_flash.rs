//! Boundary checks for the f32 narrowing that sits behind the entries in
//! `docs/mutants/10-virial-flash.md`.
use ricemath_helmholtz::Float;

fn narrow(v: f64) -> u32 {
    <f32 as Float>::from_f64(v).to_bits()
}

/// Given NaN, infinity, bounds and rounding ties, when narrowed, then the bits are the exact f32 ones.
#[test]
fn narrowing_gives_the_exact_bits() {
    let cases: [(u64, u32); 15] = [
        (0x7ff0_0000_0000_0000, 0x7f80_0000),
        (0x7ff8_0000_0000_0000, 0x7fc0_0000),
        (0x7ff0_0000_2000_0000, 0x7fc0_0001),
        (0x7fff_ffff_ffff_ffff, 0x7fff_ffff),
        (0x3680_0000_0000_0000, 0x0000_0000),
        (0x36a0_0000_0000_0000, 0x0000_0001),
        (0x3810_0000_0000_0000, 0x0080_0000),
        (0x380f_ffff_ffff_ffff, 0x0080_0000),
        (0x47ef_ffff_e000_0000, 0x7f7f_ffff),
        (0x47ef_ffff_f000_0000, 0x7f80_0000),
        (0x47f0_0000_0000_0000, 0x7f80_0000),
        (0x3ff0_0000_1000_0000, 0x3f80_0000),
        (0x3ff0_0000_3000_0000, 0x3f80_0002),
        (0x3ff0_0000_0000_0000, 0x3f80_0000),
        (0x0000_0000_0000_0000, 0x0000_0000),
    ];
    for (bits, expected) in cases {
        assert_eq!(narrow(f64::from_bits(bits)), expected, "bits {bits:#x}");
        assert_eq!(
            narrow(f64::from_bits(bits | (1 << 63))),
            expected | 0x8000_0000,
            "negative bits {bits:#x}"
        );
    }
}
