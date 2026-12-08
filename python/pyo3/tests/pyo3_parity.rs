//! Criteria of HELM-PYTHON-PYO3-PYRMATHHELMHOLTZ-2: the functions of the pyo3 module compared with
//! the ctypes package (names, signatures, error classes, result bits, buffer inputs, stubs), and
//! the package has no numpy and no `unsafe`.
//!
//! Each test runs `tests/parity.py` with one check on the cdylib that cargo built for this run.
//! The ctypes layer loads the C library that `RICEMATH_HELMHOLTZ_LIB` names, or the repository
//! build (`target/release`).

use std::path::{Path, PathBuf};
use std::process::Command;

/// The directory of the pyo3 package.
fn package_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Copies the built cdylib to `<dir>/pyrmathhelmholtz/_native_pyo3.abi3.so` and returns `<dir>`.
fn module_dir(test: &str) -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_default();
    let profile = exe
        .ancestors()
        .skip(1)
        .find(|dir| dir.join("lib_native_pyo3.so").is_file())
        .map(Path::to_path_buf)
        .unwrap_or_default();
    let built = profile.join("lib_native_pyo3.so");
    assert!(
        built.is_file(),
        "the cdylib {} is not built",
        built.display()
    );
    let dir = profile.join(format!("pyo3-parity-{test}"));
    let package = dir.join("pyrmathhelmholtz");
    assert!(std::fs::create_dir_all(&package).is_ok());
    let copied = std::fs::copy(&built, package.join("_native_pyo3.abi3.so"));
    assert!(copied.is_ok(), "cannot copy the cdylib: {copied:?}");
    dir
}

/// Runs one check of `parity.py` and asserts that it passes.
fn check(name: &str) {
    let dir = module_dir(name);
    let output = Command::new("python3")
        .arg(package_dir().join("tests/parity.py"))
        .arg(&dir)
        .arg(name)
        .env("PYTHONPATH", package_dir().join(".."))
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .output();
    let Ok(out) = output else {
        assert!(output.is_ok(), "cannot run python3");
        return;
    };
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        out.status.success() && text.trim_end().ends_with("ok"),
        "{text}"
    );
}

/// public names and signatures match.
#[test]
fn public_names_and_signatures_match() {
    check("names");
}

/// error classes match per function.
#[test]
fn error_classes_match_per_function() {
    check("errors");
}

/// f64 and f32 forms agree with ctypes.
#[test]
fn f64_and_f32_forms_agree_with_ctypes() {
    check("forms");
}

/// buffer protocol inputs and the empty slice edge case.
#[test]
fn buffer_protocol_inputs_and_empty_slices() {
    check("buffers");
}

/// stubs match the module.
#[test]
fn stubs_match_the_module() {
    check("stubs");
}

/// no numpy and no unsafe.
#[test]
fn no_numpy_and_no_unsafe() {
    let manifest = std::fs::read_to_string(package_dir().join("Cargo.toml")).unwrap_or_default();
    assert!(!manifest.is_empty() && !manifest.contains("numpy"));
    let sources = std::fs::read_dir(package_dir().join("src"));
    let Ok(sources) = sources else {
        assert!(sources.is_ok(), "cannot read src/");
        return;
    };
    let mut count = 0;
    for entry in sources.flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "rs") {
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            assert!(!text.contains("unsafe"), "{} has unsafe", path.display());
            assert!(!text.contains("numpy"), "{} names numpy", path.display());
            count += 1;
        }
    }
    assert!(count >= 2, "found {count} source files");
}
