//! `(p, T)` flash fixture replay, and pressure, phase label and input properties.
mod common;

use common::{fluid_data, index};
use ricemath_helmholtz::flash::{FlashPhase, PtFlash, flash_pt};
use ricemath_helmholtz::{Error, Float, Fluid};

fn code(phase: FlashPhase) -> usize {
    match phase {
        FlashPhase::Liquid => 0,
        FlashPhase::Vapor => 1,
        FlashPhase::Supercritical => 2,
        _ => 3,
    }
}

fn output<T: Float>(r: &PtFlash<T>, out: usize) -> T {
    let phase = [T::ZERO, T::ONE, T::TWO]
        .into_iter()
        .nth(code(r.phase))
        .unwrap();
    [r.rho, phase]
        .into_iter()
        .chain(r.state.to_array())
        .nth(out)
        .unwrap()
}

fn replay<T: Float>() -> (usize, usize, usize) {
    common::replay::<T, _>("flash_pt", |a| {
        let f = fluid_data::<T>(a[0].to_f64());
        let fl = f.fluid();
        let r = flash_pt(&fl, a[1], a[2])?;
        Ok(output(&r, index(a[3].to_f64())))
    })
    .counts()
}

#[test]
fn replay_f64() {
    assert_eq!(replay::<f64>(), (212, 2, 0));
}

#[test]
fn replay_f32() {
    assert_eq!(replay::<f32>(), (212, 2, 0));
}

/// Given every fluid-1 value row, the state pressure equals the asked pressure.
#[test]
fn state_pressure_equals_p() {
    let data = fluid_data::<f64>(1.0);
    let fl = data.fluid();
    let mut checked = 0;
    for row in common::rows::<f64>().iter().filter(|r| {
        r.function == "flash_pt"
            && r.error.is_none()
            && index(r.args[0]) == 1
            && index(r.args[3]) == 0
    }) {
        let (p, t) = (row.args[1], row.args[2]);
        let got = flash_pt(&fl, p, t).unwrap().state.p;
        assert!((got - p).abs() <= 1e-9 * p, "{got} {p}");
        checked += 1;
    }
    assert_eq!(checked, 7);
}

/// The fixture pressures of fluid 2 on the isotherm nearest `t`, in ascending order.
fn pressures(t: f64) -> Vec<f64> {
    let mut found: Vec<f64> = common::rows::<f64>()
        .iter()
        .filter(|r| {
            r.function == "flash_pt"
                && r.error.is_none()
                && index(r.args[0]) == 2
                && (r.args[2] - t).abs() < 1e-6 * t
        })
        .map(|r| r.args[1])
        .collect();
    found.sort_by(f64::total_cmp);
    found.dedup_by(|a, b| a.to_bits() == b.to_bits());
    found
}

fn label(fl: &Fluid<'_, f64>, p: f64, t: f64) -> FlashPhase {
    flash_pt(fl, p, t).unwrap().phase
}

/// Given fluid 2, the phase label follows the side of saturation and the critical point.
#[test]
fn phase_labels() {
    let data = fluid_data::<f64>(2.0);
    let fl = data.fluid();
    let cold = 0.7 * fl.t_crit;
    // The isotherm holds a pressure below saturation and one at twice saturation.
    let p = pressures(cold);
    assert_eq!(p.len(), 2);
    assert_eq!(label(&fl, p[0], cold), FlashPhase::Vapor);
    assert_eq!(label(&fl, p[1], cold), FlashPhase::Liquid);
    let hot = 2.0 * fl.t_crit;
    let high = 5.0 * fl.p_crit;
    assert_eq!(label(&fl, high, hot), FlashPhase::Supercritical);
}

/// Given a zero pressure or temperature, the error names the argument.
#[test]
fn input_checks() {
    let data = fluid_data::<f64>(1.0);
    let fl = data.fluid();
    assert!(matches!(
        flash_pt(&fl, 0.0, 300.0),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        flash_pt(&fl, 1e5, 0.0),
        Err(Error::InvalidInput { name: "t", .. })
    ));
}
