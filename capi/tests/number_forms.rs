//! Numeric C forms are generated from the shared index.
use std::{fs, path::Path};

#[test]
fn every_indexed_c_form_exists_or_has_a_documented_reason() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let index = fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let header = fs::read_to_string(root.join("capi/include/ricemath_helmholtz.h")).unwrap();
    let page = fs::read_to_string(root.join("docs/c-api.md")).unwrap();
    for row in index.lines().skip(1) {
        let cells: Vec<_> = row.split('\t').collect();
        let name = cells[1];
        let base = format!("rm_helmholtz_{name}(");
        for (column, suffix) in [(3, "f32"), (5, "ratio"), (6, "i64")] {
            if cells[column] == "-" {
                continue;
            }
            let form = format!("rm_helmholtz_{name}_{suffix}(");
            assert!(
                header.contains(&form)
                    || (!header.contains(&base) && page.contains(&format!("`{name}`"))),
                "missing {form}"
            );
        }
    }
}

use ricemath_helmholtz_capi::{
    RM_HELMHOLTZ_INVALID_INPUT, RM_HELMHOLTZ_NULL_POINTER, RmHelmholtzErrorDetail, RmRatio,
    rm_helmholtz_water_viscosity_f32, rm_helmholtz_water_viscosity_i64,
    rm_helmholtz_water_viscosity_ratio,
};

#[test]
fn rounded_forms_refuse_lost_integers_and_zero_denominators_without_writing_output() {
    let mut out = -7.0;
    let mut detail = core::mem::MaybeUninit::<RmHelmholtzErrorDetail>::uninit();
    for numerator in [9_007_199_254_740_993_i64, -9_007_199_254_740_993_i64] {
        // SAFETY: out and detail are live, writable and disjoint.
        let code = unsafe {
            rm_helmholtz_water_viscosity_i64(numerator, 998, &raw mut out, detail.as_mut_ptr())
        };
        assert_eq!(code, 256 + RM_HELMHOLTZ_INVALID_INPUT);
        assert_eq!(out, -7.0);
        // SAFETY: the call wrote detail on failure.
        let report = unsafe { detail.assume_init() };
        assert_eq!(report.code, code);
        assert_eq!(report.field[0], 116); // t
        for (num, den) in [(numerator, 1), (numerator, -1)] {
            // SAFETY: out is live and writable; null detail is permitted.
            let code = unsafe {
                rm_helmholtz_water_viscosity_ratio(
                    RmRatio { num, den },
                    RmRatio { num: 998, den: 1 },
                    &raw mut out,
                    core::ptr::null_mut(),
                )
            };
            assert_eq!(code, 256 + RM_HELMHOLTZ_INVALID_INPUT);
            assert_eq!(out, -7.0);
        }
    }
    // SAFETY: output is live; null detail is permitted.
    let code = unsafe {
        rm_helmholtz_water_viscosity_ratio(
            RmRatio { num: 5963, den: 20 },
            RmRatio { num: 998, den: 0 },
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 512 + RM_HELMHOLTZ_INVALID_INPUT);
    assert_eq!(out, -7.0);
}

#[test]
fn f32_overflow_is_an_error_and_leaves_output_unchanged() {
    let above_range = "3.5e38".parse::<f32>().unwrap();
    assert!(above_range.is_infinite());
    let mut out = -7.0;
    // SAFETY: output is live and disjoint; null detail is permitted.
    let code = unsafe {
        rm_helmholtz_water_viscosity_f32(above_range, 998.0, &raw mut out, core::ptr::null_mut())
    };
    assert_eq!(code, 256 + RM_HELMHOLTZ_INVALID_INPUT);
    assert_eq!(out, -7.0);
}

#[test]
fn numeric_forms_check_required_nulls_before_numeric_conversion() {
    // SAFETY: null required output is rejected before dereferencing; null detail is permitted.
    let code = unsafe {
        rm_helmholtz_water_viscosity_ratio(
            RmRatio { num: 1, den: 0 },
            RmRatio { num: 998, den: 1 },
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 768 + RM_HELMHOLTZ_NULL_POINTER);
}

#[test]
fn ratio_forms_validate_model_fields_before_converting_scalars() {
    use ricemath_helmholtz_capi::{RmHelmholtzDerivs, RmHelmholtzIdeal, rm_helmholtz_alpha0_ratio};
    let ideal = RmHelmholtzIdeal {
        a1: 0.0,
        a2: 0.0,
        c: f64::NAN,
        power: core::ptr::null(),
        power_len: 0,
        planck: core::ptr::null(),
        planck_len: 0,
    };
    let mut out = core::mem::MaybeUninit::<RmHelmholtzDerivs<f64>>::uninit();
    let mut detail = core::mem::MaybeUninit::<RmHelmholtzErrorDetail>::uninit();
    // SAFETY: input model is live and outputs are disjoint and writable.
    let code = unsafe {
        rm_helmholtz_alpha0_ratio(
            &raw const ideal,
            RmRatio { num: 1, den: 0 },
            RmRatio { num: 1, den: 1 },
            out.as_mut_ptr(),
            detail.as_mut_ptr(),
        )
    };
    assert_eq!(code, 256 + RM_HELMHOLTZ_INVALID_INPUT);
    // SAFETY: the failed call initialized the detail record.
    let report = unsafe { detail.assume_init() };
    assert_eq!(report.field[0], 99); // c
}

#[test]
fn ratios_with_signed_denominators_and_representable_large_integers_match_plain_calls() {
    use ricemath_helmholtz_capi::rm_helmholtz_water_viscosity;
    for temperature in [
        2_147_483_647_i64,
        9_007_199_254_740_992,
        9_007_199_254_740_994,
        i64::MIN,
    ] {
        let real = temperature.to_string().parse::<f64>().unwrap();
        let mut expected = -7.0;
        let mut actual = -7.0;
        // SAFETY: both outputs are separate, live and writable; null detail is allowed.
        let plain = unsafe {
            rm_helmholtz_water_viscosity(real, 998.0, &raw mut expected, core::ptr::null_mut())
        };
        // SAFETY: output is live and writable; null detail is allowed.
        let exact = unsafe {
            rm_helmholtz_water_viscosity_i64(
                temperature,
                998,
                &raw mut actual,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(plain, exact);
        assert_eq!(expected.to_bits(), actual.to_bits());
    }
    let mut expected = -7.0;
    let mut actual = -7.0;
    // SAFETY: output is live and writable; null detail is allowed.
    let plain = unsafe {
        rm_helmholtz_water_viscosity(298.15, 998.0, &raw mut expected, core::ptr::null_mut())
    };
    // SAFETY: output is live and writable; null detail is allowed.
    let ratio = unsafe {
        rm_helmholtz_water_viscosity_ratio(
            RmRatio {
                num: -11_926,
                den: -40,
            },
            RmRatio { num: 1996, den: 2 },
            &raw mut actual,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(plain, ratio);
    assert_eq!(expected.to_bits(), actual.to_bits());
}
