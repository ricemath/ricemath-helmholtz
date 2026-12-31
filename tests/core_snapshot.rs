//! The shared-number snapshot checker rejects a changed byte and names its file.
#![cfg(test)]

#[test]
fn snapshot_checker_rejects_changed_missing_extra_and_linked_files() {
    let output = std::process::Command::new("python3")
        .args(["-I", "tools/check_core_snapshot.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("self-test changed: src/measured.rs: changed file"));
    assert!(text.contains("self-test missing:"));
    assert!(text.contains("self-test extra:"));
    assert!(text.contains("self-test linked:"));
    assert!(text.contains("self-test linked-directory:"));
}
