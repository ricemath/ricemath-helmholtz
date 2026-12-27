//! Linux: the shared library has the SONAME lib<name>.so, and a program linked with its full path
//! records only the short name. Given a Linux build, when the library is linked, then it has the
//! SONAME lib<name>.so (capi/build.rs).
#![cfg(target_os = "linux")]

use std::{
    path::{Path, PathBuf},
    process::Command,
};

type TestResult = Result<(), String>;

const LIB_NAME: &str = "libricemath_helmholtz_capi.so";

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn path_str(path: &Path) -> Result<&str, String> {
    path.to_str()
        .ok_or_else(|| format!("non-UTF-8 path {}", path.display()))
}

fn run(program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|error| format!("{program} did not start: {error}"))?;
    if !output.status.success() {
        return Err(format!("{program} {args:?} failed"));
    }
    String::from_utf8(output.stdout).map_err(|error| format!("non-UTF-8 output: {error}"))
}

/// Builds the shared library with the same flags as the gate and returns its path.
fn built_library() -> Result<PathBuf, String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let status = Command::new(cargo)
        .current_dir(repo())
        .args([
            "build",
            "--offline",
            "--locked",
            "-p",
            "ricemath-helmholtz-capi",
            "--lib",
        ])
        .status()
        .map_err(|error| format!("cargo did not start: {error}"))?;
    if !status.success() {
        return Err("building the C library failed".to_string());
    }
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| repo().join("target"), PathBuf::from);
    let library = target.join("debug").join(LIB_NAME);
    if !library.is_file() {
        return Err(format!("missing {}", library.display()));
    }
    Ok(library)
}

/// The names in the "(NEEDED)" and "(SONAME)" lines of `readelf -d`.
fn readelf_names(file: &Path, tag: &str) -> Result<Vec<String>, String> {
    let text = run("readelf", &["-d", path_str(file)?])?;
    Ok(text
        .lines()
        .filter(|line| line.contains(tag))
        .filter_map(|line| {
            let start = line.find('[')? + 1;
            let end = line.find(']')?;
            Some(line[start..end].to_string())
        })
        .collect())
}

#[test]
fn given_linux_build_when_linked_then_soname_is_short_library_name() -> TestResult {
    let library = built_library()?;
    let names = readelf_names(&library, "(SONAME)")?;
    if names != vec![LIB_NAME.to_string()] {
        return Err(format!("SONAME is {names:?}"));
    }
    Ok(())
}

#[test]
fn given_program_linked_with_full_path_when_read_then_needed_is_short_name() -> TestResult {
    let library = built_library()?;
    let out_dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let program = out_dir.join("soname-smoke");
    let source = repo().join("capi/tests/smoke.c");
    let include = repo().join("capi/include");
    run(
        "cc",
        &[
            "-std=c99",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-pedantic",
            "-I",
            path_str(&include)?,
            path_str(&source)?,
            path_str(&library)?,
            "-lm",
            "-ldl",
            "-lpthread",
            "-o",
            path_str(&program)?,
        ],
    )?;
    let needed = readelf_names(&program, "(NEEDED)")?;
    if !needed.iter().any(|name| name == LIB_NAME) {
        return Err(format!("NEEDED is {needed:?}"));
    }
    if needed.iter().any(|name| name.contains('/')) {
        return Err(format!("NEEDED has a path: {needed:?}"));
    }
    Ok(())
}
