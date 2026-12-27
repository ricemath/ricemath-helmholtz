//! Linux: the shared library has the SONAME lib<name>.so, and a program linked with its full path
//! records only the short name. Given a Linux build, when the library is linked, then it has the
//! SONAME lib<name>.so (capi/build.rs).
#![cfg(target_os = "linux")]

use std::{path::PathBuf, process::Command};

const LIB_NAME: &str = "libricemath_helmholtz_capi.so";

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn run(program: &str, args: &[&str]) -> String {
    let output = Command::new(program)
        .args(args)
        .output()
        .unwrap_or_else(|error| panic!("{program} did not start: {error}"));
    assert!(output.status.success(), "{program} {args:?} failed");
    String::from_utf8(output.stdout).expect("UTF-8 output")
}

/// Builds the shared library with the same flags as the gate and returns its path.
fn built_library() -> PathBuf {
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
        .expect("cargo did not start");
    assert!(status.success(), "building the C library failed");
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| repo().join("target"));
    let library = target.join("debug").join(LIB_NAME);
    assert!(library.is_file(), "missing {}", library.display());
    library
}

/// The names in the "(NEEDED)" and "(SONAME)" lines of `readelf -d`.
fn readelf_names(file: &PathBuf, tag: &str) -> Vec<String> {
    let text = run("readelf", &["-d", file.to_str().expect("UTF-8 path")]);
    text.lines()
        .filter(|line| line.contains(tag))
        .filter_map(|line| {
            let start = line.find('[')? + 1;
            let end = line.find(']')?;
            Some(line[start..end].to_string())
        })
        .collect()
}

#[test]
fn given_linux_build_when_linked_then_soname_is_short_library_name() {
    let library = built_library();
    assert_eq!(
        readelf_names(&library, "(SONAME)"),
        vec![LIB_NAME.to_string()]
    );
}

#[test]
fn given_program_linked_with_full_path_when_read_then_needed_is_short_name() {
    let library = built_library();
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
            include.to_str().expect("UTF-8 path"),
            source.to_str().expect("UTF-8 path"),
            library.to_str().expect("UTF-8 path"),
            "-lm",
            "-ldl",
            "-lpthread",
            "-o",
            program.to_str().expect("UTF-8 path"),
        ],
    );
    let needed = readelf_names(&program, "(NEEDED)");
    assert!(
        needed.iter().any(|name| name == LIB_NAME),
        "NEEDED is {needed:?}"
    );
    assert!(
        needed.iter().all(|name| !name.contains('/')),
        "NEEDED has a path: {needed:?}"
    );
}
