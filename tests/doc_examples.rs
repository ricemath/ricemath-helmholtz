//! Executable README examples and checks of the documentation acceptance criteria.

#[test]
fn readme_sections_and_root_function_index() {
    // Given the public root API, when reading the README, then every function has an index row.
    let readme = include_str!("../README.md");
    let headings = [
        "## What you can compute",
        "## Install and compute a state",
        "## Function index",
        "## Errors and input rules",
        "## Accuracy and validation",
        "## Citations and licence",
    ];
    let mut remaining = readme;
    for heading in headings {
        let (_, rest) = remaining.split_once(heading).unwrap_or_default();
        assert!(!rest.is_empty(), "missing or misplaced heading: {heading}");
        remaining = rest;
    }
    let root = include_str!("../src/lib.rs");
    for export in root.split("\npub use ").skip(1) {
        let statement = export.split(';').next().unwrap_or_default();
        let (_, names) = statement.split_once("::").unwrap_or_default();
        for name in names.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
            if name.starts_with(char::is_lowercase) {
                assert!(readme.contains(&format!("| `{name}` |")), "missing {name}");
            }
        }
    }
}

#[test]
fn package_metadata_is_search_ready() -> Result<(), Box<dyn std::error::Error>> {
    // Given package and repository metadata, when inspected, then search fields meet their limits.
    assert!(env!("CARGO_PKG_DESCRIPTION").len() <= 200);
    let package = include_str!("../Cargo.toml");
    let keywords = package.lines().find(|line| line.starts_with("keywords = ")).unwrap_or_default();
    assert!(keywords.matches('"').count() / 2 <= 5);
    let categories = package.lines().find(|line| line.starts_with("categories = ")).unwrap_or_default();
    assert!(categories.split('"').skip(1).step_by(2)
        .all(|category| matches!(category, "science" | "mathematics" | "no-std")));
    let metadata = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/metadata.toml"))?;
    let description = metadata.lines().next().unwrap_or_default();
    assert!(description.starts_with("description = \""));
    assert!(description.trim_start_matches("description = ").len() <= 352);
    for (field, minimum, maximum) in [("topics", 1, 20), ("search_phrases", 10, 20)] {
        let (_, values) = metadata.split_once(&format!("{field} = [")).unwrap_or_default();
        let values = values.split(']').next().unwrap_or_default();
        let count = values.matches('"').count() / 2;
        assert!((minimum..=maximum).contains(&count), "invalid {field} count");
    }
    Ok(())
}
