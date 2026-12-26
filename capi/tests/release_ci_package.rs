//! Given release-ci.yml, when its three jobs are read, then each tests the unpacked crate package.
//! No network or YAML dependency. The file is a repository test: it is not run on the platforms.

use std::{fs, path::PathBuf};

fn read_repo(path: &str) -> String {
    let full = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(path);
    // An unreadable file gives an empty text, and each assert then fails.
    fs::read_to_string(&full).unwrap_or_default()
}

/// The text of one job: from its `  name:` line to the next job or the end of the file.
fn job<'a>(workflow: &'a str, name: &str) -> &'a str {
    let head = format!("\n  {name}:\n");
    // A missing job gives an empty text, and each assert then fails.
    let Some(start) = workflow.find(&head).map(|at| at + 1) else {
        return "";
    };
    let rest = &workflow[start..];
    let end = rest[head.len()..].find("\n  ").map_or(rest.len(), |_| {
        rest[1..]
            .lines()
            .scan(1, |at, line| {
                let here = *at;
                *at += line.len() + 1;
                Some((here, line))
            })
            .find(|(_, l)| l.starts_with("  ") && !l.starts_with("   ") && l.ends_with(':'))
            .map_or(rest.len(), |(at, _)| at)
    });
    &rest[..end]
}

fn workflows() -> Vec<(&'static str, String)> {
    [
        "docs/sources/ci-template/release-ci.yml",
        ".github/workflows/release-ci.yml",
    ]
    .into_iter()
    .map(|p| (p, read_repo(p)))
    .collect()
}

#[test]
fn each_job_tests_the_unpacked_package() {
    for (path, text) in workflows() {
        for name in ["native", "musl", "emulated"] {
            let body = job(&text, name);
            assert!(
                body.contains("cargo package --no-verify --allow-dirty --locked"),
                "{path} {name}: package"
            );
            assert!(body.contains("tar -xzf"), "{path} {name}: unpack");
            assert!(body.contains("unpacked"), "{path} {name}: unpacked folder");
            assert!(
                body.contains("$LIB_CRATE"),
                "{path} {name}: crate name from env"
            );
        }
    }
}

#[test]
fn native_and_musl_check_for_exactly_one_crate_file() {
    for (path, text) in workflows() {
        for name in ["native", "musl"] {
            assert!(
                job(&text, name).contains("expected exactly one .crate file"),
                "{path} {name}"
            );
        }
        assert!(
            job(&text, "emulated").contains("expected exactly one .crate file"),
            "{path} emulated"
        );
    }
}

#[test]
fn windows_path_goes_through_cygpath_and_jobs_use_their_test_command() {
    for (path, text) in workflows() {
        let native = job(&text, "native");
        assert!(native.contains("cygpath -u"), "{path}: cygpath");
        assert!(
            native.contains(
                "CARGO_TARGET_DIR=\"$GITHUB_WORKSPACE/target/package-test\" cargo test --release"
            ),
            "{path}"
        );
        assert!(
            job(&text, "musl").contains("cargo test --release)"),
            "{path}: musl test"
        );
        assert!(
            job(&text, "emulated").contains("cross test --release --target ${{ matrix.target }}"),
            "{path}"
        );
    }
}

#[test]
fn cross_config_has_a_table_for_each_target_and_the_native_runner_for_two() {
    let cross = read_repo(".github/cross.toml");
    let text = read_repo(".github/workflows/release-ci.yml");
    assert!(
        job(&text, "emulated").contains("CROSS_CONFIG: ${{ github.workspace }}/.github/cross.toml")
    );
    for target in [
        "i686-unknown-linux-gnu",
        "armv7-unknown-linux-gnueabihf",
        "s390x-unknown-linux-gnu",
        "riscv64gc-unknown-linux-gnu",
        "powerpc64le-unknown-linux-gnu",
    ] {
        assert!(
            text.contains(&format!("- {target}\n")),
            "{target} in the matrix"
        );
        let marker = format!("[target.{target}]");
        assert!(cross.contains(&marker), "{target} table");
        let table = cross.split(&marker).nth(1).unwrap_or("");
        let table = table.split("[target.").next().unwrap_or("");
        let native = table.contains("runner = \"native\"");
        assert_eq!(
            native,
            target.starts_with("s390x") || target.starts_with("powerpc64le"),
            "{target}"
        );
    }
}
