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
    for r in [
        flash_ph(&f, p, st.h, 0.7 * t, 1.3 * t),
        flash_ps(&f, p, st.s, 0.7 * t, 1.3 * t),
    ] {
        let r = r.unwrap();
        assert!((r.t - t).abs() < 1e-10 * t);
        assert!(r.quality.is_none());
    }
    let counts = common::replay::<f64, _>("flash_pt", |a| {
        let d = fluid_data::<f64>(a[0]);
        let r = ricemath_helmholtz::flash::flash_pt(&d.fluid(), a[1], a[2])?;
        let phase = if r.rho > d.fluid().rho_crit { 0.0 } else { 1.0 };
        let phase = if a[2] > d.fluid().t_crit && a[1] > d.fluid().p_crit {
            2.0
        } else {
            phase
        };
        Ok([r.rho, phase]
            .into_iter()
            .chain(r.state.to_array())
            .nth(common::index(a[3]))
            .unwrap())
    })
    .counts();
    assert_eq!(counts, (212, 2, 0));
}
fn replay<T: ricemath_helmholtz::Float>(text: &str) {
    let mut values = 0;
    let mut errors = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        let n = |i: usize| c[i].parse::<f64>().unwrap();
        let data = fluid_data::<T>(n(1));
        let f = data.fluid();
        let args: Vec<_> = (2..=5).map(|i| T::from_f64(n(i))).collect();
        let r = if c[0] == "flash_ph" {
            flash_ph(&f, args[0], args[1], args[2], args[3])
        } else {
            flash_ps(&f, args[0], args[1], args[2], args[3])
        };
        if c[8] != "-" {
            assert!(
                matches!(r, Err(ricemath_helmholtz::Error::InvalidInput {name, ..}) if c[8] == format!("InvalidInput:{name}")),
                "{line}: {r:?}"
            );
            errors += 1;
            continue;
        }
        let r = r.unwrap_or_else(|e| panic!("{line}: {e}"));
        let out = common::index(n(6));
        let y = [Some(r.t), Some(r.rho), r.quality][out].unwrap().to_f64();
        let bound = n(11) * T::EPSILON.to_f64() * n(10);
        assert!((y - n(9)).abs() <= bound, "{line}: {y} bound {bound}");
        if c[12] != "-" {
            assert!((y - n(12)).abs() <= bound + (n(12) - n(9)).abs());
        }
        assert!(r.quality.is_none_or(|q| q >= T::ZERO && q <= T::ONE));
        values += 1;
    }
    assert!(values >= 300);
    assert_eq!(errors, 8);
}
/// Given generated O/X rows, when PH/PS runs, then both precision bounds and errors hold.
#[test]
fn reference_rows() {
    replay::<f64>(include_str!("data/flash_ph.tsv"));
    replay::<f32>(include_str!("data/flash_ph_f32.tsv"));
}
/// Given coexistence targets including endpoints, when flashed, then quality and volume agree.
#[test]
fn coexistence_endpoints_and_interior() {
    for code in [1.0, 2.0] {
        let data = fluid_data::<f64>(code);
        let f = data.fluid();
        let rows = common::rows::<f64>();
        let row = rows
            .iter()
            .find(|r| {
                r.function == "saturation_t"
                    && r.args[0] == code
                    && r.args[1] > 0.6 * f.t_crit
                    && r.args[1] < 0.9 * f.t_crit
                    && r.error.is_none()
            })
            .unwrap();
        let t = row.args[1];
        let sat =
            ricemath_helmholtz::saturation::saturation_t(&f, t, row.args[2], row.args[3]).unwrap();
        let l = state(&f, t, sat.rho_l).unwrap();
        let v = state(&f, t, sat.rho_v).unwrap();
        for q in [0.0, 0.1, 0.5, 0.9, 1.0] {
            let h = l.h + q * (v.h - l.h);
            let s = l.s + q * (v.s - l.s);
            for r in [
                flash_ph(&f, sat.p, h, 0.6 * f.t_crit, 1.4 * f.t_crit),
                flash_ps(&f, sat.p, s, 0.6 * f.t_crit, 1.4 * f.t_crit),
            ] {
                let r = r.unwrap();
                assert!((r.t - t).abs() < 1e-10 * t);
                assert!((r.quality.unwrap() - q).abs() < 1e-9);
                let rho = 1.0 / ((1.0 - q) / sat.rho_l + q / sat.rho_v);
                assert!((r.rho - rho).abs() < 1e-9 * rho);
            }
        }
    }
}
