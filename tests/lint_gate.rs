//! Given/When/Then coverage for optional JavaScript lint gate steps.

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
    let gate = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh"))
        .unwrap();
    let (_, section) = gate.split_once("step \"JavaScript lint v1\"\n").unwrap();
    let (section, _) = section.split_once("step \"Python lint v1\"").unwrap();
    Command::new("bash")
        .arg("-c")
        .arg(format!("set -euo pipefail\n{tools}\n{section}"))
        .current_dir(root)
        .output()
        .unwrap()
}

#[test]
fn javascript_without_sources_reports_why_it_is_skipped() {
    // Given no JavaScript source, when the gate runs, then it reports a successful skip.
    let output = javascript_gate("no_sources", false, "have() { return 0; }");
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("SKIPPED: no JavaScript files"));
}

#[test]
fn javascript_without_node_reports_a_skip_and_succeeds() {
    // Given a source and no Node, when the gate runs, then a missing tool does not fail it.
    let output = javascript_gate(
        "no_node",
        true,
        "have() { echo \"SKIPPED: $1 is not installed\"; return 1; }",
    );
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("SKIPPED: node is not installed"));
}

#[test]
fn javascript_syntax_failure_fails_the_gate() {
    // Given a failed syntax check, when Node runs, then the gate preserves its failure.
    let output = javascript_gate(
        "bad_syntax",
        true,
        "have() { return 0; }\nnode() { echo checked; return 7; }",
    );
    assert_eq!(output.status.code(), Some(7), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("checked"));
}
