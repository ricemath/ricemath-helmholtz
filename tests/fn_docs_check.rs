//! Tests of the gate check `tools/lint/check_fn_docs.py` and of its gate steps.

mod tool_present;
use tool_present::tool_present;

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
    if !tool_present("python3", "--version") {
        return;
    }
    let (ok, out) = check(Path::new(ROOT));
    assert!(ok, "{out}");
    assert!(out.contains("all sections present"), "{out}");
}

#[test]
fn a_function_without_sections_fails_with_file_and_line() {
    if !tool_present("python3", "--version") {
        return;
    }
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
    if !tool_present("python3", "--version") {
        return;
    }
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
    if !tool_present("python3", "--version") {
        return;
    }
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
    if !tool_present("python3", "--version") {
        return;
    }
    let source = format!("{FULL}pub fn f(g: fn() -> Result<(), ()>) -> u32 {{\n    0\n}}\n");
    let (ok, out) = check_source("result_argument", &source);
    assert!(ok, "{out}");
}

#[test]
fn attributes_and_methods_keep_their_doc_block() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Probe input, not an attribute of this file: split so that a text scan does not count it.
    let attributes = concat!(
        "    #[must_use]\n    #[",
        "expect(\n        dead_code,\n        reason = \"[\"\n    )]\n",
    );
    let source =
        format!("impl S {{\n{FULL}{attributes}    // A comment.\n    pub fn f() {{}}\n}}\n");
    let (ok, out) = check_source("attributes", &source);
    assert!(ok, "{out}");
}

#[test]
fn a_doc_block_does_not_carry_to_the_next_function() {
    if !tool_present("python3", "--version") {
        return;
    }
    let source = format!("{FULL}pub fn first() {{}}\npub fn second() {{}}\n");
    let (ok, out) = check_source("carry", &source);
    assert!(!ok, "{out}");
    assert!(out.contains("pub fn second is missing"), "{out}");
    assert!(!out.contains("pub fn first"), "{out}");
}

#[test]
fn a_heading_inside_a_code_fence_does_not_count() {
    if !tool_present("python3", "--version") {
        return;
    }
    let source = "/// # Usage\n/// # See also\n/// ```\n/// # Examples\n/// ```\npub fn f() {}\n";
    let (ok, out) = check_source("fence", source);
    assert!(!ok, "{out}");
    assert!(out.trim_end().ends_with("is missing # Examples"), "{out}");
}

#[test]
fn a_crate_internal_function_is_not_checked() {
    if !tool_present("python3", "--version") {
        return;
    }
    let source = format!("{FULL}pub fn f() {{}}\npub(crate) fn g() {{}}\nfn h() {{}}\n");
    let (ok, out) = check_source("internal", &source);
    assert!(ok, "{out}");
    assert!(out.contains("1 public functions"), "{out}");
}

#[test]
fn the_gate_runs_the_check_and_cargo_doc_with_warnings_as_errors() {
    if !tool_present("python3", "--version") {
        return;
    }
    let gate = fs::read_to_string(Path::new(ROOT).join("tools/gate.sh")).unwrap_or_default();
    let commands: Vec<&str> = gate.lines().map(str::trim).collect();
    assert!(commands.contains(&"python3 -I tools/lint/check_fn_docs.py"));
    assert!(commands.iter().any(|line| {
        line.starts_with("RUSTDOCFLAGS=\"-D warnings\" cargo doc ")
            && line.contains("--offline")
            && line.contains("--no-deps")
    }));
}

#[cfg(unix)]
fn copy_tree(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).unwrap();
    for entry in fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        let target = destination.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&path, &target);
        } else {
            fs::copy(path, target).unwrap();
        }
    }
}

#[cfg(unix)]
#[test]
fn lint_self_test_ignores_unavailable_checkout_metadata() {
    if !tool_present("python3", "--version") {
        return;
    }

    // Given a valid source copy with unavailable links in checkout-local metadata.
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("lint_metadata")
        .join(std::process::id().to_string());
    fs::create_dir_all(&root).unwrap();
    fs::copy(Path::new(ROOT).join("Cargo.toml"), root.join("Cargo.toml")).unwrap();
    for name in [
        ".cargo",
        "src",
        "tests",
        "tools",
        "examples",
        "capi",
        "excel-xll",
    ] {
        copy_tree(&Path::new(ROOT).join(name), &root.join(name));
    }
    for name in [".agents", ".aws", ".codegraph", ".codex"] {
        let directory = root.join(name);
        fs::create_dir_all(&directory).unwrap();
        let link = directory.join("unavailable");
        if fs::symlink_metadata(&link).is_err() {
            std::os::unix::fs::symlink(root.join("missing_metadata_target"), link).unwrap();
        }
    }

    // When the gate's lint self-test copies the source and runs its mutations.
    let output = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/lint/check_lints.py"))
        .arg("--self-test")
        .output()
        .unwrap();

    // Then metadata links do not break copying and all mutation checks pass.
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("lint standard v1: ok"));
}

#[test]
fn rust_only_transport_pages_keep_other_languages_unchanged() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given a Rust-only function section, when checking a language without a binding,
    // then only the shared function is required; removing the marker restores the check.
    let script = r"
import importlib.util
import pathlib
import tempfile
spec = importlib.util.spec_from_file_location('pages', 'tools/check_pages.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
with tempfile.TemporaryDirectory() as folder:
    root = pathlib.Path(folder)
    (root / 'src').mkdir()
    (root / 'docs/pages').mkdir(parents=True)
    (root / 'go').mkdir()
    (root / 'src/lib.rs').write_text('pub fn shared() {}\npub fn water_viscosity() {}\n')
    def section(name, rust=False):
        return ('### ' + name + '\n' + ('**Languages:** Rust.\n' if rust else '')
                + '\n'.join('**' + label + ':** value' for label in module.LABELS) + '\n\n')
    def page(body):
        return module.LANGUAGES + '\n\n' + body + '## Release notes\n\n' + module.FOOTER
    canonical = page(section('shared') + section('water_viscosity', True))
    (root / 'docs/pages/functions.md').write_text(canonical)
    (root / 'README.md').write_text(canonical)
    (root / 'go/README.md').write_text(page(section('shared')))
    (root / 'docs/ada.md').write_text(page(section('shared')))
    assert module.check(root) == [], module.check(root)
    (root / 'docs/pages/functions.md').write_text(canonical.replace('**Languages:** Rust.', ''))
    assert any('go/README.md: missing function section waterviscosity' in fault
               for fault in module.check(root))
";
    let status = Command::new("python3")
        .args(["-I", "-c", script])
        .status()
        .unwrap();
    assert!(status.success());
}

#[test]
fn generated_forms_inherit_docs_but_handwritten_forms_are_checked() {
    if !Path::new(ROOT).join("tools").is_dir() || !tool_present("python3", "--version") {
        println!("generated-form reader check skipped outside the repository");
        return;
    }
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("generated_form_docs");
    let generated = root.join("src/generated");
    fs::create_dir_all(&generated).unwrap();
    fs::write(generated.join("forms.rs"), "pub fn value_ratio() {}\n").unwrap();
    let plain = root.join("src/lib.rs");
    fs::write(&plain, format!("{FULL}pub fn value() {{}}\n")).unwrap();
    let (ok, output) = check(&root);
    assert!(ok, "{output}");
    assert!(output.contains("1 public functions"), "{output}");
    fs::write(&plain, "pub fn handwritten_f32() {}\n").unwrap();
    let (ok, output) = check(&root);
    assert!(!ok, "{output}");
    assert!(output.contains("handwritten_f32 is missing"), "{output}");
}
