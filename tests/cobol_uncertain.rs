//! COBOL measured-number calls of the ancillary functions. The test builds and runs
//! `cobol/examples/uncertain.cob` against the C library and replays the rows `anc` of
//! `tests/data/uncertain_reference.tsv`. It does nothing when `cobc` or `cobol/` is absent.

mod tool_present;
use tool_present::tool_present;

use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn build_and_run() -> Option<String> {
    let root = root();
    if !root.join("cobol/examples/uncertain.cob").exists() {
        return None;
    }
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
    let work = root.join("target/cobol_uncertain_test");
    std::fs::create_dir_all(&work).ok()?;
    let exe = work.join("u");
    let lib = root.join("target/release");
    let built = Command::new("cobc")
        .args(["-x", "-free", "-fstatic-call", "-I"])
        .arg(root.join("cobol/copybooks"))
        .arg("-o")
        .arg(&exe)
        .arg(root.join("cobol/examples/uncertain.cob"))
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
    t: f64,
    u: f64,
    line: String,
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
                line: l.to_string(),
                // after "plain-status N status M": the rest of the line
                f: f[7..].to_vec(),
            }
        })
        .collect()
}

// Given the reference rows, when each COBOL -U call runs, then the value is the plain value
// and the std_dev and the gradient agree at 1e-9.
#[test]
fn cobol_matches_the_reference() {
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
            .unwrap_or_else(|| panic!("no COBOL row for {line}"));
        assert_eq!(r.f[0], "same-value", "{line}");
        let (rsd, rg): (f64, f64) = (r.f[2].parse().unwrap(), r.f[3].parse().unwrap());
        assert!((rsd - sd).abs() <= 1e-9 * sd.abs(), "{line}: {rsd}");
        assert!((rg - g).abs() <= 1e-9 * g.abs(), "{line}: {rg}");
        hits += 1;
    }
    assert!(hits >= 40, "{hits}");
}

// Given an exact input and a deviation near the limit, when COBOL runs, then the exact input
// has zero std_dev and no note and the near-limit case has the full result and a note.
#[test]
fn cobol_exact_and_near_limit() {
    let Some(text) = output() else { return };
    let all = rows(&text);
    let exact: Vec<&Row> = all.iter().filter(|r| r.u.to_bits() == 0).collect();
    assert_eq!(exact.len(), 8);
    for r in exact {
        assert_eq!(r.f[2].parse::<f64>().unwrap().to_bits(), 0, "{}", r.name);
        assert!(r.line.trim_end().ends_with("note no note"), "{}", r.line);
    }
    let near: Vec<&Row> = all
        .iter()
        .filter(|r| r.t.to_bits() == 249.5_f64.to_bits())
        .collect();
    assert_eq!(near.len(), 8);
    for r in near {
        assert!(r.line.contains("status     0"), "{}", r.line);
        assert!(r.line.contains("near_limit"), "{}", r.line);
        assert!(r.line.trim_end().ends_with("(input: t)"), "{}", r.line);
        assert!(r.f[2].parse::<f64>().unwrap() > 0.0);
    }
}

// Given a negative deviation or a nominal input out of range, when COBOL runs, then the first
// names std_dev and the second keeps the plain error.
#[test]
fn cobol_errors_are_distinct() {
    let Some(text) = output() else { return };
    let all = rows(&text);
    let bad: Vec<&Row> = all.iter().filter(|r| r.u < 0.0).collect();
    assert_eq!(bad.len(), 8);
    for r in bad {
        assert!(r.line.contains("status   263 error std_dev"), "{}", r.line);
        assert!(r.line.contains("std_dev is negative"), "{}", r.line);
    }
    for r in all.iter().filter(|r| r.t.to_bits() == 300.0_f64.to_bits()) {
        assert!(r.line.ends_with("plain-error"), "{}", r.line);
        assert!(!r.line.contains("std_dev"), "{}", r.line);
    }
}

// Given an explicit identity table and the note texts, when COBOL runs, then identity equals
// omitted and the texts read.
#[test]
fn cobol_correlation_and_note_text() {
    let Some(text) = output() else { return };
    assert!(text.contains("correlation-same T"));
    assert!(text.contains("text-unavailable unavailable:"));
    assert!(text.contains("text-none xno notex"));
    assert!(text.trim_end().ends_with("COBOL UNCERTAIN DONE"));
}

// Given the COBOL user page, when read, then plain usage comes first and the uncertainty
// section shows both calls, the note and the statement that plain calls do not change.
#[test]
fn cobol_page_is_plain_first() {
    let Ok(page) = std::fs::read_to_string(root().join("cobol/README.md")) else {
        return;
    };
    let plain = page.find("## Plain usage").unwrap();
    let unc = page.find("## Optional uncertainty").unwrap();
    assert!(plain < unc);
    assert!(!page[plain..unc].to_lowercase().contains("uncertain"));
    assert!(!page[plain..unc].contains("std_dev"));
    assert!(page[unc..].contains("rm_helmholtz_note_text"));
    assert!(page[unc..].contains("Plain calls do not change"));
}

// Given the generated copybooks, when the generator checks them, then they are current.
#[test]
fn cobol_copybooks_are_current() {
    if !tool_present("python3", "--version") {
        return;
    }
    let Ok(out) = Command::new("python3")
        .args(["-I", "tools/cobol/gen_copybooks.py", "--check"])
        .current_dir(root())
        .output()
    else {
        return;
    };
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
