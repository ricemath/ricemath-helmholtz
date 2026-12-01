//! Replay and defining-equation tests of saturation at a given pressure.
mod common;

use common::{fluid_data, index};
use ricemath_helmholtz::residual::alphar;
use ricemath_helmholtz::saturation_p::saturation_p;
use ricemath_helmholtz::{Error, Float};

fn replay<T: Float>() -> (usize, usize, usize) {
    common::replay::<T, _>("saturation_p", |a| {
        let f = fluid_data::<T>(a[0].to_f64());
        let fl = f.fluid();
        let s = saturation_p(&fl, a[1], a[2], a[3], a[4])?;
        Ok([s.t, s.rho_l, s.rho_v][index(a[5].to_f64())])
    })
    .counts()
}

#[test]
fn replay_f64() {
    assert_eq!(replay::<f64>(), (28, 4, 24));
}

#[test]
fn replay_f32() {
    assert_eq!(replay::<f32>(), (28, 4, 24));
}

/// Given each value case, when solved, then both pressures and chemical potentials agree.
#[test]
fn phase_equilibrium_and_iteration_bounds() {
    let mut cases = 0;
    for row in common::rows::<f64>()
        .iter()
        .filter(|r| r.function == "saturation_p" && r.error.is_none() && index(r.args[5]) == 0)
    {
        let a = &row.args;
        let data = fluid_data::<f64>(a[0]);
        let fluid = data.fluid();
        let s = saturation_p(&fluid, a[1], a[2], a[3], a[4]).unwrap();
        assert!((1..=100).contains(&s.iterations));
        assert!(s.t > 0.0 && s.t < fluid.t_crit && s.rho_l > s.rho_v && s.rho_v > 0.0);
        let mut k = [0.0; 2];
        for (rho, chemical) in [s.rho_l, s.rho_v].into_iter().zip(&mut k) {
            let delta = rho / fluid.rho_red;
            let r = alphar(&fluid.residual, delta, fluid.t_red / s.t).unwrap();
            let p = rho * fluid.r * s.t * (1.0 + delta * r.a_d);
            assert!((p / a[1] - 1.0).abs() <= 1e-8, "{a:?}: {p}");
            *chemical = delta * r.a_d + r.a + Float::ln(delta);
        }
        assert!((k[0] - k[1]).abs() <= 1e-8, "{a:?}: {k:?}");
        cases += 1;
    }
    assert_eq!(cases, 8);
}

/// Given invalid starts, when checked, then the first bad argument is named.
#[test]
fn input_checks_in_signature_order() {
    let data = fluid_data::<f64>(2.0);
    let fluid = data.fluid();
    let p = fluid.p_crit * 0.5;
    let t = fluid.t_crit * 0.7;
    let rl = fluid.rho_crit * 2.0;
    let rv = fluid.rho_crit * 0.1;
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY, fluid.p_crit] {
        assert!(matches!(
            saturation_p(&fluid, bad, t, rl, rv),
            Err(Error::InvalidInput { name: "p", .. })
        ));
    }
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY, fluid.t_crit] {
        assert!(matches!(
            saturation_p(&fluid, p, bad, rl, rv),
            Err(Error::InvalidInput { name: "t0", .. })
        ));
    }
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            saturation_p(&fluid, p, t, bad, rv),
            Err(Error::InvalidInput { name: "rho_l0", .. })
        ));
    }
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY, rl, rl * 2.0] {
        assert!(matches!(
            saturation_p(&fluid, p, t, rl, bad),
            Err(Error::InvalidInput { name: "rho_v0", .. })
        ));
    }
}

/// Given several invalid inputs, when checked, then signature order takes precedence.
#[test]
fn first_invalid_input_is_reported() {
    let data = fluid_data::<f64>(2.0);
    let fluid = data.fluid();
    let p = fluid.p_crit * 0.5;
    let t = fluid.t_crit * 0.7;
    let mut bad_fluid = fluid;
    bad_fluid.r = 0.0;
    assert!(matches!(
        saturation_p(&bad_fluid, 0.0, 0.0, 0.0, 0.0),
        Err(Error::InvalidInput { name: "r", .. })
    ));
    assert!(matches!(
        saturation_p(&fluid, 0.0, 0.0, 0.0, 0.0),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        saturation_p(&fluid, p, 0.0, 0.0, 0.0),
        Err(Error::InvalidInput { name: "t0", .. })
    ));
    assert!(matches!(
        saturation_p(&fluid, p, t, 0.0, 0.0),
        Err(Error::InvalidInput { name: "rho_l0", .. })
    ));
}
