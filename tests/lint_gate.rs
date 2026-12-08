//! Given/When/Then coverage for the JavaScript lint and version gate steps.

use std::fs;
use std::path::Path;
use std::process::Command;

/// Run the actual JavaScript gate section against isolated source files and tools.
fn javascript_gate(name: &str, source: bool, tools: &str) -> std::process::Output {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("lint_gate")
        .join(std::process::id().to_string())
        .join(name);
    fs::create_dir_all(root.join("tools")).unwrap();
    if source {
        fs::write(root.join("tools/probe.js"), "const value = 1;\n").unwrap();
    }
    let gate =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh")).unwrap();
    let (_, section) = gate.split_once("step \"JavaScript lint v1\"\n").unwrap();
    let (section, _) = section
        .split_once("step \"Python: package name prefix")
        .unwrap();
    let (_, helpers) = gate.split_once("fail() ").unwrap();
    let (helpers, _) = helpers.split_once("for tool in c++").unwrap();
    Command::new("bash")
        .arg("-c")
        .arg(format!(
            "set -euo pipefail\nfail() {helpers}\n{tools}\nrequire_tool node\n{section}"
        ))
        .current_dir(root)
        .output()
        .unwrap()
}

#[test]
fn javascript_without_sources_reports_why_it_is_skipped() {
    // Given no JavaScript source, when the gate runs, then it reports a successful skip.
    let output = javascript_gate("no_sources", false, ":");
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("SKIPPED: no JavaScript files"));
}

#[test]
fn javascript_without_node_reports_a_required_tool_failure() {
    // Given a source and no Node, when the gate runs, then it fails before syntax checking.
    let output = javascript_gate("no_node", true, "command() { return 1; }");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("gate: ERROR: required tool node is not installed")
    );
    assert!(!String::from_utf8_lossy(&output.stdout).contains("SKIPPED"));
}

#[test]
fn javascript_syntax_failure_fails_the_gate() {
    // Given a failed syntax check, when Node runs, then the gate preserves its failure.
    let output = javascript_gate("bad_syntax", true, "node() { echo checked; return 7; }");
    assert_eq!(output.status.code(), Some(7), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("checked"));
}

/// Run the actual version gate section against the given manifest versions.
fn version_gate(name: &str, crate_version: &str, python_version: &str) -> std::process::Output {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("version_gate")
        .join(std::process::id().to_string())
        .join(name);
    fs::create_dir_all(root.join("python")).unwrap();
    fs::write(
        root.join("Cargo.toml"),
        format!("[package]\nversion = \"{crate_version}\"\n"),
    )
    .unwrap();
    fs::write(
        root.join("python/pyproject.toml"),
        format!("[project]\nversion = \"{python_version}\"\n"),
    )
    .unwrap();
    let gate =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh")).unwrap();
    let (_, section) = gate
        .split_once("step \"Python version equals the crate version\"\n")
        .unwrap();
    let (section, _) = section.split_once("\nstep ").unwrap();
    Command::new("bash")
        .arg("-c")
        .arg(format!("set -euo pipefail\n{section}"))
        .current_dir(root)
        .output()
        .unwrap()
}

#[test]
fn equal_python_and_crate_versions_pass_the_gate() {
    // Given equal versions, when the gate checks them, then it passes.
    let output = version_gate("equal", "2.3.4", "2.3.4");
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn different_python_and_crate_versions_fail_the_gate() {
    // Given a Python version unlike the crate version, when the gate checks them, then it fails.
    for (name, python) in [
        ("older", "2.3.3"),
        ("newer", "2.3.5"),
        ("suffix", "2.3.4rc1"),
    ] {
        let output = version_gate(name, "2.3.4", python);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr)
                .contains("gate: ERROR: python/pyproject.toml version")
        );
    }
}
