//! Boundary checks for the f32 narrowing that sits behind the entries in
//! `docs/mutants/10-virial-flash.md`.
use ricemath_helmholtz::Float;

fn narrow(v: f64) -> u32 {
    <f32 as Float>::from_f64(v).to_bits()
}

/// Given NaN and infinity, when narrowed, then sign, quiet bit and payload match a cast.
#[test]
fn special_values_match_the_native_cast() {
    for bits in [
        0x7ff0_0000_0000_0000_u64,
        0xfff0_0000_0000_0000,
        0x7ff8_0000_0000_0000,
        0x7ff0_0000_2000_0000,
        0xfff8_0000_0000_0001,
        0x7fff_ffff_ffff_ffff,
    ] {
        let v = f64::from_bits(bits);
        assert_eq!(narrow(v), (v as f32).to_bits(), "bits {bits:#x}");
    }
}

/// Given values at the exponent bounds and rounding ties, when narrowed, then bits equal a cast.
#[test]
fn boundaries_match_the_native_cast() {
    for bits in [
        0x3680_0000_0000_0000_u64,
        0x36a0_0000_0000_0000,
        0x3810_0000_0000_0000,
        0x380f_ffff_ffff_ffff,
        0x47ef_ffff_e000_0000,
        0x47ef_ffff_f000_0000,
        0x47f0_0000_0000_0000,
        0x3ff0_0000_1000_0000,
        0x3ff0_0000_3000_0000,
    ] {
        for signed in [bits, bits | (1 << 63)] {
            let v = f64::from_bits(signed);
            assert_eq!(narrow(v), (v as f32).to_bits(), "bits {signed:#x}");
        }
    }
}
