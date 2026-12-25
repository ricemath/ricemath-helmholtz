//! Checks of the pages about numbers with an uncertainty.

const GUIDE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");
const README: &str = include_str!("../README.md");
const FUNCTIONS: &str = include_str!("../docs/pages/functions.md");
const SCOPE: &str = include_str!("../docs/uncertainty-scope.md");

#[test]
fn plain_call_comes_first_and_nothing_changes() {
    // Given README and the guide, when a reader looks for the plain call, then it comes first.
    let quick = README.find("## Quick start").unwrap_or(usize::MAX);
    let later = README.find("## Numbers with an uncertainty").unwrap_or(0);
    assert!(
        quick < later,
        "the uncertain section must come after the quick start"
    );
    let before = README
        .get(..README.find("## Functions").unwrap_or(0))
        .unwrap_or_default();
    assert!(!before.contains("Measured") && !before.contains("std_dev"));
    let second = GUIDE.split("\n## ").nth(2).unwrap_or_default();
    assert!(
        second.starts_with("Without uncertainty nothing changes"),
        "{second}"
    );
    assert!(second.contains("nothing is different for you"));
    let section = README.get(later..).unwrap_or_default();
    let lines = section
        .split("\n## ")
        .next()
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.is_empty())
        .count();
    assert!(
        (5..=10).contains(&lines),
        "README section has {lines} lines"
    );
    assert!(section.contains("docs/guide/numbers-with-an-uncertainty.md"));
}

#[test]
fn guide_is_linked_and_has_the_required_topics() {
    // Given the guide, when read, then each required topic has a section and the index links it.
    for topic in [
        "## Warnings",
        "## An output that is unavailable",
        "## Correlated inputs",
        "## The method is first order",
    ] {
        assert!(GUIDE.contains(topic), "missing {topic}");
    }
    assert!(GUIDE.contains("JavaScript, Perl and MATLAB the inputs count as independent"));
    assert!(GUIDE.contains("The larger of the two possible `std_dev` is given"));
    assert!(include_str!("../docs/guide/index.md").contains("(numbers-with-an-uncertainty.md)"));
    assert!(FUNCTIONS.contains("numbers-with-an-uncertainty.md"));
}

#[test]
fn each_function_in_scope_names_its_uncertain_form_and_limits() {
    // Given the scope table, when functions.md is read, then each in-scope function has a `_u`
    // section that names the warning, and each out-of-scope function is listed as plain only.
    let mut seen = 0;
    for row in SCOPE.lines().filter(|l| l.contains("| in scope |")) {
        let name = row.split('`').nth(1).unwrap_or_default();
        seen += 1;
        let head = format!("\n### {name}_u\n");
        let at = FUNCTIONS.find(&head);
        assert!(at.is_some(), "no uncertain section for {name}");
        let body = FUNCTIONS
            .get(at.unwrap_or(0) + head.len()..)
            .unwrap_or_default();
        let body = body.split("\n### ").next().unwrap_or_default();
        assert!(body.contains("near_limit"), "{name}: no warning text");
        assert!(
            body.contains("jump") || body.contains("corner"),
            "{name}: no corner or jump text"
        );
    }
    assert!(seen >= 10, "too few in-scope rows: {seen}");
    assert!(FUNCTIONS.contains("take plain numbers only"));
}
