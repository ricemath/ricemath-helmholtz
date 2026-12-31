//! Behavior of the language lint entry point in an isolated repository.
#![cfg(unix)]

use std::fs;
use std::io::Write as _;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn script() -> Option<PathBuf> {
    let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools");
    if !tools.is_dir() {
        let _ = writeln!(
            std::io::stderr(),
            "SKIP: tools/ is absent from the crate package"
        );
        return None;
    }
    let path = tools.join("lint.sh");
    assert!(path.is_file(), "tools/lint.sh is missing");
    Some(path)
}

fn run(root: &Path, program: &str, args: &[&str]) -> Output {
    Command::new(program)
        .args(args)
        .current_dir(root)
        .env("HOME", root.join("home"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .unwrap()
}

fn repository(name: &str, script: &Path) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("language-lint")
        .join(std::process::id().to_string())
        .join(name);
    for folder in ["tools", "wasm", "capi", "bin", "home"] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    fs::copy(script, root.join("tools/lint.sh")).unwrap();
    fs::write(root.join("wasm/seed.js"), "// seed\n").unwrap();
    fs::write(root.join("capi/seed.c"), "// seed\n").unwrap();
    for args in [
        vec!["init", "-q"],
        vec!["add", "."],
        vec![
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "seed",
        ],
        vec!["update-ref", "refs/remotes/origin/main", "HEAD"],
    ] {
        let output = run(&root, "git", &args);
        assert!(output.status.success(), "{output:?}");
    }
    for tool in [
        "dirname", "mktemp", "git", "cut", "sort", "grep", "cat", "touch", "tr", "rm", "find",
    ] {
        let path = ["/usr/bin", "/bin"]
            .into_iter()
            .map(|folder| Path::new(folder).join(tool))
            .find(|path| path.is_file())
            .unwrap();
        std::os::unix::fs::symlink(path, root.join("bin").join(tool)).unwrap();
    }
    root
}

fn lint(root: &Path, args: &[&str]) -> Output {
    Command::new("/bin/sh")
        .arg("tools/lint.sh")
        .args(args)
        .current_dir(root)
        .env("PATH", root.join("bin"))
        .env("HOME", root.join("home"))
        .output()
        .unwrap()
}

#[test]
fn clean_branch_selects_nothing_and_untracked_file_selects_only_its_language() {
    let Some(script) = script() else { return };
    let root = repository("selection", &script);
    let clean = lint(&root, &[]);
    assert!(clean.status.success(), "{clean:?}");
    assert!(clean.stdout.is_empty(), "{clean:?}");
    fs::write(root.join("wasm/new.js"), "// untracked\n").unwrap();
    fs::write(root.join("bin/node"), "#!/bin/sh\ntouch checked-node\n").unwrap();
    fs::set_permissions(root.join("bin/node"), fs::Permissions::from_mode(0o755)).unwrap();
    let output = lint(&root, &[]);
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(root.join("checked-node").is_file(), "{output:?}");
    assert!(text.contains("lint: wasm is done"), "{output:?}");
    assert!(!text.contains("lint: capi"), "{output:?}");
}

#[test]
fn finding_exits_one_and_names_the_language() {
    let Some(script) = script() else { return };
    let root = repository("finding", &script);
    fs::write(
        root.join("bin/node"),
        "#!/bin/sh\necho bad-syntax\nexit 7\n",
    )
    .unwrap();
    fs::set_permissions(root.join("bin/node"), fs::Permissions::from_mode(0o755)).unwrap();
    let output = lint(&root, &["wasm"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("lint: wasm has findings"), "{output:?}");
    assert!(text.contains("bad-syntax"), "{output:?}");
}

#[test]
fn missing_required_tool_fails() {
    let Some(script) = script() else { return };
    let root = repository("missing", &script);
    let output = lint(&root, &["wasm"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("lint: wasm has findings"),
        "{output:?}"
    );
}

#[test]
fn committed_change_selects_only_its_language() {
    let Some(script) = script() else { return };
    let root = repository("committed", &script);
    fs::write(root.join("wasm/seed.js"), "// changed\n").unwrap();
    for args in [
        vec!["add", "wasm/seed.js"],
        vec![
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "change",
        ],
    ] {
        let output = run(&root, "git", &args);
        assert!(output.status.success(), "{output:?}");
    }
    fs::write(root.join("bin/node"), "#!/bin/sh\nexit 0\n").unwrap();
    fs::set_permissions(root.join("bin/node"), fs::Permissions::from_mode(0o755)).unwrap();
    let output = lint(&root, &[]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "lint: wasm is done\n"
    );
}

#[test]
fn early_check_failure_is_not_hidden_by_a_later_success() {
    let Some(script) = script() else { return };
    let root = repository("early-failure", &script);
    fs::create_dir_all(root.join("tools/lint")).unwrap();
    fs::write(root.join("tools/lint/tsconfig.lint.json"), "{}\n").unwrap();
    fs::write(root.join("bin/node"), "#!/bin/sh\nexit 0\n").unwrap();
    fs::write(root.join("bin/tsc"), "#!/bin/sh\necho type-error\nexit 2\n").unwrap();
    for tool in ["node", "tsc"] {
        fs::set_permissions(
            root.join("bin").join(tool),
            fs::Permissions::from_mode(0o755),
        )
        .unwrap();
    }
    let output = lint(&root, &["wasm"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("type-error"),
        "{output:?}"
    );
}

#[test]
fn all_languages_preserves_a_failure_while_another_check_succeeds() {
    let Some(script) = script() else { return };
    let root = repository("parallel-failure", &script);
    for (tool, body) in [
        ("node", "#!/bin/sh\nexit 0\n"),
        ("gcc", "#!/bin/sh\necho compiler-finding\nexit 9\n"),
    ] {
        fs::write(root.join("bin").join(tool), body).unwrap();
        fs::set_permissions(
            root.join("bin").join(tool),
            fs::Permissions::from_mode(0o755),
        )
        .unwrap();
    }
    let output = lint(&root, &["--all"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("compiler-finding"), "{output:?}");
    assert!(text.contains("lint: capi has findings"), "{output:?}");
    assert!(text.contains("lint: wasm is done"), "{output:?}");
}

#[test]
fn gate_retains_excel_eslint_config_check() {
    let Some(script) = script() else { return };
    let root = script.parent().unwrap().parent().unwrap();
    assert!(root.join("excel/eslint.config.mjs").is_file());
    let gate = fs::read_to_string(root.join("tools/gate.sh")).unwrap();
    // Given the Excel config, when the gate runs, then its ESLint check remains explicit.
    assert!(gate.lines().any(|line| {
        line == "eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests"
    }));
}
