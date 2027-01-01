//! Python uncertain scalar calls. The test builds the C library, then runs
//! `python/tests/test_uncertain.py` (offline) against it and checks the stubs and the pages.
//! It does nothing when `python3` with `pytest` is absent.

mod tool_present;
use tool_present::tool_present;

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn has_pytest() -> bool {
    Command::new("python3")
        .args(["-c", "import pytest"])
        .output()
        .is_ok_and(|o| o.status.success())
}

fn library() -> PathBuf {
    let root = root();
    let build = Command::new("cargo")
        .args([
            "build",
            "--release",
            "-p",
            "ricemath-helmholtz-capi",
            "--offline",
        ])
        .current_dir(&root)
        .output()
        .expect("cargo runs");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    root.join("target/release/libricemath_helmholtz_capi.so")
}

/// Runs one pytest function of the Python test file; the Linux library only.
fn run_python(filter: &str) {
    if !has_pytest() || !cfg!(target_os = "linux") {
        return;
    }
    let root = root();
    let lib = library();
    let out = Command::new("python3")
        .args([
            "-m",
            "pytest",
            "-q",
            "-p",
            "no:cacheprovider",
            "python/tests/test_uncertain.py",
        ])
        .args(["-k", filter])
        .env("RICEMATH_HELMHOLTZ_LIB", lib)
        .env("PYTHONPATH", root.join("python"))
        .current_dir(&root)
        .output()
        .expect("python3 runs");
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

// Given plain arguments, when valid and invalid calls run, then bits, signatures and errors
// equal the plain function.
#[test]
fn python_unchanged_plain_calls() {
    if !tool_present("python3", "--version") {
        return;
    }
    run_python("python_unchanged_plain_calls");
}

// Given a small test class, when it replaces t, then nominal bits and std_dev match the reference.
#[test]
fn python_uncertain_scalar_calls() {
    if !tool_present("python3", "--version") {
        return;
    }
    run_python("python_uncertain_scalar_calls or python_f32_uncertain_calls");
}

// Given a shared uncertain input in two calls, when the results are subtracted, then the
// combined-derivative std_dev results, and zero for identical calls.
#[test]
fn python_shared_input_correlation() {
    if !tool_present("python3", "--version") {
        return;
    }
    run_python("python_shared_input_correlation");
}

// Given bad std_dev, out-of-range nominal or an uncertain batch sample, then a clear error.
#[test]
fn python_rejected_inputs() {
    if !tool_present("python3", "--version") {
        return;
    }
    run_python("python_rejected_inputs");
}

// Given an input at a limit, then NearLimitWarning is raised and the result is complete.
#[test]
fn python_limit_warning() {
    if !tool_present("python3", "--version") {
        return;
    }
    run_python("python_limit_warning");
}

// Given the stubs and both pages, then the number forms include floats, each plain signature
// precedes its uncertain overload, and a later section has both calls side by side.
#[test]
fn python_signatures_and_user_pages() {
    let root = root();
    let stubs = fs::read_to_string(root.join("python/pyrmathhelmholtz/__init__.pyi")).unwrap();
    assert!(stubs.contains("_Real: TypeAlias = float | int | Fraction | _Float32"));
    let names = [
        "ancillary_pressure",
        "ancillary_pressure_dt",
        "ancillary_liquid_density",
        "ancillary_liquid_density_dt",
        "ancillary_vapor_density",
        "ancillary_vapor_density_dt",
        "surface_tension",
        "surface_tension_dt",
    ];
    for name in names {
        for suffix in ["", "_f32"] {
            let head = format!("@overload\ndef {name}{suffix}(");
            let first = stubs
                .find(&head)
                .unwrap_or_else(|| panic!("{name}{suffix}"));
            let second = stubs[first + 1..].find(&head).unwrap() + first + 1;
            let plain = &stubs[first..second];
            assert!(
                plain.contains("t: _Real") && plain.contains("-> object"),
                "{name}"
            );
            let uncertain = stubs[second..].split("...").next().unwrap();
            assert!(
                uncertain.contains("t: _U") && uncertain.contains("-> _U"),
                "{name}"
            );
        }
    }
    for page in ["docs/python.md", "python/README.md"] {
        let text = fs::read_to_string(root.join(page)).unwrap();
        let at = text
            .find("## Uncertain")
            .unwrap_or_else(|| panic!("{page}: no section"));
        assert!(
            !text[..at].contains("std_dev"),
            "{page}: uncertainty before its section"
        );
        let section = &text[at..];
        assert!(section.contains("Plain calls do not change."), "{page}");
        assert!(
            section.contains("# plain") && section.contains("# uncertain"),
            "{page}"
        );
    }
}
