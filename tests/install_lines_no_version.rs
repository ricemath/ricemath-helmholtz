//! Checks that no pip or npm install line of the public pages names a version number.
//! A registry's newest release is what the command installs, so a number on the line goes stale.

use std::fs;
use std::path::Path;

const PAGES: &[(&str, &str)] = &[
    ("README.md", include_str!("../README.md")),
    ("python/README.md", include_str!("../python/README.md")),
    ("wasm/js/README.md", include_str!("../wasm/js/README.md")),
    ("go/README.md", include_str!("../go/README.md")),
    ("perl/README.md", include_str!("../perl/README.md")),
];

/// True when the text holds a number of the form digits.digits.digits (such as 0.1.1).
fn has_three_part_version(line: &str) -> bool {
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric()) {
            let mut parts = 0;
            let mut j = i;
            loop {
                let start = j;
                while j < bytes.len() && bytes[j].is_ascii_digit() {
                    j += 1;
                }
                if j == start {
                    break;
                }
                parts += 1;
                if parts == 3 {
                    return true;
                }
                if j + 1 < bytes.len() && bytes[j] == b'.' && bytes[j + 1].is_ascii_digit() {
                    j += 1;
                } else {
                    break;
                }
            }
        }
        i += 1;
    }
    false
}

fn is_install_line(line: &str) -> bool {
    line.contains("pip install") || line.contains("npm install")
}

fn versioned_install_lines(name: &str, text: &str) -> Vec<String> {
    text.lines()
        .filter(|line| is_install_line(line) && has_three_part_version(line))
        .map(|line| format!("{name}: {line}"))
        .collect()
}

#[test]
fn public_pages_install_lines_name_no_version() {
    // Given the public pages, when each pip or npm install line is read, then none names a version.
    let mut bad = Vec::new();
    for (name, text) in PAGES {
        bad.extend(versioned_install_lines(name, text));
    }
    assert!(bad.is_empty(), "install lines with a version: {bad:#?}");
}

#[test]
fn docs_install_lines_name_no_version() {
    // Given each Markdown file under docs/, when each pip or npm install line is read, then none names a version.
    // The docs folder is not in the crate package, so the check runs only in the repository.
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs");
    if !docs.is_dir() {
        return;
    }
    let mut stack = vec![docs];
    let mut bad = Vec::new();
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "md") {
                if let Ok(text) = fs::read_to_string(&path) {
                    bad.extend(versioned_install_lines(&path.display().to_string(), &text));
                }
            }
        }
    }
    assert!(bad.is_empty(), "install lines with a version: {bad:#?}");
}

#[test]
fn version_detector_finds_three_part_numbers_only() {
    // Given install lines with and without numbers, when each is checked, then only the versioned one is found.
    assert!(has_three_part_version(
        "- Python: `pip install pyrmathhelmholtz` (PyPI, release 0.1.1)."
    ));
    assert!(!has_three_part_version(
        "pip install ../target/wheels/pyrmathhelmholtz-*.whl"
    ));
    assert!(!has_three_part_version("npm install @ricemath/helmholtz"));
    assert!(!has_three_part_version(
        "pip install ricemath-helmholtz==1.2"
    ));
}
