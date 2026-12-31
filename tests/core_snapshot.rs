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

fn copy_folder(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let destination = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_folder(&entry.path(), &destination);
        } else {
            std::fs::copy(entry.path(), destination).unwrap();
        }
    }
}

#[test]
fn changed_byte_makes_cli_fail_and_name_the_file() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let copy = root.join(format!("target/core-snapshot-cli-{}", std::process::id()));
    copy_folder(&root.join("vendor/generated/num-core"), &copy);
    let changed = copy.join("src/measured.rs");
    let mut bytes = std::fs::read(&changed).unwrap();
    bytes[0] ^= 1;
    std::fs::write(changed, bytes).unwrap();
    let output = std::process::Command::new("python3")
        .args(["-I", "tools/check_core_snapshot.py"])
        .arg(&copy)
        .current_dir(root)
        .output()
        .unwrap();
    std::fs::remove_dir_all(copy).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stdout).contains("src/measured.rs: changed file"));
}
