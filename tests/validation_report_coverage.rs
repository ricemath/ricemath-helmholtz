//! Given the documented functions, when the validation report is read, then each function has
//! entries in the report or a stated reason in `NOT_IN_REPORT`.

use std::collections::BTreeSet;

const REPORT: &str = include_str!("../docs/validation-report.json");
const FUNCTIONS_PAGE: &str = include_str!("../docs/pages/functions.md");

/// Documented names with no reference rows, each with the reason. A name here must not be
/// in the report. No entry has an open fault: every new entry stayed inside its tolerance.
const NOT_IN_REPORT: [(&str, &str); 5] = [
    (
        "ancillary_liquid_density_batch",
        "batch form: checked only against the plain function, no reference rows",
    ),
    (
        "surface_tension_batch",
        "batch form: checked only against the plain function, no reference rows",
    ),
    (
        "batch_kernel",
        "helper of the batch forms: checked by properties, no reference rows",
    ),
    (
        "check_correlation",
        "uncertainty helper: checked by properties, no reference rows",
    ),
    (
        "propagate",
        "uncertainty helper: checked by properties, no reference rows",
    ),
];

/// A section of a type method (`Type::name`) or of an uncertainty wrapper of a plain function
/// is not a function with its own reference rows: the wrapper has the value of the plain call.
fn is_family_member(name: &str) -> bool {
    name.contains("::")
        || ["_u", "_u_f32", "_propagate"]
            .iter()
            .any(|suffix| name.ends_with(suffix))
}

fn documented(page: &str) -> BTreeSet<&str> {
    page.lines()
        .filter_map(|line| line.strip_prefix("### "))
        .map(str::trim)
        .filter(|name| !is_family_member(name))
        .collect()
}

fn reported(report: &str) -> BTreeSet<&str> {
    report
        .split("\"function\":\"")
        .skip(1)
        .filter_map(|part| part.split('"').next())
        .collect()
}

/// Problems found: a documented function in neither place, or a name in both.
fn problems(page: &str, report: &str, not_in_report: &[(&str, &str)]) -> Vec<String> {
    let (docs, rows) = (documented(page), reported(report));
    let mut found = Vec::new();
    for name in &docs {
        let listed = not_in_report.iter().find(|(n, _)| n == name);
        match (rows.contains(name), listed) {
            (false, None) => found.push(format!("{name}: not in the report, not in NOT_IN_REPORT")),
            (true, Some(_)) => found.push(format!("{name}: in the report and in NOT_IN_REPORT")),
            (false, Some((_, reason))) if reason.trim().is_empty() => {
                found.push(format!("{name}: no reason"));
            }
            _ => {}
        }
    }
    for (name, _) in not_in_report {
        if !docs.contains(name) {
            found.push(format!("{name}: in NOT_IN_REPORT but has no section"));
        }
    }
    found
}

/// Given the committed page and report, when compared, then no function is missing.
#[test]
fn every_documented_function_is_in_the_report_or_listed() {
    assert_eq!(
        problems(FUNCTIONS_PAGE, REPORT, &NOT_IN_REPORT),
        Vec::<String>::new()
    );
}

/// Given a documented function that is not in the report, when checked, then it is an error.
#[test]
fn a_documented_function_with_no_entry_and_no_reason_fails() {
    let page = format!("{FUNCTIONS_PAGE}\n### made_up_function\n");
    let found = problems(&page, REPORT, &NOT_IN_REPORT);
    assert_eq!(
        found,
        ["made_up_function: not in the report, not in NOT_IN_REPORT"]
    );
    let blank = problems(&page, REPORT, &[("made_up_function", " ")]);
    assert!(blank.iter().any(|p| p.contains("no reason")));
}

/// Given a name in the list that is in the report too, when checked, then it is an error.
#[test]
fn a_listed_name_that_is_in_the_report_fails() {
    let mut list = NOT_IN_REPORT.to_vec();
    list.push(("alpha0", "wrong"));
    assert_eq!(
        problems(FUNCTIONS_PAGE, REPORT, &list),
        ["alpha0: in the report and in NOT_IN_REPORT"]
    );
}

/// Given the report, when read, then each function has one f64 and one f32 line.
#[test]
fn each_reported_function_has_both_types() {
    for name in reported(REPORT) {
        for kind in ["f64", "f32"] {
            let key = format!("{{\"function\":\"{name}\",\"type\":\"{kind}\",");
            assert_eq!(REPORT.matches(&key).count(), 1, "{name} {kind}");
        }
    }
}

/// Given the pages that state a number of functions, when read, then the number is true.
#[test]
fn pages_give_the_true_number_of_functions() {
    let count = reported(REPORT).len();
    let pages = [
        ("README.md", include_str!("../README.md")),
        ("docs/perl.md", include_str!("../docs/perl.md")),
        ("python/README.md", include_str!("../python/README.md")),
        ("go/README.md", include_str!("../go/README.md")),
    ];
    for (name, text) in pages {
        let claims: Vec<&str> = text
            .lines()
            .filter(|l| {
                (l.contains("validation-report") && l.contains(" covers "))
                    || l.contains("report covers ")
                    || l.starts_with("It covers ")
            })
            .collect();
        assert!(!claims.is_empty(), "{name}: no sentence about the report");
        for line in claims {
            assert!(
                line.contains(&format!("covers {count} functions")),
                "{name}: {line}"
            );
        }
    }
}
