//! Numeric C forms are generated from the shared index.
use std::{fs, path::Path};

#[test]
fn every_indexed_c_form_exists_or_has_a_documented_reason() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let index = fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let header = fs::read_to_string(root.join("capi/include/ricemath_helmholtz.h")).unwrap();
    let page = fs::read_to_string(root.join("docs/c-api.md")).unwrap();
    for row in index.lines().skip(1) {
        let cells: Vec<_> = row.split('\t').collect();
        let name = cells[1];
        let base = format!("rm_helmholtz_{name}(");
        for (column, suffix) in [(3, "f32"), (5, "ratio"), (6, "i64")] {
            if cells[column] == "-" {
                continue;
            }
            let form = format!("rm_helmholtz_{name}_{suffix}(");
            assert!(
                header.contains(&form)
                    || (!header.contains(&base) && page.contains(&format!("`{name}`"))),
                "missing {form}"
            );
        }
    }
}
