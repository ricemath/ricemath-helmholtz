//! Given/When/Then tests of `tools/bibliography.py --check` on a small sample tree.
//!
//! Each test builds a sample under the target directory (one module `m` with two public functions),
//! writes its generated files with `--write`, changes one thing, and runs `--check`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SRC: &str = "/// Doubles.\npub fn alpha(x: f64) -> f64 {\n    x + x\n}\n\n/// Halves.\npub fn beta(x: f64) -> f64 {\n    x / 2.0\n}\n";
const WORKS: &str = "[brent1973]\nkind = \"paper\"\nauthors = [\"Brent, R.\"]\ntitle = \"Algorithms for Minimization Without Derivatives\"\nyear = 1973\nchecked = \"no\"\n\n[wagner2002]\nkind = \"paper\"\nauthors = [\"Wagner, W.\", \"Pruss, A.\"]\ntitle = \"A sample title\"\nyear = 2002\nchecked = \"no\"\n";
const METHODS: &str = "# Methods of m\n\n## alpha\n\nDoubles x.\n\n## beta\n\nHalves x.\n";
const GOOD: &str = "modules = [\"m\"]\n\n[\"alpha\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#alpha\"\n\n[\"beta\"]\nkind = \"derived\"\nmethod = \"docs/methods/m.md#beta\"\n";

fn tool() -> Option<PathBuf> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py");
    path.exists().then_some(path)
}

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn run(root: &Path, flag: &str) -> (bool, String) {
    let out = Command::new("python3")
        .arg("-I")
        .arg(tool().unwrap())
        .arg(flag)
        .arg("--root")
        .arg(root)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// A good sample with its generated files written.
fn sample(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("bib-{name}"));
    let _ = fs::remove_dir_all(&root);
    put(&root, "src/m.rs", SRC);
    put(&root, "docs/bibliography/works.toml", WORKS);
    put(&root, "docs/bibliography/functions.toml", GOOD);
    put(&root, "docs/bibliography/first-gaps.txt", "");
    put(&root, "docs/missing-citations.txt", "");
    put(&root, "docs/methods/m.md", METHODS);
    let (ok, err) = run(&root, "--write");
    assert!(ok, "write failed: {err}");
    root
}

fn fails_with(root: &Path, words: &[&str]) {
    let (ok, err) = run(root, "--check");
    assert!(!ok, "the check passed but must fail: {err}");
    for word in words {
        assert!(err.contains(word), "stderr lacks {word:?}: {err}");
    }
}

#[test]
fn good_sample_passes() {
    if tool().is_none() {
        return;
    }
    let root = sample("good");
    let (ok, err) = run(&root, "--check");
    assert!(ok, "{err}");
    let source = fs::read_to_string(root.join("src/m.rs")).unwrap();
    assert!(
        source.contains("/// # References"),
        "the rustdoc has no References part"
    );
}

#[test]
fn new_public_function_without_entry_fails_and_names_it() {
    if tool().is_none() {
        return;
    }
    let root = sample("noentry");
    let mut source = fs::read_to_string(root.join("src/m.rs")).unwrap();
    source.push_str("\npub fn gamma(x: f64) -> f64 {\n    x\n}\n");
    put(&root, "src/m.rs", &source);
    fails_with(&root, &["gamma", "no entry"]);
}

#[test]
fn incomplete_function_must_be_in_the_gap_list_and_in_first_gaps() {
    if tool().is_none() {
        return;
    }
    let root = sample("gap");
    let bad = GOOD.replace(
        "kind = \"derived\"\nmethod = \"docs/methods/m.md#beta\"",
        "kind = \"published\"\nmethod = \"docs/methods/m.md#beta\"\nrefs = [{ work = \"brent1973\", locator = \"missing\", read = \"none\", role = \"formula\" }]",
    );
    put(&root, "docs/bibliography/functions.toml", &bad);
    fails_with(&root, &["beta", "missing-citations.txt"]);
    put(
        &root,
        "docs/missing-citations.txt",
        "beta\tonly a work that nobody read\n",
    );
    fails_with(&root, &["beta", "first-gaps.txt"]);
}

#[test]
fn complete_function_in_the_gap_list_fails() {
    if tool().is_none() {
        return;
    }
    let root = sample("complete");
    put(&root, "docs/missing-citations.txt", "alpha\tno reason\n");
    put(&root, "docs/bibliography/first-gaps.txt", "alpha\n");
    fails_with(&root, &["alpha", "complete"]);
}

#[test]
fn name_that_is_not_in_src_fails() {
    if tool().is_none() {
        return;
    }
    let root = sample("ghost");
    let bad = format!(
        "{GOOD}\n[\"ghost\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#alpha\"\n"
    );
    put(&root, "docs/bibliography/functions.toml", &bad);
    fails_with(&root, &["ghost", "no such public function"]);
}

#[test]
fn ref_with_unknown_work_missing_via_or_missing_locator_fails() {
    if tool().is_none() {
        return;
    }
    let root = sample("refs");
    let head = "modules = [\"m\"]\n\n[\"alpha\"]\nkind = \"derived\"\nmethod = \"docs/methods/m.md#alpha\"\n\n[\"beta\"]\nkind = \"published\"\nmethod = \"docs/methods/m.md#beta\"\n";
    let cases = [
        (
            "refs = [{ work = \"nobody1999\", locator = \"p. 1\", read = \"direct\", role = \"formula\" }]",
            "nobody1999",
        ),
        (
            "refs = [{ work = \"brent1973\", locator = \"p. 1\", read = \"via\", role = \"formula\" }]",
            "via",
        ),
        (
            "refs = [{ work = \"brent1973\", locator = \"missing\", read = \"direct\", role = \"formula\" }]",
            "locator",
        ),
    ];
    for (refs, word) in cases {
        put(
            &root,
            "docs/bibliography/functions.toml",
            &format!("{head}{refs}\n"),
        );
        fails_with(&root, &["beta", word]);
    }
}

#[test]
fn missing_heading_fails() {
    if tool().is_none() {
        return;
    }
    let root = sample("heading");
    put(
        &root,
        "docs/methods/m.md",
        "# Methods of m\n\n## alpha\n\nDoubles x.\n",
    );
    fails_with(&root, &["beta", "heading"]);
}

#[test]
fn check_writes_the_files_that_no_task_commits() {
    if tool().is_none() {
        return;
    }
    let root = sample("differs");
    put(&root, "docs/bibliography/works.bib", "edited by hand\n");
    let (ok, err) = run(&root, "--check");
    assert!(ok, "{err}");
    let text = fs::read_to_string(root.join("docs/bibliography/works.bib")).unwrap();
    assert!(!text.contains("edited by hand"));
    assert!(root.join("docs/pages/bibliography.md").is_file());
}

#[test]
fn good_via_ref_with_locator_is_complete() {
    if tool().is_none() {
        return;
    }
    let root = sample("via");
    let text = "modules = [\"m\"]\n\n[\"alpha\"]\nkind = \"derived\"\nmethod = \"docs/methods/m.md#alpha\"\n\n[\"beta\"]\nkind = \"published\"\nmethod = \"docs/methods/m.md#beta\"\nrefs = [{ work = \"wagner2002\", locator = \"eq. 3\", read = \"via\", via = \"brent1973\", role = \"formula\" }]\n";
    put(&root, "docs/bibliography/functions.toml", text);
    let (ok, err) = run(&root, "--write");
    assert!(ok, "{err}");
    let (ok, err) = run(&root, "--check");
    assert!(ok, "{err}");
}
