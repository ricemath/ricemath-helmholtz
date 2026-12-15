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
fn start_has_languages_line_and_description_before_install() {
    // Given the README, when its start is read, then the Languages line and a description come before Install.
    let languages = README.find("\n**Languages:**");
    let description = README.find("This library helps you work out");
    let install = heading("## Install");
    assert!(languages.is_some() && description.is_some() && install.is_some());
    assert!(languages < description && description < install);
    assert!(README.contains("This Rust crate calculates"));
}

#[test]
fn main_headings_are_in_order() {
    // Given the README, when the headings are found, then they come in the documented order.
    let mut last = 0;
    for title in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let at = heading(title).unwrap_or_default();
        assert!(at > last, "{title} is missing or out of order");
        last = at;
    }
    let install = heading("## Install");
    let quick = heading("## Quick start");
    let add = README.find("cargo add ricemath-helmholtz");
    assert!(add.is_some(), "missing cargo add line");
    assert!(
        add > install && add < quick,
        "cargo add is not under Install"
    );
    assert!(heading("## Other languages").is_none());
}

#[test]
fn release_notes_footer_and_page_marker() {
    // Given the README, when it is searched, then it has dated release notes and the footer.
    assert!(README.contains("### 0.1.2 (crates.io, 2026-12-14)"));
    assert!(README.contains("### 0.1.1 (crates.io, 2026-12-08)"));
    assert!(README.contains("### 0.1.0 (crates.io, 2026-12-08)"));
    assert!(README.contains("CHANGELOG.md"));
    assert!(README.contains("justanyone.com"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice"));
    assert!(README.contains("MIT"));
    assert!(README.contains("Apache"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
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
