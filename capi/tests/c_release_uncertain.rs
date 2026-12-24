//! Release archive, document and example checks for the optional uncertainty header.
//! Scenarios: Optional header in release archive; Plain-first C documentation; Documented note
//! handling; Linked-input documentation. Offline; each test runs in a few seconds.

use std::{fs, path::PathBuf, process::Command};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// Build the static library and return its path.
fn library() -> PathBuf {
    let status = Command::new(env!("CARGO"))
        .args([
            "build",
            "--release",
            "-p",
            "ricemath-helmholtz-capi",
            "--offline",
        ])
        .current_dir(root())
        .status()
        .expect("cargo runs");
    assert!(status.success());
    root().join("target/release/libricemath_helmholtz_capi.a")
}

/// Stage the include directory as the release workflow does and return it.
fn stage(name: &str) -> PathBuf {
    let dir = root().join("target").join(name).join("include");
    fs::create_dir_all(&dir).expect("stage dir");
    for header in ["ricemath_helmholtz.h", "ricemath_helmholtz_uncertain.h"] {
        fs::copy(root().join("capi/include").join(header), dir.join(header)).expect("copy");
    }
    dir
}

fn compile(include: &PathBuf, source: &str, lib: &PathBuf, exe: &str) -> PathBuf {
    let out = root().join("target").join(exe);
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(include)
        .arg(root().join(source))
        .arg(lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&out)
        .status()
        .expect("cc runs");
    assert!(status.success(), "{source} does not compile");
    out
}

#[test]
fn given_release_workflow_when_read_then_both_headers_are_staged_and_listed() {
    let workflow = read(".github/workflows/c-release.yml");
    assert!(workflow.contains("LIB_HEADER_UNCERTAIN: ricemath_helmholtz_uncertain.h"));
    assert!(workflow.contains("cp capi/include/\"$LIB_HEADER_UNCERTAIN\" \"$package/include/\""));
    assert!(workflow.contains("grep -q \"include/$LIB_HEADER_UNCERTAIN\" listing.txt"));
    assert!(workflow.contains("capi/examples/uncertain.c"));
}

#[test]
fn given_staged_headers_when_consumers_compile_then_plain_and_uncertain_link() {
    let lib = library();
    let include = stage("capi-release-check");
    compile(&include, "capi/tests/smoke.c", &lib, "capi-release-plain");
    compile(
        &include,
        "capi/tests/uncertain_measured.c",
        &lib,
        "capi-release-measured",
    );
    // A plain-only staged directory still builds the plain consumer: the plain header is alone.
    let plain = root().join("target/capi-release-plain-only/include");
    fs::create_dir_all(&plain).expect("dir");
    fs::copy(
        root().join("capi/include/ricemath_helmholtz.h"),
        plain.join("ricemath_helmholtz.h"),
    )
    .expect("copy");
    compile(
        &plain,
        "capi/tests/smoke.c",
        &lib,
        "capi-release-plain-only-exe",
    );
    assert!(!read("capi/include/ricemath_helmholtz.h").contains("rm_measured"));
}

#[test]
fn given_c_document_when_read_then_plain_first_and_measured_section_last() {
    let doc = read("docs/c-api.md");
    let pos = |h: &str| doc.find(h).unwrap_or_else(|| panic!("missing {h}"));
    let section = pos("\n## Numbers with an uncertainty\n");
    for earlier in [
        "## Prebuilt archives",
        "## Water example",
        "## Release notes",
        "## Help",
    ] {
        assert!(pos(earlier) < section, "{earlier} must come first");
    }
    assert!(
        section < pos("\n## Technical notes\n"),
        "Technical notes stays last"
    );
    let body = &doc[section..];
    let plain_call = body
        .find("rm_helmholtz_water_viscosity(")
        .expect("plain call");
    let measured_call = body
        .find("rm_helmholtz_water_viscosity_u(")
        .expect("measured call");
    let lower = body
        .find("rm_helmholtz_water_viscosity_propagate(")
        .expect("lower-level form");
    assert!(plain_call < measured_call && measured_call < lower);
    assert_eq!(doc.matches("\n## Numbers with an uncertainty\n").count(), 1);
}

#[test]
fn given_documented_example_when_run_then_note_handling_is_shown() {
    let doc = read("docs/c-api.md");
    let source = read("capi/examples/uncertain.c");
    assert!(
        doc.contains(&source),
        "the document must quote capi/examples/uncertain.c verbatim"
    );
    let lib = library();
    let include = stage("capi-release-example");
    let exe = compile(
        &include,
        "capi/examples/uncertain.c",
        &lib,
        "capi-release-uncertain-run",
    );
    let output = Command::new(exe).output().expect("example runs");
    assert!(
        output.status.success(),
        "example exit status: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    let text = String::from_utf8(output.stdout).expect("utf8");
    assert!(
        doc.contains(text.trim_end()),
        "the document must show the example output:\n{text}"
    );
    assert!(text.contains("measured viscosity value="));
    assert!(
        text.contains("std_dev=0\n"),
        "exact inputs give zero std_dev"
    );
    assert!(
        text.contains("warning:"),
        "a near limit note is a warning, not a failure"
    );
    assert!(text.contains("bad std_dev error status=263"));
}

#[test]
fn given_lower_level_text_when_read_then_layouts_and_rules_are_named() {
    let doc = read("docs/c-api.md");
    let body = &doc[doc
        .find("\n## Numbers with an uncertainty\n")
        .expect("section")..];
    for required in [
        "unit",
        "temperature difference",
        "zero std_dev",
        "NULL correlation",
        "row-major",
        "out_grad",
        "exact input",
        "output memory",
    ] {
        assert!(body.contains(required), "missing {required}");
    }
    let header = read("capi/include/ricemath_helmholtz_uncertain.h");
    assert!(header.contains("rm_helmholtz_water_viscosity_propagate("));
}
