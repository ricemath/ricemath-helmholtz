//! SVERIF-2: replay of the fresh oracle points (`tests/sverif/generated/fresh_points.tsv`) and
//! checks of statements of `docs/sverif/dod.md` that had no test yet.

mod common;

use common::{
    ancillary_set, fluid_data, gauss_set, ideal_data, index, nonanalytic_set, phase, power_set,
};
use ricemath_helmholtz::ancillary::{
    ancillary_liquid_density, ancillary_pressure, ancillary_vapor_density,
};
use ricemath_helmholtz::flash::FlashPhase;
use ricemath_helmholtz::residual::{alphar, gauss_terms, nonanalytic_terms, power_terms};
use ricemath_helmholtz::virial::{boyle_temperature, virial_b, virial_c};
use ricemath_helmholtz::{Error, Float, alpha0};
use ricemath_helmholtz::{density_pt, flash_pt, saturation_p, saturation_t, state};

// The bounds are the per-function limits in PLAN.md, rather than a fitted tolerance.
fn tolerance<T: Float>(name: &str) -> f64 {
    let single = T::MANTISSA_DIGITS == 24;
    match name {
        "gauss_terms" => {
            if single {
                64.0
            } else {
                32.0
            }
        }
        "nonanalytic_terms" | "state" => {
            if single {
                256.0
            } else {
                128.0
            }
        }
        _ => 16.0,
    }
}

struct Point {
    function: String,
    a: Vec<f64>,
    oracle: f64,
    scale: f64,
}

fn num(s: &str) -> f64 {
    s.parse::<f64>().unwrap_or_else(|e| panic!("{s}: {e}"))
}

fn points() -> Vec<Point> {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            let n = c.len();
            Point {
                function: c[0].to_string(),
                a: c[1..n - 3]
                    .iter()
                    .filter(|s| **s != "-")
                    .map(|s| num(s))
                    .collect(),
                oracle: num(c[n - 3]),
                scale: num(c[n - 2]),
            }
        })
        .collect()
}

fn eval<T: Float>(p: &Point) -> Result<T, Error> {
    let a: Vec<T> = p.a.iter().map(|&v| T::from_f64(v)).collect();
    let data = fluid_data::<T>(p.a[0].min(2.0));
    let fl = data.fluid();
    match p.function.as_str() {
        "alpha0" => {
            let data = ideal_data::<T>(p.a[0]);
            Ok(alpha0(&data.ideal(), a[1], a[2])?.to_array()[index(p.a[3])])
        }
        "power_terms" => {
            Ok(power_terms(&power_set::<T>(p.a[0]), a[1], a[2])?.to_array()[index(p.a[3])])
        }
        "gauss_terms" => {
            Ok(gauss_terms(&gauss_set::<T>(p.a[0]), a[1], a[2])?.to_array()[index(p.a[3])])
        }
        "nonanalytic_terms" => Ok(
            nonanalytic_terms(&nonanalytic_set::<T>(p.a[0]), a[1], a[2])?.to_array()[index(p.a[3])],
        ),
        "alphar" => Ok(alphar(&fl.residual, a[1], a[2])?.to_array()[index(p.a[3])]),
        "state" => Ok(state(&fl, a[1], a[2])?.to_array()[index(p.a[3])]),
        "density_pt" => density_pt(&fl, a[1], a[2], phase(p.a[3])),
        "flash_pt" => {
            let f = flash_pt(&fl, a[1], a[2])?;
            let label = match f.phase {
                FlashPhase::Liquid => T::ZERO,
                FlashPhase::Vapor => T::ONE,
                FlashPhase::Supercritical => T::TWO,
                _ => panic!("unexpected phase"),
            };
            Ok([f.rho, label]
                .into_iter()
                .chain(f.state.to_array())
                .nth(index(p.a[3]))
                .unwrap())
        }
        "saturation_t" => {
            let s = saturation_t(&fl, a[1], a[2], a[3])?;
            Ok([s.p, s.rho_l, s.rho_v][index(p.a[4])])
        }
        "saturation_p" => {
            let s = saturation_p(&fl, a[1], a[2], a[3], a[4])?;
            Ok([s.t, s.rho_l, s.rho_v][index(p.a[5])])
        }
        "ancillary_pressure" => ancillary_pressure(&ancillary_set::<T>(p.a[0]), a[1], a[2], a[3]),
        "ancillary_liquid_density" => {
            ancillary_liquid_density(&ancillary_set::<T>(p.a[0]), a[1], a[2], a[3])
        }
        "ancillary_vapor_density" => {
            ancillary_vapor_density(&ancillary_set::<T>(p.a[0]), a[1], a[2], a[3])
        }
        "virial_b" => virial_b(&fl, a[1]),
        "virial_c" => virial_c(&fl, a[1]),
        "boyle_temperature" => boyle_temperature(&fl, a[1], a[2]),
        other => panic!("unknown function {other}"),
    }
}

fn replay_fresh<T: Float>() -> usize {
    let eps = T::EPSILON.to_f64();
    let mut failures = Vec::new();
    let all = points();
    for p in &all {
        if T::MANTISSA_DIGITS == 24 && p.scale < 1e-30 {
            continue;
        }
        assert!(p.oracle.is_finite() && p.scale.is_finite() && p.scale >= 0.0);
        let bound = tolerance::<T>(&p.function) * eps * p.scale;
        match eval::<T>(p) {
            Ok(y) => {
                let err = (y.to_f64() - p.oracle).abs();
                if err.is_nan() || err > bound {
                    failures.push(format!(
                        "{}{:?}: got {:e}, oracle {:e}, err {err:e}, bound {bound:e}",
                        p.function,
                        p.a,
                        y.to_f64(),
                        p.oracle
                    ));
                }
            }
            Err(e) => failures.push(format!("{}{:?}: error {e:?}", p.function, p.a)),
        }
    }
    assert!(failures.is_empty(), "failed fresh points: {failures:#?}");
    all.len()
}

#[test]
fn fresh_points_f64() {
    assert!(replay_fresh::<f64>() >= 500);
}

#[test]
fn fresh_points_f32() {
    assert!(replay_fresh::<f32>() >= 500);
}

#[test]
fn fresh_points_header_names_the_generator() {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    let first = text.lines().next().unwrap_or("");
    assert!(first.starts_with("# generator: tools/sverif/fresh_points.py "));
    assert!(first.contains(" mpmath "));
}

#[test]
fn fresh_points_are_not_fixture_rows() {
    let mut keys: std::collections::HashSet<(String, Vec<u64>)> = std::collections::HashSet::new();
    for text in [
        include_str!("fixtures/values.tsv"),
        include_str!("fixtures/values_f32.tsv"),
    ] {
        for l in text.lines().filter(|l| !l.starts_with('#')) {
            let c: Vec<&str> = l.split('\t').collect();
            let args: Vec<u64> = c[1..]
                .iter()
                .take(7)
                .filter_map(|s| s.parse::<f64>().ok())
                .map(f64::to_bits)
                .collect();
            keys.insert((c[0].to_string(), args));
        }
    }
    for p in points() {
        let args: Vec<u64> = p.a.iter().map(|v| v.to_bits()).collect();
        assert!(
            !keys.contains(&(p.function.clone(), args)),
            "{} {:?} is a fixture row",
            p.function,
            p.a
        );
    }
}

/// Keeps the shared helper in use (every item of `common` is reachable from `replay`).
#[test]
fn shared_replay_helper_runs_virial() {
    let r = common::replay::<f64, _>("virial_b", |a| {
        virial_b(&fluid_data::<f64>(a[0].to_f64()).fluid(), a[1])
    });
    assert!(r.counts().0 > 0);
}

#[test]
fn virial_rejects_bad_temperature() {
    let f = fluid_data::<f64>(1.0);
    let fl = f.fluid();
    for t in [0.0, -1.0, f64::NAN] {
        assert!(
            matches!(virial_b(&fl, t), Err(Error::InvalidInput { .. })),
            "{t}"
        );
    }
}

#[test]
fn ancillary_at_critical_is_critical_value() {
    let terms = ancillary_set::<f64>(1.0);
    assert_eq!(
        ancillary_pressure(&terms, 400.0, 4.0e6, 400.0).ok(),
        Some(4.0e6)
    );
}

/// Given every function in the original scope, independent fresh values must be replayed.
#[test]
fn fresh_points_cover_the_scope() {
    let all = points();
    for name in [
        "alpha0",
        "power_terms",
        "gauss_terms",
        "nonanalytic_terms",
        "alphar",
        "state",
        "density_pt",
        "saturation_t",
        "saturation_p",
        "ancillary_pressure",
        "ancillary_liquid_density",
        "ancillary_vapor_density",
        "virial_b",
        "virial_c",
        "boyle_temperature",
        "flash_pt",
    ] {
        assert!(
            all.iter().any(|p| p.function == name),
            "missing fresh points for {name}"
        );
    }
}

/// Given invalid caller data, validation must name the coefficient or fluid field.
#[test]
fn coefficient_and_fluid_boundaries() {
    let data = fluid_data::<f64>(1.0);
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let mut f = data.fluid();
        f.r = bad;
        assert!(matches!(
            f.check(),
            Err(Error::InvalidInput { name: "r", .. })
        ));
    }
    let mut f = data.fluid();
    f.rho_max = f.rho_crit;
    assert!(matches!(
        f.check(),
        Err(Error::InvalidInput {
            name: "rho_max",
            ..
        })
    ));
    for bad in [0, 65] {
        let mut terms = power_set::<f64>(1.0);
        terms[0].d = bad;
        assert!(matches!(
            power_terms(&terms, 0.731, 1.37),
            Err(Error::InvalidInput { name: "d", .. })
        ));
    }
    for bad in [0.0, 0.500_001, f64::NAN] {
        let mut terms = nonanalytic_set::<f64>(1.0);
        terms[0].beta = bad;
        assert!(matches!(
            nonanalytic_terms(&terms, 0.731, 1.37),
            Err(Error::InvalidInput { name: "beta", .. })
        ));
    }
}

/// Given the recheck report, its final grade must match the lowest open finding.
#[test]
fn report_grade_matches_open_findings() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = root.join("docs/sverif/report.md");
    // The published crate omits repository verification documents.
    if !root.join("docs/sverif/dod.md").exists() {
        return;
    }
    let report = std::fs::read_to_string(path).unwrap();
    let ranks = ["A", "B", "C", "D", "F"];
    let mut worst = 0;
    let mut findings = 0;
    for line in report.lines().filter(|line| line.starts_with("| F")) {
        let cells: Vec<_> = line.split('|').map(str::trim).collect();
        let rank = ranks.iter().position(|grade| *grade == cells[2]).unwrap();
        assert!(matches!(cells[3], "open" | "closed" | "limit"));
        assert!(cells[4].len() > 35, "finding needs reproducible evidence");
        if cells[3] != "closed" {
            worst = worst.max(rank);
        }
        findings += 1;
    }
    assert!(findings > 0, "report must assess findings explicitly");
    let last = report.lines().last().unwrap();
    let fields: Vec<_> = last.split_whitespace().collect();
    assert_eq!(fields.len(), 4);
    assert_eq!(fields[0], "SVERIF:");
    assert_eq!(fields[1], ranks[worst]);
    assert_eq!(fields[2].len(), 10);
    assert_eq!(fields[3].len(), 40);
    assert!(fields[3].bytes().all(|byte| byte.is_ascii_hexdigit()));
}

/// Given every original statement, the recheck records an outcome and evidence.
#[test]
fn report_covers_statements_and_open_followups() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = root.join("docs/sverif/report.md");
    if !root.join("docs/sverif/dod.md").exists() {
        return;
    }
    let report = std::fs::read_to_string(path).unwrap();
    let dod = std::fs::read_to_string(root.join("docs/sverif/dod.md")).unwrap();
    let followups = std::fs::read_to_string(root.join("docs/sverif/followups.md")).unwrap();
    for line in dod.lines().filter(|line| line.starts_with("| D")) {
        let id = line.split('|').nth(1).unwrap().trim();
        let prefix = format!("| {id} |");
        let row = report
            .lines()
            .find(|line| line.starts_with(&prefix))
            .unwrap();
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        assert!(matches!(cells[2], "yes" | "no" | "SKIPPED"));
        assert!(cells[3].len() > 35, "{id}: evidence or reason required");
        if cells[2] != "yes" {
            assert!(
                followups.lines().any(|line| line.starts_with(&prefix)),
                "{id}: open follow-up required"
            );
        }
    }
}
