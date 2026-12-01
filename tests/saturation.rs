//! Saturation replay through routes O, X and P, equilibrium and input properties.
mod common;

use common::{fluid_data, index};
use ricemath_helmholtz::ideal::alpha0;
use ricemath_helmholtz::residual::alphar;
use ricemath_helmholtz::saturation::saturation_t;
use ricemath_helmholtz::{Error, Float};

fn replay<T: Float>() -> (usize, usize, usize) {
    common::replay::<T, _>("saturation_t", |a| {
        let f = fluid_data::<T>(a[0].to_f64());
        let fl = f.fluid();
        let s = saturation_t(&fl, a[1], a[2], a[3])?;
        Ok([s.p, s.rho_l, s.rho_v][index(a[4].to_f64())])
    })
    .counts()
}

#[test]
fn replay_f64() {
    assert_eq!(replay::<f64>(), (36, 6, 30));
}

#[test]
fn replay_f32() {
    assert_eq!(replay::<f32>(), (35, 6, 29));
}

/// Given both test fluids, when solved below criticality, then pressure and Gibbs agree.
#[test]
fn equilibrium_and_iteration_bounds() {
    for code in [1.0, 2.0] {
        let data = fluid_data::<f64>(code);
        let f = data.fluid();
        for (fraction, liquid, vapor) in [(0.6, 2.5, 1e-3), (0.9, 1.9, 0.3)] {
            let t = fraction * f.t_crit;
            let s = saturation_t(&f, t, liquid * f.rho_crit, vapor * f.rho_crit).unwrap();
            assert!((1..=100).contains(&s.iterations));
            assert!(s.rho_l > s.rho_v && s.rho_v > 0.0);
            let phase = |rho| {
                let delta = rho / f.rho_red;
                let r = alphar(&f.residual, delta, f.t_red / t).unwrap();
                let ideal = alpha0(&f.ideal, delta, f.t_red / t).unwrap();
                (
                    rho * f.r * t * (1.0 + delta * r.a_d),
                    delta * r.a_d + r.a + Float::ln(delta),
                    1.0 + ideal.a + r.a + delta * r.a_d,
                )
            };
            let (pl, kl, gl) = phase(s.rho_l);
            let (pv, kv, gv) = phase(s.rho_v);
            assert!((pl - pv).abs() <= 1e-8 * pl.abs().max(pv.abs()));
            assert!((s.p - pv).abs() <= 1e-8 * pv.abs());
            assert!((kl - kv).abs() <= 1e-8);
            assert!((gl - gv).abs() <= 1e-8);
        }
    }
}

/// Given invalid arguments, when checked, then the first invalid input is named.
#[test]
fn input_checks_in_signature_order() {
    let data = fluid_data::<f64>(1.0);
    let f = data.fluid();
    let t = 0.9 * f.t_crit;
    let liquid = 1.9 * f.rho_crit;
    let vapor = 0.3 * f.rho_crit;
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY, f.t_crit, 2.0 * f.t_crit] {
        assert!(matches!(
            saturation_t(&f, bad, 0.0, f64::NAN),
            Err(Error::InvalidInput { name: "t", .. })
        ));
    }
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            saturation_t(&f, t, bad, f64::NAN),
            Err(Error::InvalidInput { name: "rho_l0", .. })
        ));
    }
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY, liquid, 2.0 * liquid] {
        assert!(matches!(
            saturation_t(&f, t, liquid, bad),
            Err(Error::InvalidInput { name: "rho_v0", .. })
        ));
    }
    let mut bad = f;
    bad.r = 0.0;
    assert!(matches!(
        saturation_t(&bad, f64::NAN, liquid, vapor),
        Err(Error::InvalidInput { name: "r", .. })
    ));
}

/// Given almost equal starts, when solved, then the trivial solution is rejected.
#[test]
fn nearly_equal_starts_do_not_converge() {
    for code in [1.0, 2.0] {
        let data = fluid_data::<f64>(code);
        let f = data.fluid();
        assert!(matches!(
            saturation_t(&f, 0.9 * f.t_crit, 1.000_000_000_1 * f.rho_crit, f.rho_crit),
            Err(Error::NoConvergence { .. })
        ));
    }
}
