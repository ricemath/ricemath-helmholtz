//! Criteria of HELM-PYTHON-PYO3-PYRMATHHELMHOLTZ-1: the package, the import of the module and the
//! exception classes, compared with the ctypes layer `python/pyrmathhelmholtz/_errors.py`.
//!
//! The Python checks run `python3` on the cdylib that cargo built for this test run. The ctypes
//! layer loads the C library of the repository build (`target/release`), or the library that
//! `RICEMATH_HELMHOLTZ_LIB` names.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The directory of the pyo3 package.
fn package_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The repository root.
fn repo_root() -> PathBuf {
    package_dir().join("../..")
}

/// Text of a file, or an empty string if it cannot be read (the asserts then fail).
fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

/// Copies the built cdylib to `<dir>/pyrmathhelmholtz/_native_pyo3.abi3.so` and returns `<dir>`.
fn module_dir(test: &str) -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_default();
    // The test binary is in target/<profile>/deps or, with the newer build-dir layout, in
    // target/<profile>/build/<package>/<hash>: the cdylib is in the nearest ancestor that holds it.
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
    let dir = profile.join(format!("pyo3-test-{test}"));
    let package = dir.join("pyrmathhelmholtz");
    assert!(
        std::fs::create_dir_all(&package).is_ok(),
        "cannot create {}",
        package.display()
    );
    let copied = std::fs::copy(&built, package.join("_native_pyo3.abi3.so"));
    assert!(copied.is_ok(), "cannot copy the cdylib: {copied:?}");
    dir
}

/// Runs a Python script with `n` = the pyo3 module and `c` = the ctypes `_errors` module;
/// returns the exit success and the output.
fn run_python(test: &str, body: &str) -> (bool, String) {
    let dir = module_dir(test);
    let prelude = "import sys\nimport types\nimport pyrmathhelmholtz\n\
        pyrmathhelmholtz.__path__.append(sys.argv[1] + '/pyrmathhelmholtz')\n\
        import pyrmathhelmholtz._native_pyo3 as n\nfrom pyrmathhelmholtz import _errors as c\n";
    let output = Command::new("python3")
        .arg("-c")
        .arg(format!("{prelude}{body}"))
        .arg(&dir)
        .env("PYTHONPATH", repo_root().join("python"))
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .output();
    match output {
        Ok(out) => (
            out.status.success(),
            format!(
                "{}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            ),
        ),
        Err(error) => (false, format!("cannot run python3: {error}")),
    }
}

/// The lines of the TOML table `[name]`, up to the next table header.
fn table(text: &str, name: &str) -> Vec<String> {
    let header = format!("[{name}]");
    text.lines()
        .skip_while(|line| line.trim() != header)
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(String::from)
        .collect()
}

/// pyo3 package builds outside the root workspace.
#[test]
fn pyo3_package_builds_outside_the_root_workspace() {
    // This test binary exists only if the package built; module_dir checks the cdylib.
    let dir = module_dir("build");
    assert!(dir.join("pyrmathhelmholtz/_native_pyo3.abi3.so").is_file());
    let root = read(&repo_root().join("Cargo.toml"));
    let workspace = table(&root, "workspace");
    assert!(
        workspace.contains(&"exclude = [\"python/pyo3\"]".to_string()),
        "{workspace:?}"
    );
    assert!(
        workspace
            .iter()
            .all(|line| !line.starts_with("members") || !line.contains("python")),
        "{workspace:?}"
    );
    let metadata = Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--offline",
            "--no-deps",
            "--format-version",
            "1",
            "--manifest-path",
        ])
        .arg(repo_root().join("Cargo.toml"))
        .output();
    let Ok(metadata) = metadata else {
        assert!(metadata.is_ok(), "cannot run cargo metadata");
        return;
    };
    assert!(
        metadata.status.success(),
        "{}",
        String::from_utf8_lossy(&metadata.stderr)
    );
    let text = String::from_utf8_lossy(&metadata.stdout);
    assert!(
        text.contains("ricemath-helmholtz-capi"),
        "the root workspace metadata lists no capi package"
    );
    assert!(
        !text.contains("pyrmathhelmholtz-pyo3"),
        "the root workspace includes python/pyo3"
    );
}

/// pyo3 manifest settings.
#[test]
fn pyo3_manifest_settings() {
    let manifest = read(&package_dir().join("Cargo.toml"));
    let lib = table(&manifest, "lib");
    assert!(
        lib.contains(&"crate-type = [\"cdylib\"]".to_string()),
        "{lib:?}"
    );
    let dependencies = table(&manifest, "dependencies");
    let pyo3: Vec<&String> = dependencies
        .iter()
        .filter(|line| line.starts_with("pyo3 "))
        .collect();
    assert_eq!(pyo3.len(), 1, "{dependencies:?}");
    let line = pyo3.first().map_or("", |line| line.as_str());
    assert!(
        line.contains("version = \"=0.30.1\""),
        "pyo3 is not pinned to one exact version: {line}"
    );
    assert!(
        line.contains("\"extension-module\""),
        "{line}"
    );
    let features = table(&manifest, "features");
    assert!(
        features.contains(&"default = [\"abi3\"]".to_string())
            && features.contains(&"abi3 = [\"pyo3/abi3-py311\"]".to_string())
            && features.contains(&"free-threaded = []".to_string()),
        "{features:?}"
    );
    assert!(
        dependencies
            .iter()
            .any(|line| line.starts_with("ricemath-helmholtz = { path = \"../..\" }"))
    );
    let root = read(&repo_root().join("Cargo.toml"));
    for kind in ["rust", "clippy"] {
        let expected = table(&root, &format!("workspace.lints.{kind}"));
        assert!(!expected.is_empty(), "the root has no lint table {kind}");
        let copied = table(&manifest, &format!("workspace.lints.{kind}"));
        assert_eq!(copied, expected, "lint table {kind} differs from the root");
    }
    assert_eq!(
        table(&manifest, "lints"),
        vec!["workspace = true".to_string()]
    );
    let lock = read(&package_dir().join("Cargo.lock"));
    assert!(
        lock.contains("name = \"pyo3\"\nversion = \"0.30.1\""),
        "python/pyo3/Cargo.lock does not lock pyo3 0.30.1"
    );
}

/// native module imports.
#[test]
fn native_module_imports() {
    let (ok, out) = run_python(
        "import",
        "assert n.__name__ == 'pyrmathhelmholtz._native_pyo3', n.__name__\nprint('imported')\n",
    );
    assert!(ok && out.contains("imported"), "{out}");
}

/// error classes match the ctypes layer: name, bases, fields and status number.
#[test]
fn error_classes_match_the_ctypes_layer() {
    let body = "\
assert [k.__name__ for k in n.ERRORS] == [k.__name__ for k in c.ERRORS]
assert len(c.ERRORS) == 7
d = types.SimpleNamespace(field=b'tau', reason=b'r', set=31, expected=1, found=2, index=3, expected_value=1.5, found_value=2.5)
for status, (ours, theirs) in enumerate(zip(n.ERRORS, c.ERRORS)):
    assert getattr(n, theirs.__name__) is ours, theirs.__name__
    assert ours.__module__ == 'pyrmathhelmholtz._native_pyo3'
    assert [b.__name__ for b in ours.__bases__] == [b.__name__ for b in theirs.__bases__], ours
    assert [b.__name__ for b in ours.__mro__] == [b.__name__ for b in theirs.__mro__], ours
    assert ours.__annotations__ == theirs.__annotations__, ours
    assert ours.__doc__ == theirs.__doc__, ours
    for code in (status, status + 512):
        a, b = ours(code, d), theirs(code, d)
        assert vars(a) == vars(b), (vars(a), vars(b))
        assert str(a) == str(b) and a.args == b.args
    e = ours(status, types.SimpleNamespace(field=b'', reason=b'', set=0))
    assert not hasattr(e, 'expected') and e.kind == status
print('classes match')
";
    let (ok, out) = run_python("classes", body);
    assert!(ok && out.contains("classes match"), "{out}");
}

/// status maps to the same class, including unknown status values; core errors raise the
/// class of their C status.
#[test]
fn status_maps_to_the_same_class() {
    let body = "\
d = types.SimpleNamespace(field=b'tau', reason=b'r', set=0)
assert n.check_status(0) is None and c.check(0, d) is None
for code in (1, 2, 3, 4, 5, 6, 7, 99, 255, 256, 257, 513, 770, 1028, 1285, -1, -256, 2**31 - 1):
    try:
        c.check(code, d)
    except c.HelmholtzError as error:
        theirs = error
    try:
        n.check_status(code, 'tau', 'r')
    except n.HelmholtzError as error:
        ours = error
    assert type(ours).__name__ == type(theirs).__name__, (code, ours, theirs)
    assert type(ours) is n.ERRORS[c.ERRORS.index(type(theirs))]
    assert vars(ours) == vars(theirs), code
expected = {'invalid_input': (769, 'InvalidInputError', 2), 'no_value': (2, 'NoValueError', None), 'no_convergence': (3, 'NoConvergenceError', None)}
for kind, (status, name, position) in expected.items():
    try:
        n.raise_core_error(kind)
    except n.HelmholtzError as error:
        assert (error.status, type(error).__name__, error.position) == (status, name, position), (kind, vars(error))
        assert error.kind_name == kind
        try:
            c.check(status, d)
        except c.HelmholtzError as other:
            assert type(other).__name__ == name
    else:
        raise AssertionError(kind)
try:
    n.raise_core_error('other')
except RuntimeError:
    pass
print('status maps')
";
    let (ok, out) = run_python("status", body);
    assert!(ok && out.contains("status maps"), "{out}");
}
