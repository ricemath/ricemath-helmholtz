//! Given the Ada package file and the Go module file, when the check runs,
//! then the author, maintainer and module names are the fixed final ones.
//! The folders are read at run time; when a folder is absent (unpacked crate) the test prints a message and passes.

use std::fs;
use std::path::Path;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn ada_alire_fields_are_final() {
    let ada = root().join("ada");
    if !ada.is_dir() {
        println!("ada/ folder not present; skipping ada_alire_fields_are_final");
        return;
    }
    let text = fs::read_to_string(ada.join("alire.toml")).expect("ada/alire.toml must exist");
    assert!(
        text.lines()
            .any(|l| l.trim() == r#"authors = ["Kevin J. Rice"]"#),
        "ada/alire.toml must have authors = [\"Kevin J. Rice\"]"
    );
    assert!(
        text.lines()
            .any(|l| l.trim() == r#"maintainers = ["Kevin J. Rice <info@ricemath.com>"]"#),
        "ada/alire.toml must have maintainers = [\"Kevin J. Rice <info@ricemath.com>\"]"
    );
}

#[test]
fn go_module_name_is_final() {
    let go = root().join("go");
    if !go.is_dir() {
        println!("go/ folder not present; skipping go_module_name_is_final");
        return;
    }
    let text = fs::read_to_string(go.join("go.mod")).expect("go/go.mod must exist");
    assert!(
        text.lines()
            .any(|l| l.trim() == "module ricemath.com/helmholtz"),
        "go/go.mod must declare module ricemath.com/helmholtz"
    );
}
