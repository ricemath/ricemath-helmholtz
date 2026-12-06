//! Deterministic validation measurements from the shared fixture replay.

use ricemath_helmholtz::{
    Derivs, Error, FlashPhase, Float, alpha0, alphar, ancillary_liquid_density, ancillary_pressure,
    ancillary_vapor_density, boyle_temperature, density_pt, flash_pt, gauss_terms,
    nonanalytic_terms, power_terms, saturation_p, saturation_t, state, virial_b, virial_c,
};

use common::{ancillary_set, fluid_data, gauss_set, ideal_data, index, nonanalytic_set, power_set};

type Entry<T> = (&'static str, fn(&[T]) -> Result<T, Error>);

fn args<T: Float, const N: usize>(a: &[T]) -> Result<[T; N], Error> {
    a.try_into().map_err(|_| Error::InvalidInput {
        name: "fixture",
        reason: "wrong argument count",
    })
}

fn pick<T: Float>(values: impl IntoIterator<Item = T>, code: T) -> Result<T, Error> {
    values
        .into_iter()
        .nth(index(code.to_f64())?)
        .ok_or(Error::InvalidInput {
            name: "fixture",
            reason: "invalid output code",
        })
}

fn deriv<T: Float>(value: Derivs<T>, code: T) -> Result<T, Error> {
    pick(value.to_array(), code)
}

fn energies<T: Float>() -> [Entry<T>; 5] {
    [
        ("alpha0", |a| {
            let [set, d, t, out] = args(a)?;
            deriv(alpha0(&ideal_data::<T>(set.to_f64())?.ideal(), d, t)?, out)
        }),
        ("power_terms", |a| {
            let [set, d, t, out] = args(a)?;
            deriv(power_terms(&power_set::<T>(set.to_f64())?, d, t)?, out)
        }),
        ("gauss_terms", |a| {
            let [set, d, t, out] = args(a)?;
            deriv(gauss_terms(&gauss_set::<T>(set.to_f64())?, d, t)?, out)
        }),
        ("nonanalytic_terms", |a| {
            let [set, d, t, out] = args(a)?;
            deriv(
                nonanalytic_terms(&nonanalytic_set::<T>(set.to_f64())?, d, t)?,
                out,
            )
        }),
        ("alphar", |a| {
            let [set, d, t, out] = args(a)?;
            let f = fluid_data::<T>(set.to_f64())?;
            deriv(alphar(&f.fluid().residual, d, t)?, out)
        }),
    ]
}

fn states<T: Float>() -> [Entry<T>; 4] {
    [
        ("state", |a| {
            let [set, t, rho, out] = args(a)?;
            let f = fluid_data::<T>(set.to_f64())?;
            pick(state(&f.fluid(), t, rho)?.to_array(), out)
        }),
        ("density_pt", |a| {
            let [set, p, t, phase] = args(a)?;
            let f = fluid_data::<T>(set.to_f64())?;
            density_pt(&f.fluid(), p, t, common::phase(phase.to_f64())?)
        }),
        ("saturation_t", |a| {
            let [set, t, liquid, vapor, out] = args(a)?;
            let f = fluid_data::<T>(set.to_f64())?;
            let s = saturation_t(&f.fluid(), t, liquid, vapor)?;
            pick([s.p, s.rho_l, s.rho_v], out)
        }),
        ("saturation_p", |a| {
            let [set, p, t, liquid, vapor, out] = args(a)?;
            let f = fluid_data::<T>(set.to_f64())?;
            let s = saturation_p(&f.fluid(), p, t, liquid, vapor)?;
            pick([s.t, s.rho_l, s.rho_v], out)
        }),
    ]
}

fn remaining<T: Float>() -> [Entry<T>; 7] {
    [
        ("ancillary_pressure", |a| {
            let [set, tc, pc, t] = args(a)?;
            ancillary_pressure(&ancillary_set::<T>(set.to_f64())?, tc, pc, t)
        }),
        ("ancillary_liquid_density", |a| {
            let [set, tc, rc, t] = args(a)?;
            ancillary_liquid_density(&ancillary_set::<T>(set.to_f64())?, tc, rc, t)
        }),
        ("ancillary_vapor_density", |a| {
            let [set, tc, rc, t] = args(a)?;
            ancillary_vapor_density(&ancillary_set::<T>(set.to_f64())?, tc, rc, t)
        }),
        ("virial_b", |a| {
            let [set, t] = args(a)?;
            virial_b(&fluid_data::<T>(set.to_f64())?.fluid(), t)
        }),
        ("virial_c", |a| {
            let [set, t] = args(a)?;
            virial_c(&fluid_data::<T>(set.to_f64())?.fluid(), t)
        }),
        ("boyle_temperature", |a| {
            let [set, lo, hi] = args(a)?;
            boyle_temperature(&fluid_data::<T>(set.to_f64())?.fluid(), lo, hi)
        }),
        ("flash_pt", |a| {
            let [set, p, t, out] = args(a)?;
            let f = fluid_data::<T>(set.to_f64())?;
            let r = flash_pt(&f.fluid(), p, t)?;
            let phase = match r.phase {
                FlashPhase::Liquid => T::ZERO,
                FlashPhase::Vapor => T::ONE,
                FlashPhase::Supercritical => T::TWO,
                _ => {
                    return Err(Error::NoValue {
                        reason: "unknown phase",
                    });
                }
            };
            pick([r.rho, phase].into_iter().chain(r.state.to_array()), out)
        }),
    ]
}

fn entries<T: Float>() -> impl Iterator<Item = Entry<T>> {
    energies().into_iter().chain(states()).chain(remaining())
}

fn line<T: Float>((name, f): Entry<T>, kind: &str) -> Result<String, Error> {
    let report = common::replay::<T, _>(name, f)?;
    let k = common::rows::<T>()?
        .into_iter()
        .filter(|r| r.function == name && r.error.is_none())
        .map(|r| r.k)
        .fold(0.0_f64, f64::max);
    assert!(report.worst <= k);
    let (rows, error_rows, x_rows) = report.counts();
    Ok(format!(
        "  {{\"function\":\"{name}\",\"type\":\"{kind}\",\"rows\":{rows},\"error_rows\":{error_rows},\"x_rows\":{x_rows},\"worst\":{:.3e},\"k\":{k:.3e}}}",
        report.worst
    ))
}

fn render() -> Result<String, Error> {
    let mut lines = Vec::new();
    for (f64_entry, f32_entry) in entries::<f64>().zip(entries::<f32>()) {
        lines.push(line(f64_entry, "f64")?);
        lines.push(line(f32_entry, "f32")?);
    }
    Ok(format!("[\n{}\n]\n", lines.join(",\n")))
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("expected output path as first argument")?;
    std::fs::write(path, render()?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn fixture_codes_reject_invalid_values() {
        for code in [-1.0, 0.5, f64::NAN, f64::INFINITY, 1_000_001.0] {
            assert!(super::common::index(code).is_err());
        }
        assert_eq!(super::common::index(0.0).unwrap(), 0);
        assert_eq!(super::common::index(1_000_000.0).unwrap(), 1_000_000);
    }

    #[test]
    fn report_matches_committed_measurements_byte_for_byte() {
        assert_eq!(
            super::render().unwrap(),
            include_str!("../docs/validation-report.json")
        );
    }

    #[test]
    fn report_covers_all_functions_and_types_deterministically() {
        let first = super::render().unwrap();
        assert_eq!(first, super::render().unwrap());
        assert_eq!(first.lines().count(), 34);
        let expected = [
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
        ];
        for (line, (name, kind)) in first.lines().skip(1).zip(
            expected
                .into_iter()
                .flat_map(|name| [(name, "f64"), (name, "f32")]),
        ) {
            assert!(line.starts_with(&format!("  {{\"function\":\"{name}\",\"type\":\"{kind}\",")));
        }
    }
}

// Checked fixture access for this executable; integration tests retain their shared helper.
mod common {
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

    fn invalid() -> Error {
        Error::InvalidInput {
            name: "fixture",
            reason: "invalid fixture data",
        }
    }

    fn item<T>(values: &[T], position: usize) -> Result<&T, Error> {
        values.get(position).ok_or_else(invalid)
    }

    fn num(field: &str) -> Result<f64, Error> {
        field.parse().map_err(|_| invalid())
    }

    fn opt(field: &str) -> Result<Option<f64>, Error> {
        (field != "-").then(|| num(field)).transpose()
    }

    fn fixture_text(name: &str) -> Result<String, Error> {
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
            .iter()
            .collect();
        fs::read_to_string(&path).map_err(|_| invalid())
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
    pub(crate) fn rows<T: Float>() -> Result<Vec<Row>, Error> {
        let name = file_of::<T>();
        let text = fixture_text(name)?;
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns = "function\ta1\ta2\ta3\ta4\ta5\ta6\ta7\terror\to\tscale\tk\tx\tmono\tgroup";
        assert_eq!(lines.next(), Some(columns), "{name}: column line");
        lines
            .map(|l| {
                let f: Vec<&str> = l.split('\t').collect();
                assert_eq!(f.len(), 15, "{name}: bad row {l:?}");
                let [
                    function,
                    a1,
                    a2,
                    a3,
                    a4,
                    a5,
                    a6,
                    a7,
                    error,
                    o,
                    scale,
                    k,
                    x,
                    mono,
                    group,
                ] = <[&str; 15]>::try_from(f.as_slice()).map_err(|_| invalid())?;
                let value = error == "-";
                Ok(Row {
                    function: function.to_string(),
                    args: [a1, a2, a3, a4, a5, a6, a7]
                        .into_iter()
                        .filter_map(|v| opt(v).transpose())
                        .collect::<Result<_, _>>()?,
                    error: (!value).then(|| error.to_string()),
                    o: if value { num(o)? } else { f64::NAN },
                    scale: if value { num(scale)? } else { f64::NAN },
                    k: if value { num(k)? } else { f64::NAN },
                    x: opt(x)?,
                    mono: mono.to_string(),
                    group: group.to_string(),
                })
            })
            .collect()
    }

    /// A small non-negative integer code as `usize` (set, fluid, phase, output index).
    pub(crate) fn index(code: f64) -> Result<usize, Error> {
        if !(0.0..=1e6).contains(&code) || code.fract().to_bits() != 0 {
            return Err(invalid());
        }
        format!("{code:.0}").parse().map_err(|_| invalid())
    }

    /// The phase of a code: 0 liquid, 1 vapor, 2 stable.
    pub(crate) fn phase(code: f64) -> Result<Phase, Error> {
        match index(code)? {
            0 => Ok(Phase::Liquid),
            1 => Ok(Phase::Vapor),
            2 => Ok(Phase::Stable),
            _ => Err(invalid()),
        }
    }

    /// The groups of one field of `cases.tsv`: each group is a list of numbers.
    fn field(kind: &str, code: f64, name: &str) -> Result<Vec<Vec<f64>>, Error> {
        let text = fixture_text("cases.tsv")?;
        let want = index(code)?.to_string();
        for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let f: Vec<&str> = line.split('\t').collect();
            assert_eq!(f.len(), 4, "cases.tsv: bad row {line:?}");
            let [row_kind, row_code, row_name, value] =
                <[&str; 4]>::try_from(f.as_slice()).map_err(|_| invalid())?;
            if row_kind == kind && row_code == want && row_name == name {
                if value == "-" {
                    return Ok(Vec::new());
                }
                return value
                    .split(';')
                    .map(|g| g.split(',').map(num).collect::<Result<_, _>>())
                    .collect();
            }
        }
        Err(invalid())
    }

    fn t<T: Float>(v: f64) -> T {
        T::from_f64(v)
    }

    fn u(v: f64) -> Result<u32, Error> {
        u32::try_from(index(v)?).map_err(|_| invalid())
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
            let [a1, a2, c] = self.consts;
            Ideal {
                a1,
                a2,
                c,
                power: &self.power,
                planck: &self.planck,
            }
        }
    }

    /// The ideal set of a code.
    pub(crate) fn ideal_data<T: Float>(code: f64) -> Result<IdealData<T>, Error> {
        let constants = field("ideal", code, "const")?;
        let c = item(&constants, 0)?;
        Ok(IdealData {
            consts: [t(*item(c, 0)?), t(*item(c, 1)?), t(*item(c, 2)?)],
            power: field("ideal", code, "power")?
                .iter()
                .map(|g| {
                    Ok(IdealPower {
                        n: t(*item(g, 0)?),
                        t: t(*item(g, 1)?),
                    })
                })
                .collect::<Result<_, _>>()?,
            planck: field("ideal", code, "planck")?
                .iter()
                .map(|g| {
                    Ok(PlanckEinstein {
                        v: t(*item(g, 0)?),
                        theta: t(*item(g, 1)?),
                    })
                })
                .collect::<Result<_, _>>()?,
        })
    }

    /// The power set of a code.
    pub(crate) fn power_set<T: Float>(code: f64) -> Result<Vec<PowerTerm<T>>, Error> {
        field("power", code, "terms")?
            .iter()
            .map(|g| {
                Ok(PowerTerm {
                    n: t(*item(g, 0)?),
                    d: u(*item(g, 1)?)?,
                    t: t(*item(g, 2)?),
                    l: u(*item(g, 3)?)?,
                    gamma: t(*item(g, 4)?),
                })
            })
            .collect()
    }

    /// The Gaussian set of a code (code 0: no terms).
    pub(crate) fn gauss_set<T: Float>(code: f64) -> Result<Vec<GaussTerm<T>>, Error> {
        if index(code)? == 0 {
            return Ok(Vec::new());
        }
        field("gauss", code, "terms")?
            .iter()
            .map(|g| {
                Ok(GaussTerm {
                    n: t(*item(g, 0)?),
                    d: u(*item(g, 1)?)?,
                    t: t(*item(g, 2)?),
                    eta: t(*item(g, 3)?),
                    beta: t(*item(g, 4)?),
                    gamma: t(*item(g, 5)?),
                    epsilon: t(*item(g, 6)?),
                })
            })
            .collect()
    }

    /// The non-analytic set of a code (code 0: no terms).
    pub(crate) fn nonanalytic_set<T: Float>(code: f64) -> Result<Vec<NonAnalyticTerm<T>>, Error> {
        if index(code)? == 0 {
            return Ok(Vec::new());
        }
        field("nonanalytic", code, "terms")?
            .iter()
            .map(|g| {
                Ok(NonAnalyticTerm {
                    n: t(*item(g, 0)?),
                    a: t(*item(g, 1)?),
                    b: t(*item(g, 2)?),
                    beta: t(*item(g, 3)?),
                    big_a: t(*item(g, 4)?),
                    big_b: t(*item(g, 5)?),
                    big_c: t(*item(g, 6)?),
                    big_d: t(*item(g, 7)?),
                })
            })
            .collect()
    }

    /// The ancillary set of a code.
    pub(crate) fn ancillary_set<T: Float>(code: f64) -> Result<Vec<AncillaryTerm<T>>, Error> {
        field("ancillary", code, "terms")?
            .iter()
            .map(|g| {
                Ok(AncillaryTerm {
                    n: t(*item(g, 0)?),
                    t: t(*item(g, 1)?),
                })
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
            let [
                t_red,
                rho_red,
                r,
                molar_mass,
                t_crit,
                p_crit,
                rho_crit,
                rho_max,
            ] = self.scalars;
            Fluid {
                t_red,
                rho_red,
                r,
                molar_mass,
                t_crit,
                p_crit,
                rho_crit,
                rho_max,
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
    pub(crate) fn fluid_data<T: Float>(code: f64) -> Result<FluidData<T>, Error> {
        let one = |name: &str| -> Result<f64, Error> {
            let groups = field("fluid", code, name)?;
            Ok(*item(item(&groups, 0)?, 0)?)
        };
        let scalars = SCALARS
            .into_iter()
            .map(|name| one(name).map(t))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(FluidData {
            scalars: scalars.try_into().map_err(|_| invalid())?,
            ideal: ideal_data(one("ideal")?)?,
            power: power_set(one("power")?)?,
            gauss: gauss_set(one("gauss")?)?,
            nonanalytic: nonanalytic_set(one("nonanalytic")?)?,
        })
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
    fn self_check<T: Float>() -> Result<(), Error> {
        assert_eq!(phase(2.0)?, Phase::Stable);
        assert_eq!(ideal_data::<T>(2.0)?.ideal().power.len(), 3);
        assert_eq!(power_set::<T>(3.0)?.len(), 3);
        assert_eq!(gauss_set::<T>(1.0)?.len(), 2);
        assert_eq!(nonanalytic_set::<T>(2.0)?.len(), 1);
        assert_eq!(ancillary_set::<T>(1.0)?.len(), 4);
        let f = fluid_data::<T>(2.0)?;
        let f = f.fluid();
        assert!(f.check().is_ok() && f.rho_max > f.rho_crit);
        assert_eq!(f.residual.nonanalytic.len(), 1);
        Ok(())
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
    pub(crate) fn replay<T: Float, F: Fn(&[T]) -> Result<T, Error>>(
        function: &str,
        f: F,
    ) -> Result<Report, Error> {
        let file = file_of::<T>();
        self_check::<T>()?;
        let eps = T::EPSILON.to_f64();
        let mut report = Report::default();
        let mut failures = Vec::new();
        let mut last: HashMap<String, (f64, f64)> = HashMap::new();
        for r in rows::<T>()?.iter().filter(|r| r.function == function) {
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
        Ok(report)
    }
}
