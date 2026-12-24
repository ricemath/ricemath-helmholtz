//! Given the enhanced water `_propagate` exports, seams, jumps, invalid inputs, range warnings,
//! exact inputs and linked inputs follow the propagation rules through the C layout.
use core::ptr;
use ricemath_helmholtz::WaterConductivityCritical;
use ricemath_helmholtz::{water_conductivity_enhanced, water_viscosity_enhanced};
use ricemath_helmholtz_capi::uncertain::*;
use ricemath_helmholtz_capi::*;

const SENT: RmMeasuredOut<f64> = RmMeasuredOut {
    value: -1.5,
    std_dev: -2.5,
    note: -3,
};
const ENH: [f64; 7] = [400.0, 900.0, 4200.0, 3800.0, 2.5e-4, 1.0e-6, 1.0e-7];

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs().max(1e-300)
}

fn visc(
    x: [f64; 4],
    s: [f64; 4],
    r: Option<&[f64; 16]>,
    grad: Option<&mut [f64; 4]>,
) -> (i32, RmMeasuredOut<f64>) {
    let mut out = SENT;
    let c = r.map_or(ptr::null(), |r| r.as_ptr());
    let g = grad.map_or(ptr::null_mut(), |g| g.as_mut_ptr());
    // SAFETY: valid local arrays and outputs; null detail is allowed.
    let code = unsafe {
        rm_helmholtz_water_viscosity_enhanced_propagate(
            x.as_ptr(),
            s.as_ptr(),
            c,
            &raw mut out,
            g,
            ptr::null_mut(),
        )
    };
    (code, out)
}

fn cond(x: [f64; 7], s: [f64; 7]) -> (i32, RmMeasuredOut<f64>) {
    let mut out = SENT;
    // SAFETY: valid local arrays and output; null table and detail are allowed.
    let code = unsafe {
        rm_helmholtz_water_conductivity_enhanced_propagate(
            x.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            &raw mut out,
            ptr::null_mut(),
            ptr::null_mut(),
        )
    };
    (code, out)
}

/// The density slope at which the correlation length gives `y = xi / 0.4` for `drho_dp_ref = 0`.
fn dp_for_y(y: f64, rho: f64) -> f64 {
    let chi = 0.06 * (y * 0.40 / 0.13).powf(1.239 / 0.630);
    chi / (rho / 322.0 * (22.064e6 / 322.0))
}

// Scenario: Reference propagation (correlated inputs, full double sum, plain bits).
#[test]
fn enhanced_viscosity_correlated_double_sum() {
    let x = [400.0, 900.0, 1.0e-6, 1.0e-7];
    let s = [0.5, 2.0, 1.0e-8, 0.0];
    let mut g = [0.0; 4];
    let (c, ind) = visc(x, s, None, Some(&mut g));
    assert_eq!(c, 0);
    assert_eq!(
        ind.value.to_bits(),
        water_viscosity_enhanced(x[0], x[1], x[2], x[3])
            .unwrap()
            .to_bits()
    );
    let mut var = 0.0;
    for i in 0..4 {
        var += (g[i] * s[i]).powi(2);
    }
    assert!(rel(ind.std_dev, var.sqrt()) < 1e-12);
    // Linked t and rho with r = 0.5 add the cross term twice.
    let mut r = [0.0; 16];
    for k in 0..4 {
        r[k * 4 + k] = 1.0;
    }
    r[1] = 0.5;
    r[4] = 0.5;
    let (c, lk) = visc(x, s, Some(&r), None);
    assert_eq!(c, 0);
    let var = var + 2.0 * 0.5 * g[0] * s[0] * g[1] * s[1];
    assert!(rel(lk.std_dev, var.sqrt()) < 1e-12);
}

// Scenario: Exact inputs and units (all zero gives zero; a temperature difference is in K).
#[test]
fn exact_inputs_and_temperature_difference() {
    let x = [400.0, 900.0, 1.0e-6, 1.0e-7];
    let (c, ex) = visc(x, [0.0; 4], None, None);
    assert_eq!((c, ex.std_dev, ex.note), (0, 0.0, 0));
    let mut g = [0.0; 4];
    let (_, only_t) = visc(x, [0.5, 0.0, 0.0, 0.0], None, Some(&mut g));
    assert!(rel(only_t.std_dev, (g[0] * 0.5).abs()) < 1e-12);
    let (cc, ec) = cond(ENH, [0.0; 7]);
    assert_eq!((cc, ec.std_dev), (0, 0.0));
}

// Scenario: Invalid propagation inputs (the error names the field).
#[test]
fn invalid_std_dev_and_nominal_input() {
    let x = [400.0, 900.0, 1.0e-6, 1.0e-7];
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        let (c, out) = visc(x, [0.5, bad, 0.0, 0.0], None, None);
        assert_eq!(c & 255, RM_HELMHOLTZ_BAD_STD_DEV);
        assert_eq!(c >> 8, 2);
        assert_eq!(out, SENT);
    }
    let mut detail = core::mem::MaybeUninit::<RmHelmholtzErrorDetail>::uninit();
    let mut out = SENT;
    let bad = [-5.0, 900.0, 1.0e-6, 1.0e-7];
    let s = [0.5, 0.0, 0.0, 0.0];
    // SAFETY: valid local arrays, output and detail.
    let code = unsafe {
        rm_helmholtz_water_viscosity_enhanced_propagate(
            bad.as_ptr(),
            s.as_ptr(),
            ptr::null(),
            &raw mut out,
            ptr::null_mut(),
            detail.as_mut_ptr(),
        )
    };
    // SAFETY: the call wrote the detail.
    let d = unsafe { detail.assume_init() };
    assert_eq!(code & 255, RM_HELMHOLTZ_INVALID_INPUT);
    assert_eq!(d.field[0], i8::try_from(b't').unwrap());
    assert_eq!(out, SENT);
}

// Scenario: Input range warning (two sigma leaves the range, the result stays complete).
#[test]
fn range_warning_names_the_input() {
    let x = [400.0, 5.0, 1.0e-6, 1.0e-7];
    let (c, out) = visc(x, [0.0, 4.0, 0.0, 0.0], None, None);
    assert_eq!(c, 0);
    assert!(out.value.is_finite() && out.std_dev > 0.0);
    assert_eq!(out.note, RM_HELMHOLTZ_NOTE_NEAR_LIMIT + 256 * 2);
}

// Scenario: Correlated corners and simultaneous seams; Jump availability (S3).
#[test]
fn conductivity_s3_corner_and_jump() {
    let mut x = ENH;
    x[5] = dp_for_y(1.2e-7, x[1]);
    x[6] = 0.0;
    // Jump: only the density slope is uncertain, the step is above 1 % of u.
    let mut s = [0.0; 7];
    s[5] = x[5] * 1e-2;
    let (c, out) = cond(x, s);
    assert_eq!(c, RM_HELMHOLTZ_UNAVAILABLE);
    assert_eq!(out, SENT);
    // Corner: a large t uncertainty makes the step small against u.
    s[0] = 50.0;
    let (c, out) = cond(x, s);
    assert_eq!(c, 0);
    assert_eq!(out.note, RM_HELMHOLTZ_NOTE_NEAR_LIMIT + 256 * 6);
    let critical = WaterConductivityCritical {
        cp: x[2],
        cv: x[3],
        viscosity: x[4],
        drho_dp: x[5],
        drho_dp_ref: x[6],
    };
    assert_eq!(
        out.value.to_bits(),
        water_conductivity_enhanced(x[0], x[1], &critical)
            .unwrap()
            .to_bits()
    );
    assert!(out.std_dev.is_finite() && out.std_dev > 0.0);
}
