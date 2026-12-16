//! Checks the narrow-column layout of README.md: input lists and split signatures.

const README: &str = include_str!("../README.md");

#[test]
fn no_input_table_header_is_left() {
    // Given README.md, when searched for the input table header, then there is none.
    assert!(!README.contains("| Name | Type | Unit | Meaning | Limits |"));
}

#[test]
fn inputs_are_nested_list_items() {
    // Given each Inputs label, when the line after its blank line is read, then it is a list item.
    let lines: Vec<&str> = README.lines().collect();
    let mut labels = 0;
    for (i, line) in lines.iter().enumerate() {
        if line.trim() == "- **Inputs:**" {
            labels += 1;
            let first = lines[i + 2].trim_start();
            assert!(!first.starts_with('|'), "line {} is still a table", i + 3);
        }
    }
    assert!(labels > 0);
    assert!(README.contains("(`T`, no unit): "));
}

#[test]
fn long_signatures_have_one_parameter_per_line() {
    // Given a one-line pub fn signature in the README, when read, then it is at most 72 characters.
    for (n, line) in README.lines().enumerate() {
        let t = line.trim();
        let one_line = t.starts_with("pub fn ") && t.contains(')');
        if one_line {
            assert!(t.len() <= 72, "line {} is a long one-line signature", n + 1);
        }
    }
}

#[test]
fn no_table_has_four_or_more_columns() {
    // Given README.md, when every table row is read, then no table has four or more columns.
    let mut rows = 0;
    for (n, line) in README.lines().enumerate() {
        let row = line.trim();
        if row.starts_with('|') {
            rows += 1;
            let pipes = row.replace("\\|", "").matches('|').count();
            assert!(pipes <= 4, "line {} has four or more columns", n + 1);
        }
    }
    assert!(rows > 0, "no table row found");
}
