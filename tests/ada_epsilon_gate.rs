//! Given/When/Then coverage for the gate step that refuses the Ada attribute 'Epsilon.

#[cfg(unix)]
mod tool_present;
#[cfg(unix)]
use tool_present::tool_present;

use std::fs;
use std::path::Path;
use std::process::Command;

/// Run the Ada 'Epsilon step of the gate in a tree whose ada/ folder holds the given source.
#[cfg(unix)]
fn epsilon_gate(name: &str, source: &str) -> std::process::Output {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("ada_epsilon_gate")
        .join(std::process::id().to_string())
        .join(name);
    fs::create_dir_all(root.join("ada/src")).unwrap();
    fs::write(root.join("ada/src/probe.adb"), source).unwrap();
    let gate =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh")).unwrap();
    let (_, section) = gate
        .split_once("step \"Ada: no 'Epsilon attribute")
        .unwrap();
    let (section, _) = section
        .split_once("step \"Ada: build with warnings as errors")
        .unwrap();
    let section = format!("step \"Ada: no 'Epsilon attribute{section}");
    let prelude = "step() { echo \"== $1\"; }\nfail() { echo \"$1\" >&2; exit 1; }\n";
    Command::new("bash")
        .arg("-c")
        .arg(format!("set -euo pipefail\n{prelude}{section}"))
        .current_dir(root)
        .output()
        .unwrap()
}

#[cfg(unix)]
#[test]
fn model_epsilon_passes_the_gate() {
    if !tool_present("bash", "--version") {
        return;
    }
    // Given an Ada source that uses Real'Model_Epsilon only
    let source = "Eps : constant Real := Real'Model_Epsilon;\n";
    // When the Ada epsilon step runs
    let out = epsilon_gate("model_epsilon", source);
    // Then the step passes
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[cfg(unix)]
#[test]
fn epsilon_attribute_fails_the_gate_and_names_the_line() {
    if !tool_present("bash", "--version") {
        return;
    }
    // Given an Ada source that uses the attribute Real'Epsilon on line 2
    let source = "with Foo;\n   Eps : constant Real := Real'Epsilon;\n";
    // When the Ada epsilon step runs
    let out = epsilon_gate("epsilon_attribute", source);
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    // Then the step fails and names the file and the line
    assert!(!out.status.success());
    assert!(text.contains("ada/src/probe.adb:2:"), "{text}");
}
