//! Checks of the fixture files themselves: both files hold every function of the plan, the
//! value rows have a bound and the error rows have none, and the hard cases of `PLAN.md` have
//! rows.

mod common;

use common::{Row, fluid_data, rows};
use ricemath_helmholtz::{Float, alpha0};

const PLAN: [&str; 16] = [
    "alpha0",
    "alphar",
    "ancillary_liquid_density",
    "ancillary_pressure",
    "ancillary_vapor_density",
    "boyle_temperature",
    "density_pt",
    "flash_pt",
    "gauss_terms",
    "nonanalytic_terms",
    "power_terms",
    "saturation_p",
    "saturation_t",
    "state",
    "virial_b",
    "virial_c",
];

fn names<T: Float>() -> Vec<String> {
    let mut v: Vec<String> = rows::<T>().into_iter().map(|r| r.function).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_hold_the_plan() {
    assert_eq!(names::<f64>(), PLAN, "values.tsv");
    assert_eq!(names::<f32>(), PLAN, "values_f32.tsv");
}

fn check_bounds(all: &[Row]) {
    for r in all {
        if r.error.is_none() {
            assert!(r.k >= 16.0, "{r:?}");
            assert!(r.scale >= r.o.abs(), "{r:?}");
        } else {
            assert!(r.o.is_nan() && r.k.is_nan() && r.x.is_none(), "{r:?}");
            let e = r.error.as_deref().unwrap_or("");
            assert!(e == "NoValue" || e.starts_with("InvalidInput:"), "{r:?}");
        }
    }
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    check_bounds(&rows::<f64>());
    check_bounds(&rows::<f32>());
}

fn has(all: &[Row], function: &str, test: impl Fn(&[f64]) -> bool) -> bool {
    all.iter()
        .any(|r| r.function == function && r.error.is_none() && test(&r.args))
}

fn has_error(all: &[Row], function: &str, want: &str) -> bool {
    all.iter()
        .any(|r| r.function == function && r.error.as_deref() == Some(want))
}

/// The hard cases of `PLAN.md` have rows: Planck-Einstein terms at `theta tau` 800 (ideal set
/// 3, tau 20) and near 0 (ideal set 2, tau 0.05); `delta = 0` for every term kind; the
/// non-analytic terms within 1e-6 of `delta = 1` near `tau = 1`, and `Delta = 0`; the dilute
/// gas (`rho` below 1 mol/m^3); saturation near the critical temperature; a density with no
/// root.
#[test]
fn the_hard_cases_have_rows() {
    for all in [&rows::<f64>(), &rows::<f32>()] {
        assert!(has(all, "alpha0", |a| a[0] > 2.5 && a[2] > 19.0));
        assert!(has(all, "alpha0", |a| (a[0] - 2.0).abs() < 0.5 && a[2] < 0.06));
        for f in ["power_terms", "gauss_terms", "nonanalytic_terms", "alphar"] {
            assert!(has(all, f, |a| a[1] == 0.0), "{f}");
        }
        assert!(has(all, "nonanalytic_terms", |a| (a[1] - 1.0).abs() < 1e-6
            && a[1].to_bits() != 1.0_f64.to_bits()
            && (a[2] - 1.0).abs() < 2e-4));
        assert!(has_error(all, "nonanalytic_terms", "NoValue"));
        assert!(has(all, "state", |a| a[2] < 1.0));
        assert!(has_error(all, "state", "NoValue"));
        assert!(has_error(all, "density_pt", "NoValue"));
        assert!(has(all, "ancillary_pressure", |a| a[3] > 399.9));
    }
    let crit = fluid_data::<f64>(1.0).fluid().t_crit;
    assert!(has(&rows::<f64>(), "saturation_t", |a| a[1] > 0.99 * crit));
}

/// The rows of `alpha0` replay; this also keeps every helper of `tests/common/` in use in
/// this test file.
#[test]
fn the_ideal_part_replays() {
    let r = common::replay::<f64, _>("alpha0", |a| {
        let data = common::ideal_data::<f64>(a[0]);
        Ok(alpha0(&data.ideal(), a[1], a[2])?.to_array()[common::index(a[3])])
    });
    assert_eq!(r.counts(), (456, 6, 444));
    assert!(r.worst < 16.0);
}
