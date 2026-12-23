//! Given the optional `_propagate` exports, they match the reference, the Rust forms and the
//! error and note rules of the C layout.
use core::mem::{offset_of, size_of};
use core::ptr;
use ricemath_helmholtz::ancillary::{ancillary_liquid_density, ancillary_pressure};
use ricemath_helmholtz::{
    water_conductivity, water_melting::IceForm, water_melting::melting_pressure, water_viscosity,
};
use ricemath_helmholtz_capi::uncertain::*;
use ricemath_helmholtz_capi::*;

type Term = RmHelmholtzAncillaryTerm<f64>;
const TERMS: [Term; 3] = [
    Term { n: -4.0, t: 1.5 },
    Term { n: 1.25, t: 2.5 },
    Term { n: 0.75, t: 1.75 },
];
const TC: f64 = 250.0;
const XC: f64 = 2.0e6;
const SENTINEL: RmMeasuredOut<f64> = RmMeasuredOut {
    value: -1.5,
    std_dev: -2.5,
    note: -3,
};

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs().max(1e-300)
}

/// One ancillary call with the sentinel in `out` and `grad`; returns status, output, gradient.
macro_rules! anc {
    ($f:ident, $crit:expr, $t:expr, $u:expr) => {{
        let (t, u) = ([$t], [$u]);
        let mut out = SENTINEL;
        let mut grad = -9.0_f64;
        // SAFETY: local arrays and outputs are valid and disjoint; null detail and table are allowed.
        let code = unsafe {
            $f(
                TERMS.as_ptr(),
                TERMS.len(),
                TC,
                $crit,
                t.as_ptr(),
                u.as_ptr(),
                ptr::null(),
                &raw mut out,
                &raw mut grad,
                ptr::null_mut(),
            )
        };
        (code, out, grad)
    }};
}

// Scenario: Propagation reference replay (ancillary rows, double precision).
#[test]
fn reference_replay_ancillary() {
    let text = include_str!("../../tests/data/uncertain_reference.tsv");
    let mut rows = 0;
    for line in text.lines().filter(|l| l.starts_with("anc\t")) {
        let f: Vec<&str> = line.split('\t').collect();
        let n = |i: usize| f[i].parse::<f64>().unwrap();
        let (t, u, g, want) = (n(2), n(3), n(4), n(5));
        let (code, out, grad) = match f[1] {
            "ancillary_pressure" => anc!(rm_helmholtz_ancillary_pressure_propagate, XC, t, u),
            "ancillary_pressure_dt" => {
                anc!(rm_helmholtz_ancillary_pressure_dt_propagate, XC, t, u)
            }
            "ancillary_liquid_density" => {
                anc!(rm_helmholtz_ancillary_liquid_density_propagate, XC, t, u)
            }
            "ancillary_liquid_density_dt" => {
                anc!(rm_helmholtz_ancillary_liquid_density_dt_propagate, XC, t, u)
            }
            "ancillary_vapor_density" => {
                anc!(rm_helmholtz_ancillary_vapor_density_propagate, XC, t, u)
            }
            "ancillary_vapor_density_dt" => {
                anc!(rm_helmholtz_ancillary_vapor_density_dt_propagate, XC, t, u)
            }
            "surface_tension" => {
                let (t, u) = ([t], [u]);
                let mut out = SENTINEL;
                let mut grad = 0.0;
                // SAFETY: valid local arrays and outputs.
                let code = unsafe {
                    rm_helmholtz_surface_tension_propagate(
                        TERMS.as_ptr(),
                        3,
                        TC,
                        t.as_ptr(),
                        u.as_ptr(),
                        ptr::null(),
                        &raw mut out,
                        &raw mut grad,
                        ptr::null_mut(),
                    )
                };
                (code, out, grad)
            }
            _ => {
                let (t, u) = ([t], [u]);
                let mut out = SENTINEL;
                let mut grad = 0.0;
                // SAFETY: valid local arrays and outputs.
                let code = unsafe {
                    rm_helmholtz_surface_tension_dt_propagate(
                        TERMS.as_ptr(),
                        3,
                        TC,
                        t.as_ptr(),
                        u.as_ptr(),
                        ptr::null(),
                        &raw mut out,
                        &raw mut grad,
                        ptr::null_mut(),
                    )
                };
                (code, out, grad)
            }
        };
        assert_eq!(code, 0, "{line}");
        assert!(rel(out.std_dev, want) < 1e-9, "{line}: {}", out.std_dev);
        assert!(rel(grad, g) < 1e-9, "{line}: {grad}");
        rows += 1;
    }
    assert_eq!(rows, 48);
}

// Scenario: Propagation reference replay (water rows) and nominal bits against the plain API.
#[test]
fn reference_replay_water() {
    let text = include_str!("../../tests/data/uncertain_reference.tsv");
    let mut rows = 0;
    for line in text.lines().filter(|l| l.starts_with("wat\t")) {
        let f: Vec<&str> = line.split('\t').collect();
        let n = |i: usize| f[i].parse::<f64>().unwrap();
        let (t, u, g, want) = ([n(2)], [n(3)], n(4), n(5));
        let mut out = SENTINEL;
        let mut grad = 0.0;
        let ice = ["Ih", "III", "V", "VI", "VII"]
            .iter()
            .position(|s| f[1].ends_with(&format!("_{s}")));
        // SAFETY: valid local arrays and outputs; null table and detail are allowed.
        let code = match ice {
            Some(k) => {
                let k = i32::try_from(k).unwrap();
                // SAFETY: as above.
                unsafe {
                    rm_helmholtz_melting_pressure_propagate(
                        k,
                        t.as_ptr(),
                        u.as_ptr(),
                        ptr::null(),
                        &raw mut out,
                        &raw mut grad,
                        ptr::null_mut(),
                    )
                }
            }
            // SAFETY: as above.
            None => unsafe {
                rm_helmholtz_sublimation_pressure_propagate(
                    t.as_ptr(),
                    u.as_ptr(),
                    ptr::null(),
                    &raw mut out,
                    &raw mut grad,
                    ptr::null_mut(),
                )
            },
        };
        assert_eq!(code, 0, "{line}");
        assert!(rel(out.std_dev, want) < 1e-9, "{line}");
        assert!(rel(grad, g) < 1e-9, "{line}");
        if let Some(k) = ice {
            let form = [
                IceForm::Ih,
                IceForm::III,
                IceForm::V,
                IceForm::VI,
                IceForm::VII,
            ][k];
            assert_eq!(
                out.value.to_bits(),
                melting_pressure(form, t[0]).unwrap().to_bits()
            );
        }
        rows += 1;
    }
    assert_eq!(rows, 36);
}

// Scenario: Correlated and exact inputs. Variance is the full gradient sum.
#[test]
fn correlated_and_exact_inputs() {
    let x = [400.0, 900.0];
    let call = |s: [f64; 2], r: Option<[f64; 4]>, want_grad: bool| {
        let mut out = SENTINEL;
        let mut grad = [0.0_f64; 2];
        let corr = r.as_ref().map_or(ptr::null(), |r| r.as_ptr());
        let g = if want_grad {
            grad.as_mut_ptr()
        } else {
            ptr::null_mut()
        };
        // SAFETY: valid local arrays and outputs; null detail is allowed.
        let code = unsafe {
            rm_helmholtz_water_viscosity_propagate(
                x.as_ptr(),
                s.as_ptr(),
                corr,
                &raw mut out,
                g,
                ptr::null_mut(),
            )
        };
        (code, out, grad)
    };
    let (c, ind, g) = call([0.5, 2.0], None, true);
    assert_eq!(c, 0);
    assert_eq!(
        ind.value.to_bits(),
        water_viscosity(400.0_f64, 900.0).unwrap().to_bits()
    );
    let var = (g[0] * 0.5).powi(2) + (g[1] * 2.0).powi(2);
    assert!(rel(ind.std_dev, var.sqrt()) < 1e-12);
    // NULL acts as the identity.
    let (_, id, _) = call([0.5, 2.0], Some([1.0, 0.0, 0.0, 1.0]), false);
    assert_eq!(id.std_dev.to_bits(), ind.std_dev.to_bits());
    // Linked inputs: row-major table with r = 0.6.
    let (c, lk, _) = call([0.5, 2.0], Some([1.0, 0.6, 0.6, 1.0]), false);
    assert_eq!(c, 0);
    let var = (g[0] * 0.5).powi(2) + (g[1] * 2.0).powi(2) + 2.0 * 0.6 * g[0] * 0.5 * g[1] * 2.0;
    assert!(rel(lk.std_dev, var.sqrt()) < 1e-12);
    // All exact: zero deviation, gradient still given.
    let (c, ex, gx) = call([0.0, 0.0], None, true);
    assert_eq!(c, 0);
    assert_eq!(ex.std_dev, 0.0);
    assert!(gx[0] != 0.0 && gx[1] != 0.0);
    assert!(rel(gx[0], g[0]) < 1e-12);
}

// Scenario: Atomic propagation errors. Every output byte stays as it was.
#[test]
fn atomic_errors() {
    let (t, ok) = ([200.0], [0.5]);
    let run = |t: *const f64, u: *const f64, r: *const f64, out: *mut RmMeasuredOut<f64>| {
        let mut grad = -9.0_f64;
        // SAFETY: pointers are valid or null on purpose; the call must reject null ones.
        let code = unsafe {
            rm_helmholtz_ancillary_pressure_propagate(
                TERMS.as_ptr(),
                3,
                TC,
                XC,
                t,
                u,
                r,
                out,
                &raw mut grad,
                ptr::null_mut(),
            )
        };
        (code, grad)
    };
    let mut out = SENTINEL;
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        let u = [bad];
        let (code, grad) = run(t.as_ptr(), u.as_ptr(), ptr::null(), &raw mut out);
        assert_eq!(code, RM_HELMHOLTZ_BAD_STD_DEV + 256);
        assert_eq!(grad, -9.0);
        assert_eq!(out, SENTINEL);
    }
    let mut detail = core::mem::MaybeUninit::<RmHelmholtzErrorDetail>::uninit();
    let u = [-1.0];
    // SAFETY: valid inputs, outputs and detail.
    let code = unsafe {
        rm_helmholtz_ancillary_pressure_propagate(
            TERMS.as_ptr(),
            3,
            TC,
            XC,
            t.as_ptr(),
            u.as_ptr(),
            ptr::null(),
            &raw mut out,
            ptr::null_mut(),
            detail.as_mut_ptr(),
        )
    };
    // SAFETY: the call wrote the detail.
    let detail = unsafe { detail.assume_init() };
    assert_eq!(code, detail.code);
    assert_eq!(detail.field[0], i8::try_from(b's').unwrap());
    assert_eq!(detail.field[6], i8::try_from(b'v').unwrap());
    // NULL pointers.
    assert_eq!(
        run(ptr::null(), ok.as_ptr(), ptr::null(), &raw mut out).0,
        RM_HELMHOLTZ_NULL_POINTER
    );
    assert_eq!(
        run(t.as_ptr(), ptr::null(), ptr::null(), &raw mut out).0,
        RM_HELMHOLTZ_NULL_POINTER
    );
    assert_eq!(
        run(t.as_ptr(), ok.as_ptr(), ptr::null(), ptr::null_mut()).0,
        RM_HELMHOLTZ_NULL_POINTER
    );
    // Out of range nominal value: the plain error with the plain kind.
    let low = [-5.0];
    let (code, _) = run(low.as_ptr(), ok.as_ptr(), ptr::null(), &raw mut out);
    assert_eq!(code & 255, RM_HELMHOLTZ_INVALID_INPUT);
    // Bad correlation: a distinct new number.
    let r = [2.0];
    let (code, _) = run(t.as_ptr(), ok.as_ptr(), r.as_ptr(), &raw mut out);
    assert_eq!(code, RM_HELMHOLTZ_BAD_CORRELATION);
}

// Scenario: Atomic propagation errors (a jump leaves no available output).
#[test]
fn unavailable_output_is_an_error() {
    let mut out = SENTINEL;
    // The slope is infinite at t = t_crit.
    let terms = [Term { n: 1.0, t: 0.5 }];
    let (tc, u) = ([TC], [0.1]);
    // SAFETY: valid local arrays and outputs.
    let code = unsafe {
        rm_helmholtz_ancillary_liquid_density_propagate(
            terms.as_ptr(),
            1,
            TC,
            XC,
            tc.as_ptr(),
            u.as_ptr(),
            ptr::null(),
            &raw mut out,
            ptr::null_mut(),
            ptr::null_mut(),
        )
    };
    assert_eq!(code, RM_HELMHOLTZ_UNAVAILABLE);
    assert_eq!(out, SENTINEL);
    assert!(
        [
            RM_HELMHOLTZ_BAD_STD_DEV,
            RM_HELMHOLTZ_BAD_CORRELATION,
            RM_HELMHOLTZ_UNAVAILABLE
        ]
        .iter()
        .all(|k| *k > RM_HELMHOLTZ_UNKNOWN_ERROR)
    );
}

// Scenario: Limits and correlated corners; Partial jump and note encoding.
#[test]
fn near_limit_note_and_text() {
    let (code, out, _) = anc!(rm_helmholtz_ancillary_pressure_propagate, XC, 249.0, 1.0);
    assert_eq!(code, 0);
    assert_eq!(out.note, RM_HELMHOLTZ_NOTE_NEAR_LIMIT + 256);
    assert_eq!(
        out.value.to_bits(),
        ancillary_pressure(
            &[
                ricemath_helmholtz::AncillaryTerm { n: -4.0, t: 1.5 },
                ricemath_helmholtz::AncillaryTerm { n: 1.25, t: 2.5 },
                ricemath_helmholtz::AncillaryTerm { n: 0.75, t: 1.75 },
            ],
            TC,
            XC,
            249.0
        )
        .unwrap()
        .to_bits()
    );
    let (code, out, _) = anc!(rm_helmholtz_ancillary_pressure_propagate, XC, 200.0, 1.0);
    assert_eq!((code, out.note), (0, 0));
    let text = |n: i32| {
        // SAFETY: the function returns a static NUL-terminated text.
        unsafe { core::ffi::CStr::from_ptr(rm_helmholtz_note_text(n)) }
            .to_str()
            .unwrap()
            .to_owned()
    };
    assert_eq!(text(0), "no note");
    assert!(text(1 + 256 * 3).starts_with("near_limit"));
    assert!(text(2 + 256).starts_with("unavailable"));
    assert_eq!(text(3), "unknown note");
    assert_eq!(text(-1), "unknown note");
}

// Scenario: Shared measured layouts.
#[test]
fn frozen_layouts() {
    assert_eq!(size_of::<RmMeasuredOut<f64>>(), 24);
    assert_eq!(size_of::<RmMeasuredOut<f32>>(), 12);
    assert_eq!(offset_of!(RmMeasuredOut<f64>, std_dev), 8);
    assert_eq!(offset_of!(RmMeasuredOut<f64>, note), 16);
    assert_eq!(offset_of!(RmMeasuredOut<f32>, std_dev), 4);
    assert_eq!(offset_of!(RmMeasuredOut<f32>, note), 8);
}

// Scenario: Propagation reference replay, single precision: the value is the plain f32 result.
#[test]
fn single_precision_matches_plain_and_double() {
    let (x, s) = ([400.0_f32, 900.0], [0.5_f32, 2.0]);
    let mut out = RmMeasuredOut {
        value: 0.0_f32,
        std_dev: 0.0,
        note: -1,
    };
    let mut grad = [0.0_f32; 2];
    // SAFETY: valid local arrays and outputs.
    let code = unsafe {
        rm_helmholtz_water_conductivity_propagate_f32(
            x.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            &raw mut out,
            grad.as_mut_ptr(),
            ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(
        out.value.to_bits(),
        water_conductivity(400.0_f32, 900.0).unwrap().to_bits()
    );
    let (x64, s64) = ([400.0, 900.0], [0.5, 2.0]);
    let mut o64 = SENTINEL;
    // SAFETY: valid local arrays and outputs.
    let code = unsafe {
        rm_helmholtz_water_conductivity_propagate(
            x64.as_ptr(),
            s64.as_ptr(),
            ptr::null(),
            &raw mut o64,
            ptr::null_mut(),
            ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert!(rel(f64::from(out.std_dev), o64.std_dev) < 1e-6);
    // The liquid-density plain value of an f32 term list.
    let terms = [RmHelmholtzAncillaryTerm { n: 1.0_f32, t: 1.5 }];
    let (t, u) = ([200.0_f32], [0.5_f32]);
    let mut o = RmMeasuredOut {
        value: 0.0_f32,
        std_dev: 0.0,
        note: -1,
    };
    // SAFETY: valid local arrays and outputs.
    let code = unsafe {
        rm_helmholtz_ancillary_liquid_density_propagate_f32(
            terms.as_ptr(),
            1,
            250.0,
            300.0,
            t.as_ptr(),
            u.as_ptr(),
            ptr::null(),
            &raw mut o,
            ptr::null_mut(),
            ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    let core_terms = [ricemath_helmholtz::AncillaryTerm { n: 1.0_f32, t: 1.5 }];
    assert_eq!(
        o.value.to_bits(),
        ancillary_liquid_density(&core_terms, 250.0_f32, 300.0, 200.0)
            .unwrap()
            .to_bits()
    );
}
