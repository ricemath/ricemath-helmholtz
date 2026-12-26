//! Ada measured-number overloads of the ancillary functions. The test builds and runs
//! `ada/examples/uncertain_example.adb` and replays the rows `anc` of
//! `tests/data/uncertain_reference.tsv`. It does nothing when the Ada compiler or `ada/` is absent.

mod tool_present;
use tool_present::tool_present;

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;

/// Two tests build in one folder; one build at a time.
static BUILD_LOCK: Mutex<()> = Mutex::new(());

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Builds and runs the example; `None` when there is no Ada tool chain or no `ada/` folder.
fn run_example() -> Option<String> {
    static CACHE: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    CACHE.get_or_init(build_and_run).clone()
}

fn build_and_run() -> Option<String> {
    let root = root();
    if !root.join("ada/examples/uncertain_example.adb").exists() {
        return None;
    }
    if !tool_present("gprbuild", "--version") {
        return None;
    }
    let work = root.join("target/ada_uncertain_test");
    fs::create_dir_all(&work).ok()?;
    let gpr = format!(
        "project U is\n   for Languages use (\"Ada\");\n   for Source_Dirs use (\"{r}/ada/src\", \"{r}/ada/examples\");\n   for Object_Dir use \"{w}/obj\";\n   for Exec_Dir use \"{w}\";\n   for Main use (\"uncertain_example.adb\");\n   package Compiler is\n      for Default_Switches (\"Ada\") use (\"-gnat2022\", \"-gnatwa\", \"-gnatwe\", \"-gnata\", \"-gnatVa\", \"-ffp-contract=off\", \"-O1\");\n   end Compiler;\nend U;\n",
        r = root.display(),
        w = work.display()
    );
    let gpr_path = work.join("u.gpr");
    fs::write(&gpr_path, gpr).ok()?;
    let build = Command::new("gprbuild")
        .args(["-q", "-p", "-P"])
        .arg(&gpr_path)
        .output()
        .ok()?;
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stdout)
    );
    let out = Command::new(work.join("uncertain_example")).output().ok()?;
    assert!(out.status.success());
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

struct Row {
    name: String,
    t: f64,
    u: f64,
    plain: String,
    value: String,
    sd: f64,
    grad: f64,
    tail: String,
}

fn rows(text: &str) -> Vec<Row> {
    text.lines()
        .map(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            let (t, u) = (f[1].parse().unwrap(), f[2].parse().unwrap());
            if f[3] == "error" || f[3] == "plain-error" {
                return Row {
                    name: f[0].into(),
                    t,
                    u,
                    plain: String::new(),
                    value: String::new(),
                    sd: f64::NAN,
                    grad: f64::NAN,
                    tail: f[3..].join(" "),
                };
            }
            Row {
                name: f[0].into(),
                t,
                u,
                plain: f[3].into(),
                value: f[4].into(),
                sd: f[5].parse().unwrap(),
                grad: f[6].parse().unwrap(),
                tail: f[7..].join(" "),
            }
        })
        .collect()
}

// Given the reference rows, when each Ada overload runs, then the value is the plain value
// and the std_dev and the gradient agree at 1e-9.
#[test]
fn ada_matches_the_reference() {
    let Some(text) = run_example() else { return };
    let ada = rows(&text);
    let tsv = include_str!("data/uncertain_reference.tsv");
    let mut hits = 0;
    for line in tsv.lines().filter(|l| l.starts_with("anc\t")) {
        let f: Vec<&str> = line.split('\t').collect();
        let (t, u): (f64, f64) = (f[2].parse().unwrap(), f[3].parse().unwrap());
        let (g, sd): (f64, f64) = (f[4].parse().unwrap(), f[5].parse().unwrap());
        let r = ada
            .iter()
            .find(|r| {
                r.name == f[1] && r.t.to_bits() == t.to_bits() && r.u.to_bits() == u.to_bits()
            })
            .unwrap_or_else(|| panic!("no Ada row for {line}"));
        assert_eq!(r.plain, r.value, "{line}: the value is the plain value");
        assert!((r.sd - sd).abs() <= 1e-9 * sd.abs(), "{line}: {}", r.sd);
        assert!((r.grad - g).abs() <= 1e-9 * g.abs(), "{line}: {}", r.grad);
        hits += 1;
    }
    assert!(hits >= 40, "{hits}");
}

// Given an exact input and a deviation near the limit, when Ada runs, then the exact input has
// zero std_dev and no note, and the near-limit case has the full result with a note.
#[test]
fn ada_exact_and_near_limit() {
    let Some(text) = run_example() else { return };
    let ada = rows(&text);
    for r in ada.iter().filter(|r| r.u.to_bits() == 0) {
        assert_eq!(r.sd.to_bits(), 0, "{}", r.name);
        assert_eq!(r.tail, "note", "{}", r.name);
    }
    for r in ada.iter().filter(|r| r.t.to_bits() == 249.5_f64.to_bits()) {
        assert_eq!(r.tail, "note near_limit: t", "{}", r.name);
        assert!(r.sd > 0.0 && r.grad.is_finite());
    }
}

// Given a negative deviation or a nominal input out of range, when Ada runs, then the first
// names std_dev and the second keeps the plain reason.
#[test]
fn ada_errors_are_distinct() {
    let Some(text) = run_example() else { return };
    let ada = rows(&text);
    for r in ada.iter().filter(|r| r.u < 0.0) {
        assert!(
            r.tail.starts_with("error") && r.tail.contains("std_dev"),
            "{}",
            r.tail
        );
    }
    for r in ada.iter().filter(|r| r.t.to_bits() == 300.0_f64.to_bits()) {
        assert!(r.tail.starts_with("plain-error"), "{}", r.tail);
    }
}

// Given an output with an unavailable note, when Ada reads its value, then the binding
// exception is raised, a usable output reads, and the plain call with literals compiles and runs.
#[test]
fn ada_unavailable_output_raises() {
    let root = root();
    if !root.join("ada/examples/unavailable_example.adb").exists() {
        return;
    }
    if !tool_present("gprbuild", "--version") {
        return;
    }
    let work = root.join("target/ada_unavailable_test");
    fs::create_dir_all(&work).unwrap();
    let gpr = format!(
        "project V is\n   for Languages use (\"Ada\");\n   for Source_Dirs use (\"{r}/ada/src\", \"{r}/ada/examples\");\n   for Object_Dir use \"{w}/obj\";\n   for Exec_Dir use \"{w}\";\n   for Main use (\"unavailable_example.adb\");\n   package Compiler is\n      for Default_Switches (\"Ada\") use (\"-gnat2022\", \"-gnatwa\", \"-gnatwe\", \"-gnata\", \"-gnatVa\", \"-ffp-contract=off\", \"-O1\");\n   end Compiler;\nend V;\n",
        r = root.display(),
        w = work.display()
    );
    let gpr_path = work.join("v.gpr");
    fs::write(&gpr_path, gpr).unwrap();
    let Ok(build) = Command::new("gprbuild")
        .args(["-q", "-p", "-P"])
        .arg(&gpr_path)
        .output()
    else {
        return;
    };
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stdout)
    );
    let out = Command::new(work.join("unavailable_example"))
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("note unavailable: jump"), "{text}");
    assert!(text.contains("raised"), "{text}");
    assert!(!text.contains("read-bad"), "{text}");
    assert!(text.contains("good-readable"), "{text}");
    assert!(text.contains("plain-literal-ok"), "{text}");
}

/// Builds and runs `ada/examples/water_melting_uncertain_example.adb`; `None` without a tool chain.
fn run_melting_example() -> Option<String> {
    let _guard = BUILD_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = root();
    if !root
        .join("ada/examples/water_melting_uncertain_example.adb")
        .exists()
    {
        return None;
    }
    if !tool_present("gprbuild", "--version") {
        return None;
    }
    let work = root.join("target/ada_melting_uncertain_test");
    fs::create_dir_all(&work).ok()?;
    let gpr = format!(
        "project M is\n   for Languages use (\"Ada\");\n   for Source_Dirs use (\"{r}/ada/src\", \"{r}/ada/examples\");\n   for Object_Dir use \"{w}/obj\";\n   for Exec_Dir use \"{w}\";\n   for Main use (\"water_melting_uncertain_example.adb\");\n   package Compiler is\n      for Default_Switches (\"Ada\") use (\"-gnat2022\", \"-gnatwa\", \"-gnatwe\", \"-gnata\", \"-gnatVa\", \"-ffp-contract=off\", \"-O1\");\n   end Compiler;\nend M;\n",
        r = root.display(),
        w = work.display()
    );
    let gpr_path = work.join("m.gpr");
    fs::write(&gpr_path, gpr).ok()?;
    let build = Command::new("gprbuild")
        .args(["-q", "-p", "-P"])
        .arg(&gpr_path)
        .output()
        .ok()?;
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stdout)
    );
    let out = Command::new(work.join("water_melting_uncertain_example"))
        .output()
        .ok()?;
    assert!(out.status.success());
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

// Given the rows `wat` of the reference file, when the Ada melting and sublimation overloads
// run, then the value is the plain value and the std_dev and the gradient agree at 1e-9.
#[test]
fn ada_melting_matches_the_reference() {
    let Some(text) = run_melting_example() else {
        return;
    };
    let ada = rows(&text);
    let tsv = include_str!("data/uncertain_reference.tsv");
    let mut hits = 0;
    for line in tsv.lines().filter(|l| l.starts_with("wat\t")) {
        let f: Vec<&str> = line.split('\t').collect();
        let (t, u): (f64, f64) = (f[2].parse().unwrap(), f[3].parse().unwrap());
        let (g, sd): (f64, f64) = (f[4].parse().unwrap(), f[5].parse().unwrap());
        let r = ada
            .iter()
            .find(|r| {
                r.name == f[1] && r.t.to_bits() == t.to_bits() && r.u.to_bits() == u.to_bits()
            })
            .unwrap_or_else(|| panic!("no Ada row for {line}"));
        assert_eq!(r.plain, r.value, "{line}: the value is the plain value");
        assert!((r.sd - sd).abs() <= 1e-9 * sd.abs(), "{line}: {}", r.sd);
        assert!((r.grad - g).abs() <= 1e-9 * g.abs(), "{line}: {}", r.grad);
        hits += 1;
    }
    assert_eq!(hits, 36);
}

// Given an exact input, a bad std_dev, a near-limit input and an input out of range, when the
// Ada overloads run, then the std_dev is 0, the call fails with std_dev, the note is near_limit
// and the plain error comes back.
#[test]
fn ada_melting_edges() {
    let Some(text) = run_melting_example() else {
        return;
    };
    let ada = rows(&text);
    let find = |name: &str, t: f64, u: f64| {
        ada.iter()
            .find(|r| {
                r.name == name && r.t.to_bits() == t.to_bits() && r.u.to_bits() == u.to_bits()
            })
            .unwrap()
    };
    let exact = find("melting_pressure_Ih", 260.0, 0.0);
    assert_eq!(exact.sd.to_bits(), 0.0_f64.to_bits());
    assert!(exact.tail.ends_with("note"), "{}", exact.tail);
    let bad = find("melting_pressure_Ih", 260.0, -1.0);
    assert!(bad.tail.starts_with("error") && bad.tail.contains("std_dev"));
    let near = find("melting_pressure_Ih", 251.5, 0.5);
    assert!(near.tail.contains("near_limit: t"), "{}", near.tail);
    let far = find("sublimation_pressure", 300.0, 0.5);
    assert!(far.tail.starts_with("plain-error"), "{}", far.tail);
    // the corner case: wide std_dev near the range end gives the note
    assert!(
        find("melting_pressure_III", 256.0, 2.0)
            .tail
            .contains("near_limit: t")
    );
}
