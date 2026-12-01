//! Density fixture replay and independent pressure, stability, and input properties.
mod common;

use common::{fluid_data, index, phase};
use ricemath_helmholtz::density::density_pt;
use ricemath_helmholtz::ideal::alpha0;
use ricemath_helmholtz::residual::alphar;
use ricemath_helmholtz::{Error, Float, Fluid, Phase};

fn replay<T: Float>() -> (usize, usize, usize) {
    common::replay::<T, _>("density_pt", |a| {
        let f = fluid_data::<T>(a[0].to_f64());
        let fl = f.fluid();
        density_pt(&fl, a[1], a[2], phase(a[3].to_f64()))
    })
    .counts()
}

#[test]
fn replay_f64() {
    assert_eq!(replay::<f64>(), (90, 6, 84));
}

#[test]
fn replay_f32() {
    assert_eq!(replay::<f32>(), (90, 6, 84));
}

fn pressure_slope(fl: &Fluid<'_, f64>, t: f64, rho: f64) -> (f64, f64) {
    let delta = rho / fl.rho_red;
    let r = alphar(&fl.residual, delta, fl.t_red / t).unwrap();
    (
        rho * fl.r * t * (1.0 + delta * r.a_d),
        1.0 + 2.0 * delta * r.a_d + delta * delta * r.a_dd,
    )
}

/// Given every fluid-1 value row, solving it reproduces pressure on a stable branch.
#[test]
fn pressure_equation_and_positive_slope() {
    let data = fluid_data::<f64>(1.0);
    let fl = data.fluid();
    let mut checked = 0;
    for row in common::rows::<f64>()
        .iter()
        .filter(|r| r.function == "density_pt" && r.error.is_none() && index(r.args[0]) == 1)
    {
        let (p, t) = (row.args[1], row.args[2]);
        let rho = density_pt(&fl, p, t, phase(row.args[3])).unwrap();
        let (got, slope) = pressure_slope(&fl, t, rho);
        assert!((got - p).abs() <= 1e-9 * p, "{got} {p}");
        assert!(slope > 0.0);
        checked += 1;
    }
    assert_eq!(checked, 42);
}

fn gibbs(fl: &Fluid<'_, f64>, t: f64, rho: f64) -> f64 {
    let delta = rho / fl.rho_red;
    let tau = fl.t_red / t;
    let ideal = alpha0(&fl.ideal, delta, tau).unwrap();
    let r = alphar(&fl.residual, delta, tau).unwrap();
    ideal.a + r.a + 1.0 + delta * r.a_d
}

/// Given a subcritical pressure between spinodals, phases select ordered stable roots.
#[test]
fn two_roots_and_least_gibbs_energy() {
    let data = fluid_data::<f64>(2.0);
    let fl = data.fluid();
    let t = 0.7 * fl.t_crit;
    let row = common::rows::<f64>()
        .into_iter()
        .find(|r| {
            r.function == "density_pt"
                && r.error.is_none()
                && index(r.args[0]) == 2
                && (r.args[2] - t).abs() < 1e-6 * t
        })
        .unwrap();
    let p = row.args[1];
    let mut extrema = Vec::new();
    let mut previous = 1.0;
    for i in 1..=1024 {
        let rho = fl.rho_max * f64::from(i) / 1024.0;
        let (pressure, slope) = pressure_slope(&fl, t, rho);
        if previous * slope < 0.0 {
            extrema.push(pressure);
        }
        previous = slope;
    }
    assert_eq!(extrema.len(), 2);
    assert!(extrema[1] < p && p < extrema[0]);
    let liquid = density_pt(&fl, p, t, Phase::Liquid).unwrap();
    let vapor = density_pt(&fl, p, t, Phase::Vapor).unwrap();
    let stable = density_pt(&fl, p, t, Phase::Stable).unwrap();
    assert!(liquid > vapor);
    assert!(stable.to_bits() == liquid.to_bits() || stable.to_bits() == vapor.to_bits());
    let want = if gibbs(&fl, t, liquid) < gibbs(&fl, t, vapor) {
        liquid
    } else {
        vapor
    };
    assert_eq!(stable.to_bits(), want.to_bits());
    for rho in [liquid, vapor] {
        let (got, slope) = pressure_slope(&fl, t, rho);
        assert!((got - p).abs() <= 1e-9 * p && slope > 0.0);
    }
}

/// Given an unreachable pressure or invalid arguments, return the documented error.
#[test]
fn no_root_and_input_checks() {
    let data = fluid_data::<f64>(1.0);
    let mut fl = data.fluid();
    assert!(matches!(
        density_pt(&fl, 1e12, 0.7 * fl.t_crit, Phase::Stable),
        Err(Error::NoValue { .. })
    ));
    for p in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            density_pt(&fl, p, -1.0, Phase::Stable),
            Err(Error::InvalidInput { name: "p", .. })
        ));
    }
    for t in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            density_pt(&fl, 1.0, t, Phase::Stable),
            Err(Error::InvalidInput { name: "t", .. })
        ));
    }
    fl.t_red = 0.0;
    assert!(matches!(
        density_pt(&fl, 0.0, -1.0, Phase::Stable),
        Err(Error::InvalidInput { name: "t_red", .. })
    ));
}
