//! Given every in-scope measured export, both precisions agree with the `_propagate` form bit for
//! bit, keep plain bits for the value, report NULL pointers and run on four threads.
use core::ptr;
use ricemath_helmholtz_capi::uncertain::*;
use ricemath_helmholtz_capi::*;

type Term = RmHelmholtzAncillaryTerm<f64>;
type Term32 = RmHelmholtzAncillaryTerm<f32>;
const TERMS: [Term; 3] = [
    Term { n: -4.0, t: 1.5 },
    Term { n: 1.25, t: 2.5 },
    Term { n: 0.75, t: 1.75 },
];
const TERMS32: [Term32; 3] = [
    Term32 { n: -4.0, t: 1.5 },
    Term32 { n: 1.25, t: 2.5 },
    Term32 { n: 0.75, t: 1.75 },
];
const SENT: RmMeasuredOut<f64> = RmMeasuredOut {
    value: -1.5,
    std_dev: -2.5,
    note: -3,
};
const SENT32: RmMeasuredOut<f32> = RmMeasuredOut {
    value: -1.5,
    std_dev: -2.5,
    note: -3,
};

fn m(value: f64, std_dev: f64) -> RmMeasured<f64> {
    RmMeasured { value, std_dev }
}
fn m32(value: f32, std_dev: f32) -> RmMeasured<f32> {
    RmMeasured { value, std_dev }
}

macro_rules! anc_pair {
    ($name:ident, $u:ident, $p:ident, $u32:ident, $p32:ident, $crit:expr) => {
        // Scenario: Complete measured API, one ancillary or surface-tension export.
        #[test]
        fn $name() {
            let (t, s) = ([200.0_f64], [0.4_f64]);
            let (mut a, mut b) = (SENT, SENT);
            // SAFETY: valid local pointers; null detail is allowed.
            let ca = unsafe {
                $u(
                    TERMS.as_ptr(),
                    3,
                    250.0,
                    $crit,
                    m(t[0], s[0]),
                    &raw mut a,
                    ptr::null_mut(),
                )
            };
            // SAFETY: valid local arrays and output; null table and detail are allowed.
            let cb = unsafe {
                $p(
                    TERMS.as_ptr(),
                    3,
                    250.0,
                    $crit,
                    t.as_ptr(),
                    s.as_ptr(),
                    ptr::null(),
                    &raw mut b,
                    ptr::null_mut(),
                    ptr::null_mut(),
                )
            };
            assert_eq!((ca, cb), (0, 0));
            assert_eq!(a, b);
            let (t3, s3) = ([200.0_f32], [0.4_f32]);
            let (mut a3, mut b3) = (SENT32, SENT32);
            // SAFETY: as above, single precision.
            let ca = unsafe {
                $u32(
                    TERMS32.as_ptr(),
                    3,
                    250.0,
                    $crit,
                    m32(t3[0], s3[0]),
                    &raw mut a3,
                    ptr::null_mut(),
                )
            };
            // SAFETY: as above, single precision.
            let cb = unsafe {
                $p32(
                    TERMS32.as_ptr(),
                    3,
                    250.0,
                    $crit,
                    t3.as_ptr(),
                    s3.as_ptr(),
                    ptr::null(),
                    &raw mut b3,
                    ptr::null_mut(),
                    ptr::null_mut(),
                )
            };
            assert_eq!((ca, cb), (0, 0));
            assert_eq!(a3, b3);
            // SAFETY: a null `out` is the case under test.
            let c = unsafe {
                $u(
                    TERMS.as_ptr(),
                    3,
                    250.0,
                    $crit,
                    m(t[0], s[0]),
                    ptr::null_mut(),
                    ptr::null_mut(),
                )
            };
            assert_eq!(c, RM_HELMHOLTZ_NULL_POINTER);
        }
    };
}

anc_pair!(
    measured_pressure,
    rm_helmholtz_ancillary_pressure_u,
    rm_helmholtz_ancillary_pressure_propagate,
    rm_helmholtz_ancillary_pressure_f32_u,
    rm_helmholtz_ancillary_pressure_propagate_f32,
    2.0e6
);
anc_pair!(
    measured_pressure_dt,
    rm_helmholtz_ancillary_pressure_dt_u,
    rm_helmholtz_ancillary_pressure_dt_propagate,
    rm_helmholtz_ancillary_pressure_dt_f32_u,
    rm_helmholtz_ancillary_pressure_dt_propagate_f32,
    2.0e6
);
anc_pair!(
    measured_liquid,
    rm_helmholtz_ancillary_liquid_density_u,
    rm_helmholtz_ancillary_liquid_density_propagate,
    rm_helmholtz_ancillary_liquid_density_f32_u,
    rm_helmholtz_ancillary_liquid_density_propagate_f32,
    300.0
);
anc_pair!(
    measured_liquid_dt,
    rm_helmholtz_ancillary_liquid_density_dt_u,
    rm_helmholtz_ancillary_liquid_density_dt_propagate,
    rm_helmholtz_ancillary_liquid_density_dt_f32_u,
    rm_helmholtz_ancillary_liquid_density_dt_propagate_f32,
    300.0
);
anc_pair!(
    measured_vapor,
    rm_helmholtz_ancillary_vapor_density_u,
    rm_helmholtz_ancillary_vapor_density_propagate,
    rm_helmholtz_ancillary_vapor_density_f32_u,
    rm_helmholtz_ancillary_vapor_density_propagate_f32,
    300.0
);
anc_pair!(
    measured_vapor_dt,
    rm_helmholtz_ancillary_vapor_density_dt_u,
    rm_helmholtz_ancillary_vapor_density_dt_propagate,
    rm_helmholtz_ancillary_vapor_density_dt_f32_u,
    rm_helmholtz_ancillary_vapor_density_dt_propagate_f32,
    300.0
);

// Scenario: Both forms match, enhanced viscosity in double precision.
#[test]
fn water_viscosity_enhanced_f64() {
    let (v, s) = ([450.0_f64, 800.0, 1e-6, 1e-7], [0.5_f64, 4.0, 1e-8, 0.0]);
    let (mut a, mut b) = (SENT, SENT);
    // SAFETY: valid local pointers; null detail is allowed.
    let ca = unsafe {
        rm_helmholtz_water_viscosity_enhanced_u(
            m(v[0], s[0]),
            m(v[1], s[1]),
            m(v[2], s[2]),
            m(v[3], s[3]),
            &raw mut a,
            ptr::null_mut(),
        )
    };
    // SAFETY: valid local arrays and output; null table and detail are allowed.
    let cb = unsafe {
        rm_helmholtz_water_viscosity_enhanced_propagate(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            &raw mut b,
            ptr::null_mut(),
            ptr::null_mut(),
        )
    };
    assert_eq!((ca, cb), (0, 0));
    assert_eq!(a, b);
}

// Scenario: Both forms match, enhanced viscosity in single precision.
#[test]
fn water_viscosity_enhanced_f32() {
    let (v, s) = ([450.0_f32, 800.0, 1e-6, 1e-7], [0.5_f32, 4.0, 1e-8, 0.0]);
    let (mut a, mut b) = (SENT32, SENT32);
    // SAFETY: valid local pointers; null detail is allowed.
    let ca = unsafe {
        rm_helmholtz_water_viscosity_enhanced_f32_u(
            m32(v[0], s[0]),
            m32(v[1], s[1]),
            m32(v[2], s[2]),
            m32(v[3], s[3]),
            &raw mut a,
            ptr::null_mut(),
        )
    };
    // SAFETY: valid local arrays and output; null table and detail are allowed.
    let cb = unsafe {
        rm_helmholtz_water_viscosity_enhanced_propagate_f32(
            v.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            &raw mut b,
            ptr::null_mut(),
            ptr::null_mut(),
        )
    };
    assert_eq!((ca, cb), (0, 0));
    assert_eq!(a, b);
}

// Scenario: Both forms match, melting pressure in single precision.
#[test]
fn melting_f32() {
    let (t, u) = ([260.0_f32], [0.2_f32]);
    let (mut a, mut b) = (SENT32, SENT32);
    // SAFETY: valid local pointers; null detail is allowed.
    let ca = unsafe {
        rm_helmholtz_melting_pressure_f32_u(0, m32(t[0], u[0]), &raw mut a, ptr::null_mut())
    };
    // SAFETY: valid local arrays and output; null table and detail are allowed.
    let cb = unsafe {
        rm_helmholtz_melting_pressure_propagate_f32(
            0,
            t.as_ptr(),
            u.as_ptr(),
            ptr::null(),
            &raw mut b,
            ptr::null_mut(),
            ptr::null_mut(),
        )
    };
    assert_eq!((ca, cb), (0, 0));
    assert_eq!(a, b);
}

// Scenario: Measured seam outcomes (melting corner at t = 251.165 K, the Ih limit).
#[test]
fn melting_corner_returns_status_zero() {
    for (ice, t) in [(0_i32, 251.165_f64), (1, 251.165), (0, 260.0)] {
        let mut out = SENT;
        // SAFETY: valid pointers.
        let c = unsafe {
            rm_helmholtz_melting_pressure_u(ice, m(t, 0.05), &raw mut out, ptr::null_mut())
        };
        assert_eq!(c, 0, "t = {t}");
        assert!(out.value.is_finite() && out.std_dev > 0.0);
    }
}

fn thread_body(k: u8) {
    for _ in 0..200 {
        let (mut ok, mut warn, mut bad) = (SENT, SENT, SENT);
        let t = 250.0 + f64::from(k);
        // SAFETY: valid local pointers.
        let c1 =
            unsafe { rm_helmholtz_sublimation_pressure_u(m(t, 0.1), &raw mut ok, ptr::null_mut()) };
        // SAFETY: valid local pointers.
        let c2 = unsafe {
            rm_helmholtz_sublimation_pressure_u(m(51.0, 2.0), &raw mut warn, ptr::null_mut())
        };
        // SAFETY: valid local pointers.
        let c3 = unsafe {
            rm_helmholtz_sublimation_pressure_u(m(t, -1.0), &raw mut bad, ptr::null_mut())
        };
        assert_eq!((c1, ok.note), (0, 0));
        assert!(ok.value > 0.0);
        assert_eq!((c2, warn.note), (0, RM_HELMHOLTZ_NOTE_NEAR_LIMIT + 256));
        assert_eq!(c3, RM_HELMHOLTZ_BAD_STD_DEV + 256);
        assert_eq!(bad, SENT);
        // SAFETY: the note text is static and NUL-terminated.
        let text = unsafe { std::ffi::CStr::from_ptr(rm_helmholtz_note_text(warn.note)) };
        assert!(text.to_bytes().starts_with(b"near_limit"));
    }
}

// Scenario: Four concurrent callers, with a valid, a warning and an error case.
#[test]
fn four_threads_measured() {
    let handles: Vec<_> = (0..4_u8)
        .map(|k| std::thread::spawn(move || thread_body(k)))
        .collect();
    for h in handles {
        h.join().expect("thread");
    }
}
