//! Tests of the gate check `tools/lint/check_fn_docs.py` and of its gate steps.

use std::fs;
use std::path::Path;
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const FULL: &str = "/// # Usage\n/// # Examples\n/// # See also\n";

/// Run the check on a crate root; return the success flag and the output.
fn check(root: &Path) -> (bool, String) {
    let output = Command::new("python3")
        .arg("-I")
        .arg(Path::new(ROOT).join("tools/lint/check_fn_docs.py"))
        .arg(root)
        .output();
    match output {
        Ok(o) => (
            o.status.success(),
            String::from_utf8_lossy(&o.stdout).into_owned(),
        ),
        Err(e) => (false, format!("python3 did not start: {e}")),
    }
}

/// Run the check on a made-up crate whose one source file is `source`.
fn check_source(name: &str, source: &str) -> (bool, String) {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("fn_docs_check")
        .join(name);
    let nested = root.join("src/nested");
    let written =
        fs::create_dir_all(&nested).and_then(|()| fs::write(nested.join("probe.rs"), source));
    assert!(written.is_ok(), "{written:?}");
    check(&root)
}

#[test]
fn the_crate_passes() {
    let (ok, out) = check(Path::new(ROOT));
    assert!(ok, "{out}");
    assert!(out.contains("all sections present"), "{out}");
}

#[test]
fn a_function_without_sections_fails_with_file_and_line() {
    let (ok, out) = check_source("bare", "//! Probe.\n\n/// Text.\npub fn bare() {}\n");
    assert!(!ok, "{out}");
    assert!(
        out.contains(
            "src/nested/probe.rs:4: pub fn bare is missing # Usage, # Examples, # See also"
        ),
        "{out}"
    );
}

#[test]
fn each_section_is_required() {
    for (name, section) in [
        ("usage", "# Usage"),
        ("examples", "# Examples"),
        ("see_also", "# See also"),
    ] {
        let doc = FULL.replace(&format!("/// {section}\n"), "");
        let (ok, out) = check_source(name, &format!("{doc}pub fn f() {{}}\n"));
        assert!(!ok, "{out}");
        assert!(
            out.trim_end().ends_with(&format!("is missing {section}")),
            "{out}"
        );
    }
}

#[test]
fn errors_section_is_required_for_a_result() {
    let signature =
        "pub const fn f<T>(\n    x: [T; 2],\n) -> Result<(), ()>\nwhere\n    T: Copy,\n{\n}\n";
    let (ok, out) = check_source("no_errors", &format!("{FULL}{signature}"));
    assert!(!ok, "{out}");
    assert!(out.trim_end().ends_with("is missing # Errors"), "{out}");

    let (ok, out) = check_source("with_errors", &format!("{FULL}/// # Errors\n{signature}"));
    assert!(ok, "{out}");
}

#[test]
fn a_result_argument_needs_no_errors_section() {
    let source = format!("{FULL}pub fn f(g: fn() -> Result<(), ()>) -> u32 {{\n    0\n}}\n");
    let (ok, out) = check_source("result_argument", &source);
    assert!(ok, "{out}");
}

#[test]
fn attributes_and_methods_keep_their_doc_block() {
    let attributes =
        "    #[must_use]\n    #[expect(\n        dead_code,\n        reason = \"[\"\n    )]\n";
    let source =
        format!("impl S {{\n{FULL}{attributes}    // A comment.\n    pub fn f() {{}}\n}}\n");
    let (ok, out) = check_source("attributes", &source);
    assert!(ok, "{out}");
}

#[test]
fn a_doc_block_does_not_carry_to_the_next_function() {
    let source = format!("{FULL}pub fn first() {{}}\npub fn second() {{}}\n");
    let (ok, out) = check_source("carry", &source);
    assert!(!ok, "{out}");
    assert!(out.contains("pub fn second is missing"), "{out}");
    assert!(!out.contains("pub fn first"), "{out}");
}

#[test]
fn a_heading_inside_a_code_fence_does_not_count() {
    let source = "/// # Usage\n/// # See also\n/// ```\n/// # Examples\n/// ```\npub fn f() {}\n";
    let (ok, out) = check_source("fence", source);
    assert!(!ok, "{out}");
    assert!(out.trim_end().ends_with("is missing # Examples"), "{out}");
}

#[test]
fn a_crate_internal_function_is_not_checked() {
    let source = format!("{FULL}pub fn f() {{}}\npub(crate) fn g() {{}}\nfn h() {{}}\n");
    let (ok, out) = check_source("internal", &source);
    assert!(ok, "{out}");
    assert!(out.contains("1 public functions"), "{out}");
}

#[test]
fn the_gate_runs_the_check_and_cargo_doc_with_warnings_as_errors() {
    let gate = fs::read_to_string(Path::new(ROOT).join("tools/gate.sh")).unwrap_or_default();
    let commands: Vec<&str> = gate.lines().map(str::trim).collect();
    assert!(commands.contains(&"python3 -I tools/lint/check_fn_docs.py"));
    assert!(commands.iter().any(|line| {
        line.starts_with("RUSTDOCFLAGS=\"-D warnings\" cargo doc ")
            && line.contains("--offline")
            && line.contains("--no-deps")
    }));
}
