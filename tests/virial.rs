//! Replay of the virial rows (routes O, X and P) and the dilute-gas properties.

mod common;

use common::fluid_data;
use ricemath_helmholtz::residual::alphar;
use ricemath_helmholtz::virial::{boyle_temperature, virial_b, virial_c};
use ricemath_helmholtz::{Error, Float};

type Counts = (usize, usize, usize);

fn replay_all<T: Float>() -> [Counts; 3] {
    [
        common::replay::<T, _>("virial_b", |a| {
            let f = fluid_data::<T>(a[0].to_f64());
            let fl = f.fluid();
            virial_b(&fl, a[1])
        })
        .counts(),
        common::replay::<T, _>("virial_c", |a| {
            let f = fluid_data::<T>(a[0].to_f64());
            let fl = f.fluid();
            virial_c(&fl, a[1])
        })
        .counts(),
        common::replay::<T, _>("boyle_temperature", |a| {
            let f = fluid_data::<T>(a[0].to_f64());
            let fl = f.fluid();
            boyle_temperature(&fl, a[1], a[2])
        })
        .counts(),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(14, 2, 12), (14, 2, 12), (6, 4, 2)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(14, 2, 12), (14, 2, 12), (6, 4, 2)]);
}

/// Route P: `Z = 1 + delta alphar_d` at `rho = 1e-3 rho_red` matches `1 + B rho + C rho^2`.
#[test]
fn dilute_limit_matches_the_virial_expansion() {
    for &code in &[1.0_f64, 2.0] {
        let data = fluid_data::<f64>(code);
        let fl = data.fluid();
        for &t in &[300.0_f64, 1000.0] {
            let rho = 1e-3 * fl.rho_red;
            let delta = rho / fl.rho_red;
            let z = 1.0 + delta * alphar(&fl.residual, delta, fl.t_red / t).unwrap().a_d;
            let series =
                1.0 + virial_b(&fl, t).unwrap() * rho + virial_c(&fl, t).unwrap() * rho * rho;
            assert!(
                (z - series).abs() <= 1e-8,
                "fluid {code} at {t} K: {z} vs {series}"
            );
        }
    }
}

/// Route P: `B` is 0 at the Boyle temperature of fluid 1.
#[test]
fn second_virial_is_zero_at_the_boyle_temperature() {
    let data = fluid_data::<f64>(1.0);
    let fl = data.fluid();
    let b = virial_b(&fl, boyle_temperature(&fl, 300.0, 3000.0).unwrap()).unwrap();
    assert!(
        b.abs() <= 1e-12 / fl.rho_red,
        "{b} against {}",
        1e-12 / fl.rho_red
    );
}

/// Route P: `t = 0` names `t`; `t_hi <= t_lo` names `t_hi`; `[100, 200]` has no sign change.
#[test]
fn input_checks_and_no_sign_change() {
    let data = fluid_data::<f64>(1.0);
    let fl = data.fluid();
    assert!(matches!(
        virial_b(&fl, 0.0),
        Err(Error::InvalidInput { name: "t", .. })
    ));
    assert!(matches!(
        virial_c(&fl, 0.0),
        Err(Error::InvalidInput { name: "t", .. })
    ));
    assert!(matches!(
        boyle_temperature(&fl, 3000.0, 300.0),
        Err(Error::InvalidInput { name: "t_hi", .. })
    ));
    assert!(matches!(
        boyle_temperature(&fl, 400.0, 400.0),
        Err(Error::InvalidInput { name: "t_hi", .. })
    ));
    assert!(matches!(
        boyle_temperature(&fl, 100.0, 200.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        virial_b(&fl, f64::NAN),
        Err(Error::InvalidInput { name: "t", .. })
    ));
    assert!(matches!(
        boyle_temperature(&fl, f64::NAN, 300.0),
        Err(Error::InvalidInput { name: "t_lo", .. })
    ));
}
