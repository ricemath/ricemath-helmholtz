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
fn package_metadata_is_search_ready() -> Result<(), Box<dyn core::error::Error>> {
    // Given package and repository metadata, when inspected, then search fields meet their limits.
    assert!(env!("CARGO_PKG_DESCRIPTION").len() <= 200);
    let package = include_str!("../Cargo.toml");
    let keywords = package
        .lines()
        .find(|line| line.starts_with("keywords = "))
        .unwrap_or_default();
    assert!(keywords.matches('"').count() / 2 <= 5);
    let categories = package
        .lines()
        .find(|line| line.starts_with("categories = "))
        .unwrap_or_default();
    assert!(
        categories
            .split('"')
            .skip(1)
            .step_by(2)
            .all(|category| matches!(category, "science" | "mathematics" | "no-std"))
    );
    let metadata =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/metadata.toml"))?;
    let description = metadata.lines().next().unwrap_or_default();
    assert!(description.starts_with("description = \""));
    assert!(description.trim_start_matches("description = ").len() <= 352);
    for (field, minimum, maximum) in [("topics", 1, 20), ("search_phrases", 10, 20)] {
        let (_, values) = metadata
            .split_once(&format!("{field} = ["))
            .unwrap_or_default();
        let values = values.split(']').next().unwrap_or_default();
        let count = values.matches('"').count() / 2;
        assert!(
            (minimum..=maximum).contains(&count),
            "invalid {field} count"
        );
    }
    Ok(())
}

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_helmholtz::Error> {
    use ricemath_helmholtz::{Error, Fluid, Ideal, Residual, state};
    let ideal = Ideal {
        a1: 0.0_f64,
        a2: 0.0,
        c: 2.5,
        power: &[],
        planck: &[],
    };
    let residual = Residual {
        power: &[],
        gauss: &[],
        nonanalytic: &[],
    };
    let fluid = Fluid {
        t_red: 300.0,
        rho_red: 1000.0,
        r: 8.314,
        molar_mass: 0.028,
        t_crit: 300.0,
        p_crit: 1e6,
        rho_crit: 1000.0,
        rho_max: 5000.0,
        ideal,
        residual,
    };
    let point = state(&fluid, 300.0, 1.0)?;
    assert!((point.p - 1.0 * fluid.r * 300.0).abs() < 1e-10); // Pa
    assert!(point.cp > point.cv); // J/(mol K)
    assert!(point.w > 0.0); // m/s
    Ok::<(), Error>(())
}
