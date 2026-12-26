//! COBOL measured-number calls of the water functions and the coverage of the C uncertainty
//! forms in `cobol/`. The run test builds `cobol/examples/uncertain_water.cob` against the C
//! library. It replays the rows `wat` of `tests/data/uncertain_reference.tsv` (melting and
//! sublimation) and compares the viscosity and conductivity forms with the Rust core, which has
//! no reference rows. It does nothing when `cobc` is absent; the coverage test needs no tool.

mod tool_present;
use tool_present::tool_present;

use ricemath_helmholtz::water_conductivity::{
    water_conductivity_enhanced_propagate, water_conductivity_propagate,
};
use ricemath_helmholtz::water_viscosity::{
    water_viscosity_enhanced_propagate, water_viscosity_propagate,
};
use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn build_and_run() -> Option<String> {
    let root = root();
    if !tool_present("cobc", "--version") {
        return None;
    }
    let ok = Command::new(env!("CARGO"))
        .args([
            "build",
            "--release",
            "-p",
            "ricemath-helmholtz-capi",
            "--offline",
        ])
        .current_dir(&root)
        .status()
        .ok()?
        .success();
    assert!(ok);
    let work = root.join("target/cobol_uncertain_water_test");
    std::fs::create_dir_all(&work).ok()?;
    let exe = work.join("uw");
    let lib = root.join("target/release");
    let built = Command::new("cobc")
        .args(["-x", "-free", "-fstatic-call", "-I"])
        .arg(root.join("cobol/copybooks"))
        .arg("-o")
        .arg(&exe)
        .arg(root.join("cobol/examples/uncertain_water.cob"))
        .arg("-L")
        .arg(&lib)
        .arg("-lricemath_helmholtz_capi")
        .output()
        .ok()?;
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    let out = Command::new(&exe)
        .env("LD_LIBRARY_PATH", &lib)
        .output()
        .ok()?;
    assert!(out.status.success());
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn output() -> Option<String> {
    static CACHE: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    CACHE.get_or_init(build_and_run).clone()
}

struct Row {
    name: String,
    ice: i32,
    t: f64,
    u: f64,
    line: String,
    tokens: Vec<String>,
}

impl Row {
    fn correlated(&self) -> bool {
        self.line.contains(" correlated")
    }
    fn plain_error(&self) -> bool {
        self.line.ends_with("plain-error")
    }
    /// A result line of the first case of a function: t 400 and a `std_dev` of 0.5.
    fn first_case(&self, corr: bool) -> bool {
        self.correlated() == corr
            && self.has_result()
            && self.u.to_bits() == 0.5_f64.to_bits()
            && self.t.to_bits() == 400.0_f64.to_bits()
    }
    fn has_result(&self) -> bool {
        self.line.contains("same-value")
    }
    /// The `std_dev`, then the gradient entries of a result line.
    fn numbers(&self) -> (f64, Vec<f64>) {
        let at = self.tokens.iter().position(|s| s == "same-value").unwrap();
        let sd = self.tokens[at + 2].parse().unwrap();
        let g = self.tokens[at + 4..]
            .iter()
            .take_while(|s| *s != "note")
            .map(|s| s.parse().unwrap())
            .collect();
        (sd, g)
    }
}

fn rows(text: &str) -> Vec<Row> {
    text.lines()
        .filter(|l| l.contains(" case "))
        .map(|l| {
            let f: Vec<String> = l.split_whitespace().map(String::from).collect();
            Row {
                name: f[0].clone(),
                ice: f[4].parse().unwrap(),
                t: f[6].parse().unwrap(),
                u: f[8].parse().unwrap(),
                line: l.trim_end().to_string(),
                tokens: f,
            }
        })
        .collect()
}

fn of<'a>(all: &'a [Row], name: &str) -> Vec<&'a Row> {
    all.iter().filter(|r| r.name == name).collect()
}

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(f64::MIN_POSITIVE)
}

// Given the reference rows `wat`, when each COBOL melting or sublimation -U call runs, then the
// value is the plain value and the std_dev and the gradient agree at 1e-9.
#[test]
fn cobol_water_matches_the_reference() {
    let Some(text) = output() else { return };
    let all = rows(&text);
    let tsv = include_str!("data/uncertain_reference.tsv");
    let mut hits = 0;
    for line in tsv.lines().filter(|l| l.starts_with("wat\t")) {
        let f: Vec<&str> = line.split('\t').collect();
        let (t, u): (f64, f64) = (f[2].parse().unwrap(), f[3].parse().unwrap());
        let (g, sd): (f64, f64) = (f[4].parse().unwrap(), f[5].parse().unwrap());
        let (name, ice) = match f[1] {
            "sublimation_pressure" => ("sublimation_pressure", 0),
            "melting_pressure_Ih" => ("melting_pressure", 0),
            "melting_pressure_III" => ("melting_pressure", 1),
            "melting_pressure_V" => ("melting_pressure", 2),
            "melting_pressure_VI" => ("melting_pressure", 3),
            "melting_pressure_VII" => ("melting_pressure", 4),
            other => panic!("unknown reference function {other}"),
        };
        let r = all
            .iter()
            .find(|r| {
                r.name == name
                    && r.ice == ice
                    && r.t.to_bits() == t.to_bits()
                    && r.u.to_bits() == u.to_bits()
                    && !r.correlated()
            })
            .unwrap_or_else(|| panic!("no COBOL row for {line}"));
        assert!(r.has_result(), "{}", r.line);
        let (rsd, rg) = r.numbers();
        assert!(close(rsd, sd, 1e-9), "{line}: {rsd}");
        assert!(close(rg[0], g, 1e-9), "{line}: {}", rg[0]);
        hits += 1;
    }
    assert_eq!(hits, 36);
}

/// The `std_dev` and the gradient of the Rust core for the first case of a function.
fn core_expected(name: &str, corr: bool) -> (f64, Vec<f64>) {
    let r2 = [[1.0, 0.5], [0.5, 1.0]];
    let mut r4 = [[0.0; 4]; 4];
    let mut r7 = [[0.0; 7]; 7];
    for i in 0..7 {
        r7[i][i] = 1.0;
        if i < 4 {
            r4[i][i] = 1.0;
        }
    }
    r4[0][1] = 0.5;
    r4[1][0] = 0.5;
    r7[0][1] = 0.5;
    r7[1][0] = 0.5;
    let x2 = [400.0, 900.0];
    let u2 = [0.5, 2.0];
    let x4 = [400.0, 900.0, 1.0e-6, 1.0e-7];
    let u4 = [0.5, 2.0, 1.0e-8, 1.0e-9];
    let x7 = [400.0, 900.0, 4200.0, 3800.0, 2.5e-4, 1.0e-6, 1.0e-7];
    let u7 = [0.5, 2.0, 10.0, 10.0, 1e-6, 1e-8, 1e-9];
    match name {
        "water_viscosity" => {
            let p = water_viscosity_propagate(x2, u2, corr.then_some(&r2)).unwrap();
            (p.output.std_dev, p.gradient.to_vec())
        }
        "water_viscosity_enhanced" => {
            let p = water_viscosity_enhanced_propagate(x4, u4, corr.then_some(&r4)).unwrap();
            (p.output.std_dev, p.gradient.to_vec())
        }
        "water_conductivity" => {
            let p = water_conductivity_propagate(x2, u2, corr.then_some(&r2)).unwrap();
            (p.output.std_dev, p.gradient.to_vec())
        }
        _ => {
            let p = water_conductivity_enhanced_propagate(x7, u7, corr.then_some(&r7)).unwrap();
            (p.output.std_dev, p.gradient.to_vec())
        }
    }
}

// Given the viscosity and conductivity forms with plain and correlated inputs, when COBOL runs,
// then the std_dev and every gradient entry agree with the Rust core at 1e-9 (full gradient and
// correlation matrix), and a correlation of 0.5 changes the std_dev.
#[test]
fn cobol_viscosity_and_conductivity_agree_with_the_core() {
    let Some(text) = output() else { return };
    let all = rows(&text);
    let mut compared = 0;
    for (name, corr) in [
        ("water_viscosity", false),
        ("water_viscosity", true),
        ("water_viscosity_enhanced", false),
        ("water_viscosity_enhanced", true),
        ("water_conductivity", false),
        ("water_conductivity", true),
        ("water_conductivity_enhanced", false),
        ("water_conductivity_enhanced", true),
    ] {
        let r = of(&all, name)
            .into_iter()
            .find(|r| r.first_case(corr))
            .unwrap_or_else(|| panic!("no row for {name} {corr}"));
        let (sd, g) = r.numbers();
        let (esd, eg) = core_expected(name, corr);
        assert!(close(sd, esd, 1e-9), "{}: {sd} {esd}", r.line);
        assert_eq!(g.len(), eg.len(), "{}", r.line);
        for (a, b) in g.iter().zip(&eg) {
            assert!(close(*a, *b, 1e-9), "{}: {a} {b}", r.line);
        }
        assert!(r.line.contains("same-value"), "{}", r.line);
        compared += 1;
    }
    assert_eq!(compared, 8);
    for name in [
        "water_viscosity",
        "water_viscosity_enhanced",
        "water_conductivity",
        "water_conductivity_enhanced",
    ] {
        let rs = of(&all, name);
        let find = |c: bool| rs.iter().find(|r| r.first_case(c)).unwrap().numbers().0;
        assert!(
            (find(true) - find(false)).abs() > 1e-3 * find(false),
            "{name}"
        );
    }
}

// Given an exact input set, a negative std_dev, a nominal input out of range and a value near
// the limit, when COBOL runs, then the exact set has std_dev 0 and no note, the negative one
// names std_dev, the range error is the plain error and the near-limit row has a note.
#[test]
fn cobol_water_exact_errors_and_near_limit() {
    let Some(text) = output() else { return };
    let all = rows(&text);
    let names = [
        "water_viscosity",
        "water_viscosity_enhanced",
        "water_conductivity",
        "water_conductivity_enhanced",
        "sublimation_pressure",
        "melting_pressure",
    ];
    for name in names {
        let rs = of(&all, name);
        let exact: Vec<_> = rs.iter().filter(|r| r.u == 0.0 && r.has_result()).collect();
        assert!(!exact.is_empty(), "{name}");
        for r in exact {
            assert_eq!(r.numbers().0.to_bits(), 0, "{}", r.line);
            assert!(r.line.ends_with("note no note"), "{}", r.line);
        }
        let bad: Vec<_> = rs
            .iter()
            .filter(|r| r.line.contains("error std_dev"))
            .collect();
        assert!(!bad.is_empty(), "{name}");
        for r in bad {
            assert!(r.line.contains("error std_dev"), "{}", r.line);
            assert!(r.line.contains("std_dev is negative"), "{}", r.line);
        }
    }
    for name in [
        "water_viscosity",
        "water_conductivity",
        "sublimation_pressure",
        "melting_pressure",
    ] {
        let rs = of(&all, name);
        assert!(rs.iter().any(|r| r.plain_error()), "{name}");
        for r in rs.iter().filter(|r| r.plain_error()) {
            assert!(!r.line.contains("std_dev"), "{}", r.line);
        }
        let near: Vec<_> = rs
            .iter()
            .filter(|r| r.line.contains("note near_limit"))
            .collect();
        assert!(!near.is_empty(), "{name}");
        for r in near {
            assert!(r.has_result() && r.numbers().0 > 0.0, "{}", r.line);
            assert!(r.line.contains("(input"), "{}", r.line);
        }
    }
    assert!(text.contains("text-unavailable unavailable:"));
    assert!(text.trim_end().ends_with("COBOL UNCERTAIN WATER DONE"));
}

/// Functions that have an uncertainty form in the C header and cannot have one in COBOL, each
/// with its reason. "Not written yet" is not a reason. Empty today.
const NO_COBOL_FORM: [(&str, &str); 0] = [];

fn header_functions() -> Vec<String> {
    let header =
        std::fs::read_to_string(root().join("capi/include/ricemath_helmholtz_uncertain.h"))
            .expect("the uncertainty header is read");
    let mut names: Vec<String> = Vec::new();
    for word in header.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        let Some(rest) = word.strip_prefix("rm_helmholtz_") else {
            continue;
        };
        let base = if let Some(b) = rest.strip_suffix("_propagate_f32") {
            b
        } else if let Some(b) = rest.strip_suffix("_propagate") {
            b
        } else if let Some(b) = rest.strip_suffix("_f32_u") {
            b
        } else if let Some(b) = rest.strip_suffix("_u") {
            b
        } else {
            continue;
        };
        // type names such as rm_helmholtz_<name>_u are structs, not calls
        if header.contains(&format!("typedef struct {word}")) {
            continue;
        }
        if !names.iter().any(|n| n == base) {
            names.push(base.to_string());
        }
    }
    names.sort();
    names
}

fn cobol_text() -> String {
    let mut all = String::new();
    for dir in ["cobol/examples", "cobol/tests"] {
        for entry in std::fs::read_dir(root().join(dir)).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|e| e == "cob") {
                all.push_str(&std::fs::read_to_string(path).unwrap());
            }
        }
    }
    all
}

// Given the C uncertainty header, when read, then each function with a _u or _propagate form
// has a CALL of its _propagate form in cobol/ or is in the reasoned list of this test.
#[test]
fn every_c_uncertainty_form_has_a_cobol_form() {
    let names = header_functions();
    assert!(names.len() >= 14, "{names:?}");
    let cob = cobol_text();
    let page = std::fs::read_to_string(root().join("cobol/README.md")).unwrap();
    let start = page.find("## Optional uncertainty").unwrap();
    let uncertainty_page = &page[start..start + page[start..].find("\n## Water").unwrap()];
    for (name, reason) in NO_COBOL_FORM {
        assert!(reason.len() > 20 && !reason.to_lowercase().contains("not written"));
        assert!(
            names.iter().any(|n| n == name),
            "{name} is not in the header"
        );
    }
    let mut missing = Vec::new();
    for name in &names {
        if NO_COBOL_FORM.iter().any(|(n, _)| n == name) {
            continue;
        }
        let call = format!("CALL \"rm_helmholtz_{name}_propagate\"");
        if !cob.contains(&call) {
            missing.push(format!("{name}: no {call} in cobol/"));
        } else if !uncertainty_page.contains(&format!("`{name}`")) {
            missing.push(format!(
                "{name}: not in the uncertainty section of cobol/README.md"
            ));
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
}
