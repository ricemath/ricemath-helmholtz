//! Checks that README.md, the crates.io page, is written for Rust users.

const README: &str = include_str!("../README.md");

/// Byte position of a heading line, or `None` when the line is absent.
fn heading(text: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == text {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

#[test]
fn first_line_is_the_crate_name() {
    // Given the README, when its first line is read, then it is the crate name only.
    assert_eq!(README.lines().next(), Some("# ricemath-helmholtz"));
}

#[test]
fn introduction_describes_the_crate_before_install() {
    // Given the README, when the text after the title is read, then it is a description, not a heading.
    let intro = README.lines().skip(1).find(|line| !line.trim().is_empty());
    let intro = intro.unwrap_or_default();
    assert!(!intro.starts_with('#'), "no introduction: {intro}");
    assert!(intro.contains("calculates"), "introduction: {intro}");
}

#[test]
fn main_headings_are_in_order() {
    // Given the README, when the headings are found, then Install, Example and Citations come in this order.
    let install = heading("## Install");
    let example = heading("## Example");
    let citations = heading("## Citations and licence");
    assert!(install.is_some() && example.is_some() && citations.is_some());
    assert!(install < example && example < citations);
    let add = README.find("cargo add ricemath-helmholtz");
    assert!(add.is_some(), "missing cargo add line");
    assert!(
        add > install && add < example,
        "cargo add is not under Install"
    );
}

#[test]
fn no_repository_work_text() {
    // Given the README, when it is searched, then it has no text about repository work or publish state.
    for word in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(word), "README contains {word:?}");
    }
}

#[test]
fn other_languages_follow_the_example() {
    // Given the README, when Other languages exists, then it comes after Example and lists each language.
    let Some(other) = heading("## Other languages") else {
        return;
    };
    assert!(heading("## Example") < Some(other));
    let mut last = other;
    for (title, document) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ] {
        let at = heading(title).unwrap_or_default();
        assert!(at > last, "{title} is missing or out of order");
        let body = README.get(at..).unwrap_or_default();
        let body = body.split("\n#").next().unwrap_or_default();
        let status = body.contains("Status: complete, not yet published.")
            || body.contains("Status: partial.");
        assert!(status, "{title} has no status");
        assert!(
            body.contains(&format!("]({document})")),
            "{title} has no link"
        );
        last = at;
    }
}
