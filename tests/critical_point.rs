//! Critical-point solver and automatic saturation starts: mpmath references and properties.
mod common;

use common::{ancillary_set, fluid_data, index};
use ricemath_helmholtz::density::critical_point;
use ricemath_helmholtz::saturation::{saturation_t_from_ancillary, saturation_t_from_spinodal};
use ricemath_helmholtz::{
    Error, Float, ancillary_liquid_density, ancillary_vapor_density, saturation_t,
};

/// `(function, fluid, t, out, reference)` rows of the generated table.
fn table() -> impl Iterator<Item = (&'static str, f64, f64, f64, f64)> {
    include_str!("data/critical_point.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
        .skip(1)
        .map(|line| {
            let f: Vec<_> = line.split('\t').collect();
            let n = |i: usize| f[i].parse::<f64>().unwrap();
            assert!((n(5) / n(4) - 1.0).abs() < 1e-5, "route X: {line}");
            (f[0], n(1), n(2), n(3), n(4))
        })
}

fn critical<T: Float>(tolerance: f64) {
    let mut count = 0;
    for (name, code, _, out, want) in table() {
        if name != "critical_point" {
            continue;
        }
        let data = fluid_data::<T>(code);
        let f = data.fluid();
        let t0 = T::from_f64(1.02) * f.t_red;
        let rho0 = T::from_f64(1.04) * f.rho_red;
        let c = critical_point(&f, t0, rho0).unwrap();
        let got = [c.t, c.rho][index(out)].to_f64();
        assert!((got / want - 1.0).abs() < tolerance, "{code}: {got} {want}");
        assert!(c.p > T::ZERO && c.iterations <= 100);
        count += 1;
    }
    assert!(count >= 4);
}

#[test]
fn critical_point_f64() {
    critical::<f64>(1e-9);
}
#[test]
fn critical_point_f32() {
    critical::<f32>(2e-2);
}

#[test]
fn critical_point_rejects_bad_starts() {
    let data = fluid_data::<f64>(1.0);
    let f = data.fluid();
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            critical_point(&f, bad, f.rho_red),
            Err(Error::InvalidInput { name: "t0", .. })
        ));
        assert!(matches!(
            critical_point(&f, f.t_red, bad),
            Err(Error::InvalidInput { name: "rho0", .. })
        ));
    }
    assert!(matches!(
        critical_point(&f, f.t_red, 2.0 * f.rho_max),
        Err(Error::InvalidInput { name: "rho0", .. })
    ));
}

fn spinodal_starts<T: Float>(tolerance: f64) {
    let mut count = 0;
    for (name, code, t, out, want) in table() {
        if name != "saturation_t_from_spinodal" {
            continue;
        }
        let data = fluid_data::<T>(code);
        let s = saturation_t_from_spinodal(&data.fluid(), T::from_f64(t)).unwrap();
        let got = [s.p, s.rho_l, s.rho_v][index(out)].to_f64();
        assert!(
            (got / want - 1.0).abs() < tolerance,
            "{code} {t} {out}: {got} {want}"
        );
        count += 1;
    }
    assert!(count >= 18);
}

#[test]
fn saturation_from_spinodal_f64() {
    spinodal_starts::<f64>(1e-9);
}
#[test]
fn saturation_from_spinodal_f32() {
    spinodal_starts::<f32>(2e-2);
}

#[test]
fn saturation_from_ancillary() {
    let mut count = 0;
    for (name, code, t, out, want) in table() {
        if name != "saturation_t_from_ancillary" {
            continue;
        }
        let data = fluid_data::<f64>(code);
        let f = data.fluid();
        let (liquid, vapor) = (ancillary_set::<f64>(2.0), ancillary_set::<f64>(3.0));
        let got = saturation_t_from_ancillary(&f, &liquid, &vapor, t);
        let rl = ancillary_liquid_density(&liquid, f.t_crit, f.rho_crit, t).unwrap();
        let rv = ancillary_vapor_density(&vapor, f.t_crit, f.rho_crit, t).unwrap();
        assert_eq!(got, saturation_t(&f, t, rl, rv));
        if let Ok(s) = got {
            let got = [s.p, s.rho_l, s.rho_v][index(out)];
            assert!(
                (got / want - 1.0).abs() < 1e-9,
                "{code} {t} {out}: {got} {want}"
            );
            count += 1;
        }
    }
    assert!(count > 0, "no fit start converged");
}

#[test]
fn automatic_starts_reject_bad_temperatures() {
    let data = fluid_data::<f64>(1.0);
    let f = data.fluid();
    for bad in [0.0, f64::NAN, f.t_crit] {
        assert!(matches!(
            saturation_t_from_spinodal(&f, bad),
            Err(Error::InvalidInput { name: "t", .. })
        ));
        assert!(
            saturation_t_from_ancillary(&f, &ancillary_set(2.0), &ancillary_set(3.0), bad).is_err()
        );
    }
}

/// Given the shared density fixture, the densities that the solvers build on still replay.
#[test]
fn density_fixture_replays() {
    let report = common::replay::<f64, _>("density_pt", |a| {
        let data = fluid_data::<f64>(a[0]);
        ricemath_helmholtz::density_pt(&data.fluid(), a[1], a[2], common::phase(a[3]))
    });
    assert!(report.counts().0 > 0);
    assert!(!common::rows::<f64>().is_empty());
}
