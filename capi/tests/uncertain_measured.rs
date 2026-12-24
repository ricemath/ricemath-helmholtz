//! Given the measured `_u` and `_f32_u` exports, they equal the `_propagate` forms, keep the
//! error order and leave the output memory unchanged on failure, in both precisions.
use core::ptr;
use ricemath_helmholtz_capi::uncertain::*;
use ricemath_helmholtz_capi::*;

const SENTINEL: RmMeasuredOut<f64> = RmMeasuredOut {
    value: -1.5,
    std_dev: -2.5,
    note: -3,
};
const SENTINEL32: RmMeasuredOut<f32> = RmMeasuredOut {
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

// Scenario: Both forms match (water viscosity, conductivity, sublimation, melting).
#[test]
fn measured_equals_propagate_f64() {
    let (v, s) = ([450.0_f64, 800.0], [0.5_f64, 4.0]);
    let mut a = SENTINEL;
    let mut b = SENTINEL;
    // SAFETY: local arrays and outputs are valid; null detail and table are allowed.
    let ca = unsafe { rm_helmholtz_water_viscosity_u(
                m(v[0], s[0]),
                m(v[1], s[1]),
                &raw mut a,
                ptr::null_mut(),
            ) };
    // SAFETY: local arrays and outputs are valid; null detail and table are allowed.
    let cb = unsafe { rm_helmholtz_water_viscosity_propagate(
                v.as_ptr(),
                s.as_ptr(),
                ptr::null(),
                &raw mut b,
                ptr::null_mut(),
                ptr::null_mut(),
            ),
            ) };
    assert_eq!((ca, cb), (0, 0));
    assert_eq!(a.value.to_bits(), b.value.to_bits());
    assert_eq!(a.std_dev.to_bits(), b.std_dev.to_bits());
    assert!(a.std_dev > 0.0);
    // All-exact inputs report zero deviation.
    let mut z = SENTINEL;
    // SAFETY: valid pointers.
    let c = unsafe {
        rm_helmholtz_water_viscosity_u(m(450.0, 0.0), m(800.0, 0.0), &raw mut z, ptr::null_mut())
    };
    assert_eq!((c, z.std_dev, z.note), (0, 0.0, 0));
    let mut sub = SENTINEL;
    // SAFETY: valid pointers.
    let c = unsafe {
        rm_helmholtz_sublimation_pressure_u(m(250.0, 0.1), &raw mut sub, ptr::null_mut())
    };
    assert_eq!(c, 0);
    assert!(sub.value > 0.0 && sub.std_dev > 0.0);
}

// Scenario: Both forms match, single precision.
#[test]
fn measured_equals_propagate_f32() {
    let (v, s) = ([450.0_f32, 800.0], [0.5_f32, 4.0]);
    let mut a = SENTINEL32;
    let mut b = SENTINEL32;
    // SAFETY: local arrays and outputs are valid.
    let ca = unsafe { rm_helmholtz_water_conductivity_f32_u(
                m32(v[0], s[0]),
                m32(v[1], s[1]),
                &raw mut a,
                ptr::null_mut(),
            ) };
    // SAFETY: local arrays and outputs are valid.
    let cb = unsafe { rm_helmholtz_water_conductivity_propagate_f32(
                v.as_ptr(),
                s.as_ptr(),
                ptr::null(),
                &raw mut b,
                ptr::null_mut(),
                ptr::null_mut(),
            ),
            ) };
    assert_eq!((ca, cb), (0, 0));
    assert_eq!(a, b);
}

// Scenario: Complete measured API (composite critical fields, enhanced conductivity).
#[test]
fn measured_conductivity_enhanced_composite() {
    let c = |x: f64, u: f64| m(x, u);
    let crit = RmHelmholtzWaterConductivityCriticalU {
        cp: c(4200.0, 10.0),
        cv: c(4000.0, 10.0),
        viscosity: c(1e-3, 1e-5),
        drho_dp: c(1e-6, 1e-8),
        drho_dp_ref: c(1e-7, 0.0),
    };
    let v = [450.0, 800.0, 4200.0, 4000.0, 1e-3, 1e-6, 1e-7];
    let s = [0.5, 4.0, 10.0, 10.0, 1e-5, 1e-8, 0.0];
    let mut a = SENTINEL;
    let mut b = SENTINEL;
    // SAFETY: valid pointers.
    let ca = unsafe { rm_helmholtz_water_conductivity_enhanced_u(
                c(450.0, 0.5),
                c(800.0, 4.0),
                &raw const crit,
                &raw mut a,
                ptr::null_mut(),
            ) };
    // SAFETY: valid pointers.
    let cb = unsafe { rm_helmholtz_water_conductivity_enhanced_propagate(
                v.as_ptr(),
                s.as_ptr(),
                ptr::null(),
                &raw mut b,
                ptr::null_mut(),
                ptr::null_mut(),
            ),
            ) };
    assert_eq!((ca, cb), (0, 0));
    assert_eq!(a, b);
    // A null `critical` is a null-pointer error and `out` stays unchanged.
    let mut out = SENTINEL;
    // SAFETY: null `critical` is the case under test; others valid.
    let code = unsafe {
        rm_helmholtz_water_conductivity_enhanced_u(
            c(450.0, 0.5),
            c(800.0, 4.0),
            ptr::null(),
            &raw mut out,
            ptr::null_mut(),
        )
    };
    assert_eq!(code, RM_HELMHOLTZ_NULL_POINTER);
    assert_eq!(out, SENTINEL);
}

// Scenario: Measured error atomicity.
#[test]
fn measured_errors_leave_output() {
    let mut out = SENTINEL;
    for bad in [-1.0, f64::INFINITY, f64::NAN] {
        // SAFETY: valid pointers.
        let code = unsafe {
            rm_helmholtz_melting_pressure_u(0, m(260.0, bad), &raw mut out, ptr::null_mut())
        };
        assert_eq!(code, RM_HELMHOLTZ_BAD_STD_DEV + 256);
        assert_eq!(out, SENTINEL);
    }
    // SAFETY: null `out` is the case under test.
    let code = unsafe {
        rm_helmholtz_sublimation_pressure_u(m(250.0, 0.1), ptr::null_mut(), ptr::null_mut())
    };
    assert_eq!(code, RM_HELMHOLTZ_NULL_POINTER);
    // An invalid nominal value is a plain error, output unchanged.
    // SAFETY: valid pointers.
    let code =
        unsafe { rm_helmholtz_sublimation_pressure_u(m(-5.0, 0.1), &raw mut out, ptr::null_mut()) };
    assert_ne!(code, 0);
    assert_eq!(out, SENTINEL);
}

// Scenario: Measured input units and limits (note near_limit when two sigma leaves the range).
#[test]
fn measured_near_limit_note() {
    let mut out = SENTINEL;
    // SAFETY: valid pointers.
    let code =
        unsafe { rm_helmholtz_sublimation_pressure_u(m(51.0, 2.0), &raw mut out, ptr::null_mut()) };
    assert_eq!(code, 0);
    assert_eq!(out.note, RM_HELMHOLTZ_NOTE_NEAR_LIMIT + 256);
}
