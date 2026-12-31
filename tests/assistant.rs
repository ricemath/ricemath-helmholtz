//! Assistant catalog examples, search regression and installed package resource.
use std::path::Path;
use std::process::Command;

fn python(arguments: &[&str]) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = Command::new("python3")
        .args(arguments)
        .env("PYTHONPATH", root.join("python"))
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .current_dir(root)
        .output()
        .expect("run Python assistant check");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn missing_entry_and_wrong_example_are_rejected() {
    python(&["tools/check_assistant.py", "pyrmathhelmholtz", "--self-test"]);
}

#[test]
fn examples_and_questions_agree() {
    python(&["tools/check_assistant.py", "pyrmathhelmholtz"]);
}

#[test]
fn package_resource_matches_documentation() {
    python(&[
        "-c",
        "from importlib.resources import files; from pathlib import Path; \
         assert files('pyrmathhelmholtz').joinpath('assistant.json').read_bytes() == \
         Path('docs/assistant/functions.json').read_bytes()",
    ]);
}
