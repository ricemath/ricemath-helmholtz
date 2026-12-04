//! Boundary checks of the C library: null pointers and error code packing.
use core::ptr;
use ricemath_helmholtz_capi::*;

#[test]
fn null_terms_gives_kind_4_at_index_0() {
    let mut out = 0.0_f64;
    let mut d = core::mem::MaybeUninit::<RmHelmholtzErrorDetail>::uninit();
    // SAFETY: terms is null and rejected before use; out and detail are live and disjoint.
    let code = unsafe {
        rm_helmholtz_surface_tension(ptr::null(), 0, 400.0, 300.0, &raw mut out, d.as_mut_ptr())
    };
    // SAFETY: the call above fully initialized the detail.
    let d = unsafe { d.assume_init() };
    assert_eq!(code, 260);
    assert_eq!(d.code, 260);
    assert_eq!(code & 255, 4);
}

#[test]
fn null_output_gives_kind_4_at_last_input() {
    let terms = [RmHelmholtzAncillaryTerm {
        n: 0.125_f64,
        t: 1.25,
    }];
    // SAFETY: terms is live for its length; out is null and rejected before use.
    let code = unsafe {
        rm_helmholtz_surface_tension(
            terms.as_ptr(),
            1,
            400.0,
            300.0,
            ptr::null_mut(),
            ptr::null_mut(),
        )
    };
    assert_eq!(code, 4 + 256 * 5);
}

#[test]
fn valid_call_matches_core() {
    let terms = [RmHelmholtzAncillaryTerm {
        n: 0.125_f64,
        t: 1.25,
    }];
    let core = [ricemath_helmholtz::AncillaryTerm {
        n: 0.125_f64,
        t: 1.25,
    }];
    let mut out = 0.0_f64;
    // SAFETY: all pointers are live, aligned and disjoint; detail is null.
    let status = unsafe {
        rm_helmholtz_surface_tension(
            terms.as_ptr(),
            1,
            400.0,
            300.0,
            &raw mut out,
            ptr::null_mut(),
        )
    };
    assert_eq!(status, 0);
    assert_eq!(
        out,
        ricemath_helmholtz::ancillary::surface_tension(&core, 400.0, 300.0).unwrap()
    );
}
