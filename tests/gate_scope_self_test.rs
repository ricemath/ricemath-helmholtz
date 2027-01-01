//! Runs the self-test of `tools/gate_scope.py`, which checks the shorter review gate
//! against tools/gate.sh. The test passes with a message when python3 or the file is absent,
//! because the crate package does not ship tools/.

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.is_file() {
        eprintln!("gate_scope self-test skipped: tools/gate_scope.py is not present");
        return;
    }
    let python = Command::new("python3").arg("--version").output();
    if python.map_or(true, |out| !out.status.success()) {
        eprintln!("gate_scope self-test skipped: python3 is not installed");
        return;
    }
    let out = Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg("--self-test")
        .current_dir(root)
        .output()
        .expect("python3 runs");
    assert!(
        out.status.success(),
        "gate_scope self-test failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn review_scope_classifies_known_paths() {
    // Given known review paths, when classified, then only their affected steps are selected.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gate_scope.py").is_file() {
        return;
    }
    let out = Command::new("python3")
        .args([
            "-I",
            "-c",
            r"
import runpy
scope = runpy.run_path('tools/gate_scope.py')
kept = scope['kept']
for path, want in (
    ('tests/state.rs', {'rust'}),
    ('tools/gate.d/25-php.sh', {'php'}),
    ('tools/language_gaps/php.txt', {'php'}),
    ('tools/lint/php.toml', {'php'}),
    ('AGENTS.md', set()),
    ('README.md', set()),
    ('docs/design.md', set()),
    ('src/state.rs', None),
    ('capi/src/lib.rs', None),
    ('tools/gate.d/25-shared.sh', None),
    ('unknown.file', None),
):
    assert kept([path]) == want, path
",
        ])
        .current_dir(root)
        .output()
        .expect("python3 runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
