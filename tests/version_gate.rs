//! Given/When/Then coverage for the gate step that compares the Python and crate versions.

#[cfg(unix)]
mod tool_present;
#[cfg(unix)]
use tool_present::tool_present;

use std::fs;
use std::path::Path;
use std::process::Command;

/// Run the actual version step of the gate in a tree with the given two versions.
#[cfg(unix)]
fn version_gate(name: &str, crate_version: &str, python_version: &str) -> std::process::Output {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("version_gate")
        .join(std::process::id().to_string())
        .join(name);
    fs::create_dir_all(root.join("python")).unwrap();
    fs::write(
        root.join("Cargo.toml"),
        format!("[package]\nname = \"probe\"\nversion = \"{crate_version}\"\n"),
    )
    .unwrap();
    fs::write(
        root.join("python/pyproject.toml"),
        format!("[project]\nname = \"probe\"\nversion = \"{python_version}\"\n"),
    )
    .unwrap();
    let gate =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh")).unwrap();
    let (_, section) = gate
        .split_once("step \"versions: python/pyproject.toml equals the root Cargo.toml\"\n")
        .unwrap();
    let (section, _) = section
        .split_once("step \"crates.io package: file list and size\"")
        .unwrap();
    Command::new("bash")
        .arg("-c")
        .arg(format!("set -euo pipefail\n{section}"))
        .current_dir(root)
        .output()
        .unwrap()
}

#[cfg(unix)]
#[test]
fn differing_python_version_fails_the_gate() {
    if !tool_present("bash", "--version") {
        return;
    }
    // Given a pyproject version that differs from Cargo.toml, when the gate step runs, then it fails.
    let output = version_gate("differ", "0.1.1", "0.0.9");
    assert!(!output.status.success(), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("python/pyproject.toml version 0.0.9 differs from Cargo.toml version 0.1.1")
    );
}

#[cfg(unix)]
#[test]
fn equal_versions_pass_the_gate() {
    if !tool_present("bash", "--version") {
        return;
    }
    // Given equal versions, when the gate step runs, then it passes.
    let output = version_gate("equal", "0.1.1", "0.1.1");
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn repository_python_version_equals_the_crate_version() {
    // Given the head, when the two manifests are read, then both state the crate version.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let pyproject = fs::read_to_string(root.join("python/pyproject.toml")).unwrap();
    let line = format!("version = \"{}\"", ricemath_helmholtz::VERSION);
    assert!(pyproject.lines().any(|l| l == line), "{line}");
}
