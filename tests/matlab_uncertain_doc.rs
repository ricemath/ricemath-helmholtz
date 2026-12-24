//! MATLAB measured-input coverage: every in-scope function of `docs/uncertainty-scope.md` is in the
//! generated MEX table with a measured call, and `docs/matlab.md` shows plain use before the
//! uncertainty section.

use std::fs;

fn in_scope() -> Vec<String> {
    fs::read_to_string("docs/uncertainty-scope.md")
        .expect("scope page")
        .lines()
        .filter(|l| l.contains("| in scope |"))
        .filter_map(|l| l.split('`').nth(1).map(str::to_owned))
        .collect()
}

#[test]
fn every_in_scope_function_has_a_measured_mex_call() {
    let table =
        fs::read_to_string("matlab/generated/ricemath_helmholtz_mex_table.h").expect("table");
    let calls =
        fs::read_to_string("matlab/generated/ricemath_helmholtz_mex_calls.h").expect("calls");
    let names = in_scope();
    assert!(names.len() >= 14, "scope list too short: {names:?}");
    for name in names {
        assert!(
            table.contains(&format!("\"{name}\"")),
            "{name} missing from MEX table"
        );
        assert!(calls.contains("measured_arg"), "no measured path");
        assert!(
            calls.contains(&format!("rm_helmholtz_{name}")),
            "{name} has no generated call"
        );
    }
}

#[test]
fn matlab_page_shows_plain_use_before_measured_inputs() {
    let page = fs::read_to_string("docs/matlab.md").expect("page");
    let quick = page.find("## Quick start").expect("quick start");
    let measured = page.find("## Measured inputs").expect("measured section");
    assert!(quick < measured);
    let plain_part = &page[quick..measured];
    assert!(!plain_part.to_lowercase().contains("uncertain"));
    let section = &page[measured..];
    for needle in [
        "The plain calls do not change",
        "independent",
        "gradient",
        "ricemath:helmholtz:near_limit",
        "encoded as a `double` cannot be recognized",
    ] {
        assert!(section.contains(needle), "section lacks: {needle}");
    }
}
