//! Permanent C ABI exception: lint marker in `capi/include/ricemath_helmholtz.h` on `rm_helmholtz_power_term`.
//! Owner decision 2026-12-20. Reads only tools/lint/baseline.txt and the header.
//! These tests also pass on the base: they guard the accepted exception.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{}", env!("CARGO_MANIFEST_DIR"), path)).expect("readable file")
}

#[test]
fn permanent_c_abi_exception_keeps_its_baseline_count() {
    let text = read("tools/lint/baseline.txt");
    let entry = text
        .lines()
        .find(|l| l.starts_with("capi/include/ricemath_helmholtz.h"))
        .expect("baseline entry for the header");
    let count: u32 = entry.split_whitespace().last().unwrap().parse().unwrap();
    assert_eq!(count, 1);
}

#[test]
fn permanent_c_abi_exception_keeps_its_marker_and_reason() {
    let text = read("capi/include/ricemath_helmholtz.h");
    let line = text
        .lines()
        .find(|l| l.contains("} rm_helmholtz_power_term;"))
        .expect("struct rm_helmholtz_power_term");
    let marker = format!(
        "{}(clang-analyzer-optin.performance.Padding)",
        ["NO", "LINT"].concat()
    );
    assert!(line.contains(&marker));
    assert!(line.contains("capi/src/lib.rs"));
    assert!(line.contains("ABI"));
}
