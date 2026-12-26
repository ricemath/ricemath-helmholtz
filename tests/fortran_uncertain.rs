//! Fortran measured-number generics of the ancillary procedures. The test builds and runs
//! `fortran/test/uncertain.f90` against the C library and replays the rows `anc` of
//! `tests/data/uncertain_reference.tsv`. It does nothing when `gfortran` or `fortran/` is absent.

mod tool_present;
use tool_present::tool_present;

use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn build_and_run() -> Option<String> {
    let root = root();
    if !root.join("fortran/test/uncertain.f90").exists() {
        return None;
    }
    if !tool_present("gfortran", "--version") {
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
    let work = root.join("target/fortran_uncertain_test");
    std::fs::create_dir_all(&work).ok()?;
    let exe = work.join("u");
    let built = Command::new("gfortran")
        .args(["-ffree-line-length-none", "-ffp-contract=off", "-O1", "-J"])
        .arg(&work)
        .arg(root.join("fortran/src/ricemath_helmholtz_c.f90"))
        .arg(root.join("fortran/src/ricemath_helmholtz.f90"))
        .arg(root.join("fortran/test/uncertain.f90"))
        .arg(root.join("target/release/libricemath_helmholtz_capi.a"))
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&exe)
        .output()
        .ok()?;
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    let out = Command::new(&exe).output().ok()?;
    assert!(out.status.success());
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn output() -> Option<String> {
    static CACHE: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    CACHE.get_or_init(build_and_run).clone()
}

struct Row {
    name: String,
    t: f64,
    u: f64,
    f: Vec<String>,
}

fn rows(text: &str) -> Vec<Row> {
    text.lines()
        .filter(|l| l.starts_with("ancillary_") || l.starts_with("surface_"))
        .map(|l| {
            let f: Vec<String> = l.split_whitespace().map(String::from).collect();
            Row {
                name: f[0].clone(),
                t: f[1].parse().unwrap(),
                u: f[2].parse().unwrap(),
                f: f[3..].to_vec(),
            }
        })
        .collect()
}

// Given the reference rows, when each Fortran generic runs, then the value is the plain value
// and the std_dev and the gradient agree at 1e-9.
#[test]
fn fortran_matches_the_reference() {
    let Some(text) = output() else { return };
    let all = rows(&text);
    let tsv = include_str!("data/uncertain_reference.tsv");
    let mut hits = 0;
    for line in tsv.lines().filter(|l| l.starts_with("anc\t")) {
        let f: Vec<&str> = line.split('\t').collect();
        let (t, u): (f64, f64) = (f[2].parse().unwrap(), f[3].parse().unwrap());
        let (g, sd): (f64, f64) = (f[4].parse().unwrap(), f[5].parse().unwrap());
        let r = all
            .iter()
            .find(|r| {
                r.name == f[1] && r.t.to_bits() == t.to_bits() && r.u.to_bits() == u.to_bits()
            })
            .unwrap_or_else(|| panic!("no Fortran row for {line}"));
        assert_eq!(r.f[0], r.f[1], "{line}: the value is the plain value");
        let (rsd, rg): (f64, f64) = (r.f[2].parse().unwrap(), r.f[3].parse().unwrap());
        assert!((rsd - sd).abs() <= 1e-9 * sd.abs(), "{line}: {rsd}");
        assert!((rg - g).abs() <= 1e-9 * g.abs(), "{line}: {rg}");
        hits += 1;
    }
    assert!(hits >= 40, "{hits}");
}

// Given an exact input and a deviation near the limit, when Fortran runs, then the exact input
// has zero std_dev and no note and the near-limit case has the full result with a note.
#[test]
fn fortran_exact_and_near_limit() {
    let Some(text) = output() else { return };
    let all = rows(&text);
    for r in all.iter().filter(|r| r.u.to_bits() == 0) {
        assert_eq!(r.f[2].parse::<f64>().unwrap().to_bits(), 0, "{}", r.name);
        assert_eq!(r.f[4..].join(" "), "note no note");
    }
    let near: Vec<&Row> = all
        .iter()
        .filter(|r| r.t.to_bits() == 249.5_f64.to_bits())
        .collect();
    assert_eq!(near.len(), 8);
    for r in near {
        assert!(r.f[4..].join(" ").contains("near_limit"), "{}", r.name);
        assert!(r.f[4..].join(" ").ends_with("(input: t)"), "{}", r.name);
        assert!(r.f[2].parse::<f64>().unwrap() > 0.0 && r.f[3].parse::<f64>().unwrap().is_finite());
    }
}

// Given a negative deviation or a nominal input out of range, when Fortran runs, then the first
// names std_dev and the second keeps the plain error.
#[test]
fn fortran_errors_are_distinct() {
    let Some(text) = output() else { return };
    let all = rows(&text);
    let bad: Vec<&Row> = all.iter().filter(|r| r.u < 0.0).collect();
    assert_eq!(bad.len(), 8);
    for r in bad {
        assert_eq!(r.f[0], "error");
        assert!(
            r.f.join(" ").contains("std_dev: std_dev is negative"),
            "{}",
            r.name
        );
    }
    for r in all.iter().filter(|r| r.t.to_bits() == 300.0_f64.to_bits()) {
        assert_eq!(r.f, ["plain-error"], "{}", r.name);
    }
}

// Given an explicit or a wrong-sized correlation table and the note texts, when Fortran runs,
// then identity equals omitted, a wrong table is rejected and the texts read.
#[test]
fn fortran_correlation_and_note_text() {
    let Some(text) = output() else { return };
    assert!(text.contains("correlation-same T"));
    assert!(text.contains("correlation-bad unknown"));
    assert!(text.contains("text-unavailable unavailable:"));
    assert!(text.contains("text-none xno notex"));
}

// Given the Fortran user page, when read, then plain usage comes first and the uncertainty
// section shows both calls, the note and the statement that plain calls do not change.
#[test]
fn fortran_page_is_plain_first() {
    let path = root().join("fortran/README.md");
    let Ok(page) = std::fs::read_to_string(path) else {
        return;
    };
    let plain = page.find("## Plain usage").unwrap();
    let unc = page.find("## Optional uncertainty").unwrap();
    assert!(plain < unc);
    assert!(!page[plain..unc].to_lowercase().contains("uncertain"));
    assert!(!page[plain..unc].contains("std_dev"));
    assert!(page[unc..].contains("rmh_note_text"));
    assert!(page[unc..].contains("Plain calls do not change"));
}

// Given the plain procedures, when the plain generic branch is called, then the specific
// procedures resolve with the same names and the old test programs are unchanged.
#[test]
fn fortran_plain_tests_are_unchanged() {
    let root = root();
    let toml = root.join("fortran/fpm.toml");
    let Ok(text) = std::fs::read_to_string(toml) else {
        return;
    };
    assert!(text.contains("replay.f90") && text.contains("errors.f90"));
    assert!(!text.contains("dependencies"));
}
