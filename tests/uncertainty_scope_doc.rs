//! Each public function of `src/` is in the table of `docs/uncertainty-scope.md`, with "in scope"
//! or "not in scope" and a reason. The page is made by `tools/oracle/gen_uncertainty_scope.py`.

#[path = "plain_api/sigs.rs"]
mod sigs;

use std::collections::BTreeSet;

fn page() -> String {
    std::fs::read_to_string("docs/uncertainty-scope.md").expect("scope page")
}

fn table_rows() -> Vec<Vec<String>> {
    page()
        .lines()
        .skip_while(|l| *l != "## Functions")
        .skip(4)
        .take_while(|l| l.starts_with('|'))
        .map(|l| {
            l.trim_matches('|')
                .split('|')
                .map(|c| c.trim().to_owned())
                .collect()
        })
        .collect()
}

#[test]
fn every_public_function_is_in_the_table() {
    let rows = table_rows();
    let listed: BTreeSet<String> = rows
        .iter()
        .map(|r| r[0].trim_matches('`').to_owned())
        .collect();
    let mut missing = Vec::new();
    for sig in sigs::signatures() {
        let name = sig
            .split("::")
            .nth(1)
            .and_then(|s| s.split('#').next())
            .unwrap_or("")
            .to_owned();
        if !listed.contains(&name) {
            missing.push(name);
        }
    }
    assert!(
        missing.is_empty(),
        "functions missing from docs/uncertainty-scope.md: {missing:?}"
    );
}

#[test]
fn each_row_says_in_scope_or_gives_a_reason() {
    let rows = table_rows();
    assert!(rows.len() >= 30);
    for r in rows {
        assert_eq!(r.len(), 4, "{r:?}");
        assert!(r[1] == "in scope" || r[1] == "not in scope", "{r:?}");
        assert!(r[2].len() > 8, "no reason or limits: {r:?}");
        if r[1] == "in scope" {
            assert!(r[3].len() > 3, "no seam entry: {r:?}");
        }
    }
}

#[test]
fn seam_rows_have_a_result() {
    let doc = page();
    let seams: Vec<&str> = doc
        .lines()
        .skip_while(|l| *l != "## Seams")
        .filter(|l| l.starts_with("| M") || l.starts_with("| S"))
        .collect();
    assert!(seams.len() >= 8);
    for l in seams {
        assert!(
            l.trim_end().ends_with("| corner |") || l.trim_end().ends_with("| jump |"),
            "{l}"
        );
    }
}
