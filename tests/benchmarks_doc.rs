//! The table format of docs/benchmarks.md and the feature lines of README.md.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[test]
fn table_has_three_sizes_for_each_function() {
    let doc = read("docs/benchmarks.md");
    assert!(doc.contains("cargo bench --features simd --bench batch"));
    let header = "| function | elements | loop ns | batch scalar ns | batch simd ns | gain |";
    assert!(doc.lines().any(|l| l == header));
    for f in ["ancillary_liquid_density", "surface_tension"] {
        for n in ["64", "1000", "100000"] {
            let row = doc
                .lines()
                .find(|l| l.starts_with(&format!("| {f} | {n} | ")))
                .unwrap_or_else(|| panic!("no row {f} {n}"));
            let cells: Vec<&str> = row.trim_matches('|').split('|').collect();
            assert_eq!(cells.len(), 6);
            for c in &cells[2..] {
                let v: f64 = c.trim().parse().unwrap();
                assert!(v.is_finite() && v > 0.0);
            }
        }
    }
}

#[test]
fn readme_shows_feature_and_same_bits() {
    let readme = read("README.md");
    assert!(readme.contains("features = [\"simd\"]"));
    assert!(readme.contains("same bits"));
}
