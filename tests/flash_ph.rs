//! PH/PS reference replay and thermodynamic round trips.
mod common;
use common::fluid_data;
use ricemath_helmholtz::flash::{flash_ph, flash_ps};
use ricemath_helmholtz::{Phase, density::density_pt, state::state};

/// Given a supercritical state, when either flash runs, then it returns its temperature.
#[test]
fn single_phase_round_trip() {
    let data = fluid_data::<f64>(1.0);
    let f = data.fluid();
    let (p, t) = (1.5 * f.p_crit, 1.2 * f.t_crit);
    let rho = density_pt(&f, p, t, Phase::Stable).unwrap();
    let st = state(&f, t, rho).unwrap();
    for r in [flash_ph(&f, p, st.h, 0.7*t, 1.3*t), flash_ps(&f, p, st.s, 0.7*t, 1.3*t)] {
        let r = r.unwrap();
        assert!((r.t-t).abs() < 1e-10*t);
        assert!(r.quality.is_none());
    }
    common::replay::<f64, _>("flash_pt", |a| {
        let d = fluid_data::<f64>(a[0]);
        let r = ricemath_helmholtz::flash::flash_pt(&d.fluid(), a[1], a[2])?;
        let phase = match r.phase { ricemath_helmholtz::flash::FlashPhase::Liquid => 0.0, ricemath_helmholtz::flash::FlashPhase::Vapor => 1.0, _ => 2.0 };
        Ok([r.rho, phase].into_iter().chain(r.state.to_array()).nth(common::index(a[3])).unwrap())
    });
}
