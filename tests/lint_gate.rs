//! Given/When/Then coverage for JavaScript lint gate steps.

#[cfg(unix)]
mod tool_present;
#[cfg(unix)]
use tool_present::tool_present;

use std::fs;
use std::path::Path;
use std::process::Command;

/// Run the actual JavaScript gate section against isolated source files and tools.
#[cfg(unix)]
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
    let (helpers, _) = helpers.split_once("for tool in R Rscript c++").unwrap();
    Command::new("bash")
        .arg("-c")
        .arg(format!(
            "set -euo pipefail\nfail() {helpers}\n{tools}\nrequire_tool node\n{section}"
        ))
        .current_dir(root)
        .output()
        .unwrap()
}

#[cfg(unix)]
#[test]
fn javascript_without_sources_reports_why_it_is_skipped() {
    if !tool_present("bash", "--version") {
        return;
    }
    // Given no JavaScript source, when the gate runs, then it reports a successful skip.
    let output = javascript_gate("no_sources", false, ":");
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("SKIPPED: no JavaScript files"));
}

#[cfg(unix)]
#[test]
fn javascript_without_node_reports_a_required_tool_failure() {
    if !tool_present("bash", "--version") {
        return;
    }
    // Given a source and no Node, when the gate runs, then it fails before syntax checking.
    let output = javascript_gate("no_node", true, "command() { return 1; }");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("gate: ERROR: required tool node is not installed")
    );
    assert!(!String::from_utf8_lossy(&output.stdout).contains("SKIPPED"));
}

#[cfg(unix)]
#[test]
fn javascript_syntax_failure_fails_the_gate() {
    if !tool_present("bash", "--version") {
        return;
    }
    // Given a failed syntax check, when Node runs, then the gate preserves its failure.
    let output = javascript_gate("bad_syntax", true, "node() { echo checked; return 7; }");
    assert_eq!(output.status.code(), Some(7), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("checked"));
}
