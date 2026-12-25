//! Release archive, document and example checks for the optional uncertainty header.
//! Scenarios: Optional header in release archive; Plain-first C documentation; Documented note
//! handling; Linked-input documentation. Offline; each test runs in a few seconds.

#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;
#[cfg(all(unix, not(target_env = "musl")))]
use tool_present::tool_present;

use std::{
    fs, io,
    path::{Path, PathBuf},
    process::Command,
};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(path: &str) -> io::Result<String> {
    fs::read_to_string(root().join(path))
}

#[cfg(all(unix, not(target_env = "musl")))]
/// Build the static library and return its path.
fn library() -> io::Result<PathBuf> {
    let status = Command::new(env!("CARGO"))
        .args([
            "build",
            "--release",
            "-p",
            "ricemath-helmholtz-capi",
            "--offline",
        ])
        .current_dir(root())
        .status()?;
    assert!(status.success());
    Ok(root().join("target/release/libricemath_helmholtz_capi.a"))
}

#[cfg(all(unix, not(target_env = "musl")))]
/// Stage the include directory as the release workflow does and return it.
fn stage(name: &str, both: bool) -> io::Result<PathBuf> {
    let dir = root().join("target").join(name).join("include");
    fs::create_dir_all(&dir)?;
    let headers: &[&str] = if both {
        &["ricemath_helmholtz.h", "ricemath_helmholtz_uncertain.h"]
    } else {
        &["ricemath_helmholtz.h"]
    };
    for header in headers {
        fs::copy(root().join("capi/include").join(header), dir.join(header))?;
    }
    Ok(dir)
}

#[cfg(all(unix, not(target_env = "musl")))]
fn compile(include: &Path, source: &str, lib: &Path, exe: &str) -> io::Result<PathBuf> {
    let out = root().join("target").join(exe);
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(include)
        .arg(root().join(source))
        .arg(lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&out)
        .status()?;
    assert!(status.success(), "{source} does not compile");
    Ok(out)
}

#[test]
fn given_release_workflow_when_read_then_both_headers_are_staged_and_listed() -> io::Result<()> {
    let workflow = read(".github/workflows/c-release.yml")?;
    assert!(workflow.contains("LIB_HEADER_UNCERTAIN: ricemath_helmholtz_uncertain.h"));
    assert!(workflow.contains("cp capi/include/\"$LIB_HEADER_UNCERTAIN\" \"$package/include/\""));
    assert!(workflow.contains("grep -q \"include/$LIB_HEADER_UNCERTAIN\" listing.txt"));
    assert!(workflow.contains("capi/examples/uncertain.c"));
    Ok(())
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn given_staged_headers_when_consumers_compile_then_plain_and_uncertain_link() -> io::Result<()> {
    if !tool_present("cc", "--version") {
        return Ok(());
    }
    let lib = library()?;
    let both = stage("capi-release-check", true)?;
    compile(&both, "capi/tests/smoke.c", &lib, "capi-release-plain")?;
    compile(
        &both,
        "capi/tests/uncertain_measured.c",
        &lib,
        "capi-release-measured",
    )?;
    // The plain consumer builds with the plain header alone, which has no uncertainty names.
    let plain = stage("capi-release-plain-only", false)?;
    compile(&plain, "capi/tests/smoke.c", &lib, "capi-release-plain-bin")?;
    assert!(!read("capi/include/ricemath_helmholtz.h")?.contains("rm_measured"));
    Ok(())
}

#[test]
fn given_c_document_when_read_then_plain_first_and_measured_section_last() -> io::Result<()> {
    let doc = read("docs/c-api.md")?;
    let heading = "\n## Numbers with an uncertainty\n";
    let section = doc.find(heading);
    assert!(section.is_some(), "missing section");
    let section = section.unwrap_or(0);
    for earlier in [
        "## Prebuilt archives",
        "## Water example",
        "## Release notes",
        "## Help",
    ] {
        assert!(
            doc.find(earlier).is_some_and(|p| p < section),
            "{earlier} must come first"
        );
    }
    assert!(
        doc.find("\n## Technical notes\n")
            .is_some_and(|p| section < p)
    );
    let body = &doc[section..];
    let plain = body.find("rm_helmholtz_water_viscosity(");
    let measured = body.find("rm_helmholtz_water_viscosity_u(");
    let lower = body.find("rm_helmholtz_water_viscosity_propagate(");
    assert!(plain < measured && measured < lower && plain.is_some());
    assert_eq!(doc.matches(heading).count(), 1);
    Ok(())
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn given_documented_example_when_run_then_note_handling_is_shown() -> io::Result<()> {
    let doc = read("docs/c-api.md")?;
    let source = read("capi/examples/uncertain.c")?;
    assert!(
        doc.contains(&source),
        "the document must quote capi/examples/uncertain.c verbatim"
    );
    if !tool_present("cc", "--version") {
        return Ok(());
    }
    let lib = library()?;
    let include = stage("capi-release-example", true)?;
    let exe = compile(
        &include,
        "capi/examples/uncertain.c",
        &lib,
        "capi-release-uncertain-run",
    )?;
    let output = Command::new(exe).output()?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(output.status.success(), "example exit status: {text}");
    assert!(
        doc.contains(text.trim_end()),
        "the document must show the example output:\n{text}"
    );
    assert!(text.contains("measured viscosity value="));
    assert!(
        text.contains("std_dev=0\n"),
        "exact inputs give zero std_dev"
    );
    assert!(text.contains("warning:"), "a near limit note is a warning");
    assert!(text.contains("bad std_dev error status=263"));
    Ok(())
}

#[test]
fn given_lower_level_text_when_read_then_layouts_and_rules_are_named() -> io::Result<()> {
    let doc = read("docs/c-api.md")?;
    let start = doc.find("\n## Numbers with an uncertainty\n");
    assert!(start.is_some(), "missing section");
    let body = &doc[start.unwrap_or(0)..];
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
    assert!(
        read("capi/include/ricemath_helmholtz_uncertain.h")?
            .contains("rm_helmholtz_water_viscosity_propagate(")
    );
    Ok(())
}
