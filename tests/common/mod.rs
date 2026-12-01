//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/values.tsv` (f64) or
//! `values_f32.tsv` (f32). The rules of the routes O, X and P are written in the header of
//! each fixture file and in the doc of [`replay`]. The helper collects every failed check and
//! panics at the end with the text `failed rows` and the list. `tests/replay_guard.rs` proves
//! that the helper rejects wrong results.
//!
//! A function under test is given as a closure of the numeric arguments of the row, in the
//! order of the fixture key (`a[0]` is `a1`; a column `-` is no argument). Code arguments go
//! through [`index`], [`phase`] and the set readers of `tests/fixtures/cases.tsv`:
//! [`ideal_data`], [`power_set`], [`gauss_set`], [`nonanalytic_set`], [`ancillary_set`] and
//! [`fluid_data`]. Example: `|a| Ok(alpha0(&ideal_data(a[0]).ideal(), a[1], a[2])?.to_array()[index(a[3])])`.
//!
//! Every item here is reachable from [`replay`], so a test file that calls it uses them all
//! (no dead code in any test crate).

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use ricemath_helmholtz::{
    AncillaryTerm, Error, Float, Fluid, GaussTerm, Ideal, IdealPower, NonAnalyticTerm, Phase,
    PlanckEinstein, PowerTerm, Residual,
};

/// One data row of a fixture file.
#[derive(Clone, Debug)]
pub(crate) struct Row {
    /// The function name.
    pub(crate) function: String,
    /// The arguments `a1` to `a7` that are not `-`, as `f64` (exact values of the type).
    pub(crate) args: Vec<f64>,
    /// `None`, or the expected error: `NoValue` or `InvalidInput:<name>`.
    pub(crate) error: Option<String>,
    /// Route O: the oracle value (rounded to `f64`).
    pub(crate) o: f64,
    /// The scale of the bound.
    pub(crate) scale: f64,
    /// The tolerance factor of the bound.
    pub(crate) k: f64,
    /// Route X: the numpy/scipy value, where the row has one.
    pub(crate) x: Option<f64>,
    /// Route P: `up`, `down` or `-`.
    pub(crate) mono: String,
    /// The group of the monotonic check.
    pub(crate) group: String,
}

fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

fn opt(field: &str) -> Option<f64> {
    (field != "-").then(|| num(field))
}

fn fixture_text(name: &str) -> String {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The name of the fixture file of the type `T`.
pub(crate) fn file_of<T: Float>() -> &'static str {
    if T::MANTISSA_DIGITS == 53 {
        "values.tsv"
    } else {
        "values_f32.tsv"
    }
}

/// Reads every data row of the fixture file of the type `T` (the `#` lines are the header).
pub(crate) fn rows<T: Float>() -> Vec<Row> {
    let name = file_of::<T>();
    let text = fixture_text(name);
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns = "function\ta1\ta2\ta3\ta4\ta5\ta6\ta7\terror\to\tscale\tk\tx\tmono\tgroup";
    assert_eq!(lines.next(), Some(columns), "{name}: column line");
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 15, "{name}: bad row {l:?}");
            let value = f[8] == "-";
            Row {
                function: f[0].to_string(),
                args: f[1..8].iter().filter_map(|v| opt(v)).collect(),
                error: (!value).then(|| f[8].to_string()),
                o: if value { num(f[9]) } else { f64::NAN },
                scale: if value { num(f[10]) } else { f64::NAN },
                k: if value { num(f[11]) } else { f64::NAN },
                x: opt(f[12]),
                mono: f[13].to_string(),
                group: f[14].to_string(),
            }
        })
        .collect()
}

/// A small non-negative integer code as `usize` (set, fluid, phase, output index).
pub(crate) fn index(code: f64) -> usize {
    assert!(
        (0.0..=1e6).contains(&code) && code.fract().to_bits() == 0,
        "bad code {code}"
    );
    format!("{code:.0}")
        .parse()
        .unwrap_or_else(|e| panic!("bad code {code}: {e}"))
}

/// The phase of a code: 0 liquid, 1 vapor, 2 stable.
pub(crate) fn phase(code: f64) -> Phase {
    match index(code) {
        0 => Phase::Liquid,
        1 => Phase::Vapor,
        2 => Phase::Stable,
        _ => panic!("no phase code {code}"),
    }
}

/// The groups of one field of `cases.tsv`: each group is a list of numbers.
fn field(kind: &str, code: f64, name: &str) -> Vec<Vec<f64>> {
    let text = fixture_text("cases.tsv");
    let want = index(code).to_string();
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 4, "cases.tsv: bad row {line:?}");
        if f[0] == kind && f[1] == want && f[2] == name {
            if f[3] == "-" {
                return Vec::new();
            }
            return f[3]
                .split(';')
                .map(|g| g.split(',').map(num).collect())
                .collect();
        }
    }
    panic!("cases.tsv: no {kind} {want} {name}")
}

fn t<T: Float>(v: f64) -> T {
    T::from_f64(v)
}

fn u(v: f64) -> u32 {
    u32::try_from(index(v)).unwrap_or_else(|e| panic!("bad exponent {v}: {e}"))
}

/// An ideal set with owned term vectors.
#[derive(Clone, Debug)]
pub(crate) struct IdealData<T> {
    consts: [T; 3],
    power: Vec<IdealPower<T>>,
    planck: Vec<PlanckEinstein<T>>,
}

impl<T: Float> IdealData<T> {
    /// The borrowed form that the crate takes.
    pub(crate) fn ideal(&self) -> Ideal<'_, T> {
        Ideal {
            a1: self.consts[0],
            a2: self.consts[1],
            c: self.consts[2],
            power: &self.power,
            planck: &self.planck,
        }
    }
}

/// The ideal set of a code.
pub(crate) fn ideal_data<T: Float>(code: f64) -> IdealData<T> {
    let c = &field("ideal", code, "const")[0];
    IdealData {
        consts: [t(c[0]), t(c[1]), t(c[2])],
        power: field("ideal", code, "power")
            .iter()
            .map(|g| IdealPower {
                n: t(g[0]),
                t: t(g[1]),
            })
            .collect(),
        planck: field("ideal", code, "planck")
            .iter()
            .map(|g| PlanckEinstein {
                v: t(g[0]),
                theta: t(g[1]),
            })
            .collect(),
    }
}

/// The power set of a code.
pub(crate) fn power_set<T: Float>(code: f64) -> Vec<PowerTerm<T>> {
    field("power", code, "terms")
        .iter()
        .map(|g| PowerTerm {
            n: t(g[0]),
            d: u(g[1]),
            t: t(g[2]),
            l: u(g[3]),
            gamma: t(g[4]),
        })
        .collect()
}

/// The Gaussian set of a code (code 0: no terms).
pub(crate) fn gauss_set<T: Float>(code: f64) -> Vec<GaussTerm<T>> {
    if index(code) == 0 {
        return Vec::new();
    }
    field("gauss", code, "terms")
        .iter()
        .map(|g| GaussTerm {
            n: t(g[0]),
            d: u(g[1]),
            t: t(g[2]),
            eta: t(g[3]),
            beta: t(g[4]),
            gamma: t(g[5]),
            epsilon: t(g[6]),
        })
        .collect()
}

/// The non-analytic set of a code (code 0: no terms).
pub(crate) fn nonanalytic_set<T: Float>(code: f64) -> Vec<NonAnalyticTerm<T>> {
    if index(code) == 0 {
        return Vec::new();
    }
    field("nonanalytic", code, "terms")
        .iter()
        .map(|g| NonAnalyticTerm {
            n: t(g[0]),
            a: t(g[1]),
            b: t(g[2]),
            beta: t(g[3]),
            big_a: t(g[4]),
            big_b: t(g[5]),
            big_c: t(g[6]),
            big_d: t(g[7]),
        })
        .collect()
}

/// The ancillary set of a code.
pub(crate) fn ancillary_set<T: Float>(code: f64) -> Vec<AncillaryTerm<T>> {
    field("ancillary", code, "terms")
        .iter()
        .map(|g| AncillaryTerm {
            n: t(g[0]),
            t: t(g[1]),
        })
        .collect()
}

/// A test fluid with owned sets.
#[derive(Clone, Debug)]
pub(crate) struct FluidData<T> {
    scalars: [T; 8],
    ideal: IdealData<T>,
    power: Vec<PowerTerm<T>>,
    gauss: Vec<GaussTerm<T>>,
    nonanalytic: Vec<NonAnalyticTerm<T>>,
}

impl<T: Float> FluidData<T> {
    /// The borrowed form that the crate takes.
    pub(crate) fn fluid(&self) -> Fluid<'_, T> {
        let s = &self.scalars;
        Fluid {
            t_red: s[0],
            rho_red: s[1],
            r: s[2],
            molar_mass: s[3],
            t_crit: s[4],
            p_crit: s[5],
            rho_crit: s[6],
            rho_max: s[7],
            ideal: self.ideal.ideal(),
            residual: Residual {
                power: &self.power,
                gauss: &self.gauss,
                nonanalytic: &self.nonanalytic,
            },
        }
    }
}

const SCALARS: [&str; 8] = [
    "t_red",
    "rho_red",
    "r",
    "molar_mass",
    "t_crit",
    "p_crit",
    "rho_crit",
    "rho_max",
];

/// The test fluid of a code.
pub(crate) fn fluid_data<T: Float>(code: f64) -> FluidData<T> {
    let one = |name: &str| field("fluid", code, name)[0][0];
    FluidData {
        scalars: SCALARS.map(|n| t(one(n))),
        ideal: ideal_data(one("ideal")),
        power: power_set(one("power")),
        gauss: gauss_set(one("gauss")),
        nonanalytic: nonanalytic_set(one("nonanalytic")),
    }
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error (`NoValue` or `InvalidInput`).
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The largest error of route O, in units of `eps * scale` of its row (the bound is `k`).
    pub(crate) worst: f64,
}

impl Report {
    /// `(rows, error_rows, x_rows)`: the counts that a test compares with the fixture.
    pub(crate) fn counts(&self) -> (usize, usize, usize) {
        (self.rows, self.error_rows, self.x_rows)
    }
}

/// `err <= bound`, false for NaN: the form of every bound check of the helper.
fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

fn error_matches(want: &str, got: Result<f64, Error>) -> bool {
    match want.strip_prefix("InvalidInput:") {
        Some(name) => matches!(got, Err(Error::InvalidInput { name: n, .. }) if n == name),
        None => matches!(
            got,
            Err(Error::NoValue { .. } | Error::NoConvergence { .. })
        ),
    }
}

/// A self-check of the readers of `cases.tsv` (it also keeps every reader in use).
fn self_check<T: Float>() {
    assert_eq!(phase(2.0), Phase::Stable);
    assert_eq!(ideal_data::<T>(2.0).ideal().power.len(), 3);
    assert_eq!(power_set::<T>(3.0).len(), 3);
    assert_eq!(gauss_set::<T>(1.0).len(), 2);
    assert_eq!(nonanalytic_set::<T>(2.0).len(), 1);
    assert_eq!(ancillary_set::<T>(1.0).len(), 4);
    let f = fluid_data::<T>(2.0);
    let f = f.fluid();
    assert!(f.check().is_ok() && f.rho_max > f.rho_crit);
    assert_eq!(f.residual.nonanalytic.len(), 1);
}

/// Replays every row of `function` through `f(args)`, in the type `T`.
///
/// - Column `error`: `NoValue` must give `Error::NoValue` or `Error::NoConvergence`;
///   `InvalidInput:<name>` must give `Error::InvalidInput` with that name.
/// - Route O, other rows: `|y - o| <= k * eps * scale` (a row with scale 0 must give
///   exactly `o`).
/// - Route X: `|y - x| <= k * eps * scale + |x - o|` where the row has an `x`.
/// - Route P, column `mono` (`up` or `down`): over the rows of one `group` in the order of
///   the file, no step against the direction larger than `2 * k * eps * scale` (the larger
///   bound of the two rows).
pub(crate) fn replay<T: Float, F: Fn(&[T]) -> Result<T, Error>>(function: &str, f: F) -> Report {
    let file = file_of::<T>();
    self_check::<T>();
    let eps = T::EPSILON.to_f64();
    let mut report = Report::default();
    let mut failures = Vec::new();
    let mut last: HashMap<String, (f64, f64)> = HashMap::new();
    for r in rows::<T>().iter().filter(|r| r.function == function) {
        report.rows += 1;
        let at = format!("{file} {function}{:?}", r.args);
        let a: Vec<T> = r.args.iter().map(|&v| T::from_f64(v)).collect();
        let got = f(&a).map(Float::to_f64);
        if let Some(want) = &r.error {
            report.error_rows += 1;
            if !error_matches(want, got) {
                failures.push(format!("{at}: expected {want}, got {got:?}"));
            }
            continue;
        }
        let y = match got {
            Ok(y) => y,
            Err(err) => {
                failures.push(format!("{at}: expected {:e}, got the error {err:?}", r.o));
                continue;
            }
        };
        let unit = eps * r.scale;
        let bound = r.k * unit;
        if unit > 0.0 {
            report.worst = report.worst.max((y - r.o).abs() / unit);
        }
        if !within((y - r.o).abs(), bound) {
            failures.push(format!(
                "{at}: route O: got {y:e}, oracle {:e}, error {:e}, bound {bound:e}",
                r.o,
                (y - r.o).abs()
            ));
        }
        if let Some(x) = r.x {
            report.x_rows += 1;
            if !within((y - x).abs(), bound + (x - r.o).abs()) {
                failures.push(format!("{at}: route X: got {y:e}, numpy {x:e}"));
            }
        }
        if r.mono != "-" {
            if let Some(&(py, pb)) = last.get(&r.group) {
                let step = if r.mono == "up" { y - py } else { py - y };
                if !within(-step, 2.0 * bound.max(pb)) {
                    failures.push(format!("{at}: route P: not {}: {py:e} then {y:e}", r.mono));
                }
            }
            last.insert(r.group.clone(), (y, bound));
        }
    }
    assert!(report.rows > 0, "{file}: no rows of {function}");
    assert!(
        failures.is_empty(),
        "{file} {function}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    report
}
