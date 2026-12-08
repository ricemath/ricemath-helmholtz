//! Executable README and guide examples and checks of the documentation acceptance criteria.

#[test]
fn readme_sections_and_root_function_index() {
    // Given the public root API, when reading the README, then every function has an index row.
    let readme = include_str!("../README.md");
    let headings = [
        "## Install",
        "## Example",
        "## What you can calculate",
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

#[test]
fn density_and_flash_from_pressure_and_temperature_block_1() -> Result<(), ricemath_helmholtz::Error>
{
    use ricemath_helmholtz::{
        Error, Fluid, Ideal, Phase, PowerTerm, Residual, density_pt, flash_pt,
    };
    // Made-up coefficients, not a real fluid. T in K, density in mol/m^3, p in Pa.
    let term = |n, d, t| PowerTerm {
        n,
        d,
        t,
        l: 0,
        gamma: 0.0,
    };
    let power = [term(-1.0_f64, 1, 1.0), term(1.0 / 6.0, 2, 0.0)];
    let fluid = Fluid {
        t_red: 300.0,
        rho_red: 1000.0,
        r: 8.314,
        molar_mass: 0.03,
        t_crit: 300.0,
        p_crit: 831_400.0,
        rho_crit: 1000.0,
        rho_max: 4000.0,
        ideal: Ideal {
            a1: 0.0,
            a2: 0.0,
            c: 2.5,
            power: &[],
            planck: &[],
        },
        residual: Residual {
            power: &power,
            gauss: &[],
            nonanalytic: &[],
        },
    };
    let rho = density_pt(&fluid, 100_000.0, 350.0, Phase::Vapor)?;
    let flash = flash_pt(&fluid, 100_000.0, 350.0)?;
    println!("rho = {rho} mol/m^3, phase = {:?}", flash.phase);
    println!("h = {} J/mol", flash.state.h);
    assert!((flash.state.p - 100_000.0).abs() < 1e-6 && rho > 0.0);
    Ok::<(), Error>(())
}

#[test]
fn saturation_from_temperature_or_pressure_block_1() -> Result<(), ricemath_helmholtz::Error> {
    use ricemath_helmholtz::{
        Error, Fluid, Ideal, PowerTerm, Residual, saturation_p, saturation_t,
    };
    // Made-up coefficients, not a real fluid. T in K, density in mol/m^3, p in Pa.
    let term = |n, d, t| PowerTerm {
        n,
        d,
        t,
        l: 0,
        gamma: 0.0,
    };
    let power = [term(-1.0_f64, 1, 1.0), term(1.0 / 6.0, 2, 0.0)];
    let fluid = Fluid {
        t_red: 300.0,
        rho_red: 1000.0,
        r: 8.314,
        molar_mass: 0.03,
        t_crit: 300.0,
        p_crit: 831_400.0,
        rho_crit: 1000.0,
        rho_max: 4000.0,
        ideal: Ideal {
            a1: 0.0,
            a2: 0.0,
            c: 2.5,
            power: &[],
            planck: &[],
        },
        residual: Residual {
            power: &power,
            gauss: &[],
            nonanalytic: &[],
        },
    };
    let at_t = saturation_t(&fluid, 270.0, 1900.0, 300.0)?;
    println!(
        "p = {} Pa, liquid {}, vapor {} mol/m^3",
        at_t.p, at_t.rho_l, at_t.rho_v
    );
    let at_p = saturation_p(&fluid, 249_420.0, 240.0, 2500.0, 150.0)?;
    println!("T = {} K after {} steps", at_p.t, at_p.iterations);
    assert!(at_t.rho_l > at_t.rho_v && at_p.t < fluid.t_crit);
    Ok::<(), Error>(())
}

#[test]
fn state_from_temperature_and_density_block_1() -> Result<(), ricemath_helmholtz::Error> {
    use ricemath_helmholtz::{Error, Fluid, Ideal, PowerTerm, Residual, state};
    // Made-up coefficients, not a real fluid. T in K, density in mol/m^3, p in Pa.
    let term = |n, d, t| PowerTerm {
        n,
        d,
        t,
        l: 0,
        gamma: 0.0,
    };
    let power = [term(-1.0_f64, 1, 1.0), term(1.0 / 6.0, 2, 0.0)];
    let fluid = Fluid {
        t_red: 300.0,
        rho_red: 1000.0,
        r: 8.314,
        molar_mass: 0.03,
        t_crit: 300.0,
        p_crit: 831_400.0,
        rho_crit: 1000.0,
        rho_max: 4000.0,
        ideal: Ideal {
            a1: 0.0,
            a2: 0.0,
            c: 2.5,
            power: &[],
            planck: &[],
        },
        residual: Residual {
            power: &power,
            gauss: &[],
            nonanalytic: &[],
        },
    };
    let s = state(&fluid, 350.0, 100.0)?;
    println!("p = {} Pa, Z = {}, h = {} J/mol", s.p, s.z, s.h);
    println!("cv = {}, cp = {} J/(mol K), w = {} m/s", s.cv, s.cp, s.w);
    assert!(s.p > 0.0 && s.cp > s.cv && s.w > 0.0);
    Ok::<(), Error>(())
}

#[test]
fn vapor_pressure_and_saturated_densities_block_1() -> Result<(), ricemath_helmholtz::Error> {
    use ricemath_helmholtz::{
        AncillaryTerm, Error, ancillary_liquid_density, ancillary_pressure, ancillary_vapor_density,
    };
    // Made-up fit coefficients, not a real fluid. Tc = 300 K, pc = 831400 Pa, rhoc = 1000 mol/m^3.
    let p_terms = [AncillaryTerm {
        n: -4.0_f64,
        t: 1.0,
    }];
    let l_terms = [AncillaryTerm { n: 2.0_f64, t: 0.5 }];
    let v_terms = [AncillaryTerm {
        n: -3.0_f64,
        t: 0.5,
    }];
    let p = ancillary_pressure(&p_terms, 300.0, 831_400.0, 270.0)?;
    let rho_l = ancillary_liquid_density(&l_terms, 300.0, 1000.0, 270.0)?;
    let rho_v = ancillary_vapor_density(&v_terms, 300.0, 1000.0, 270.0)?;
    println!("p = {p} Pa, liquid {rho_l}, vapor {rho_v} mol/m^3");
    assert!(p < 831_400.0 && rho_l > 1000.0 && rho_v < 1000.0);
    Ok::<(), Error>(())
}

#[test]
fn guide_pages_have_sections_and_tested_blocks() -> Result<(), std::io::Error> {
    // Given the guide pages, then each has the listed sections and each Rust block is a test here.
    let squash = |text: &str| text.replace(|c: char| c.is_whitespace() || c == ',', "");
    let tests = squash(include_str!("doc_examples.rs"));
    let mut pages = 0;
    for entry in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/guide"))? {
        let path = entry?.path();
        if path.file_name().is_some_and(|name| name == "index.md") {
            continue;
        }
        let page = std::fs::read_to_string(&path)?;
        pages += 1;
        assert!(page.lines().count() <= 70);
        for heading in [
            "## Run the calculation",
            "## Inputs, units and ranges",
            "## Handle the errors",
            "## Check the accuracy",
            "## Avoid these pitfalls",
            "## Related",
        ] {
            assert!(page.contains(heading), "missing {heading}");
        }
        assert!(page.contains("```rust\n"), "guide needs a runnable example");
        for (number, block) in page.split("```rust\n").skip(1).enumerate() {
            let stem = path
                .file_stem()
                .and_then(|name| name.to_str())
                .unwrap_or_default();
            let name = format!("fn {}_block_{}()", stem.replace('-', "_"), number + 1);
            assert!(
                tests.contains(&squash(&name)),
                "missing example test: {name}"
            );
            let body = block.split("```").next().unwrap_or_default();
            assert!(tests.contains(&squash(body)), "untested block: {body}");
        }
    }
    assert_eq!(pages, 6);
    Ok(())
}

#[test]
fn readme_and_guide_links_resolve() -> Result<(), std::io::Error> {
    // Given README and guides, when following each Markdown link, then its repository target exists.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut paths = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        paths.push(entry?.path());
    }
    for path in paths {
        let text = std::fs::read_to_string(&path)?;
        for link in text.split("](").skip(1) {
            let target = link.split(')').next().unwrap_or_default();
            let target = target.split('#').next().unwrap_or_default();
            assert!(!target.contains(':'), "non-repository link: {target}");
            let resolved = path.parent().unwrap_or(root).join(target);
            assert!(
                resolved.exists(),
                "{}: broken link {target}",
                path.display()
            );
            assert!(resolved.canonicalize()?.starts_with(root.canonicalize()?));
        }
    }
    Ok(())
}

#[test]
fn guide_index_covers_readme_tasks_and_questions() -> Result<(), std::io::Error> {
    // Given README task groups, when using the index, then every group and its synonyms have a destination.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md"))?;
    assert!(index.contains("## What you can compute"));
    assert!(index.contains("## Which function do I need?"));
    let readme = include_str!("../README.md");
    for task in readme.split("](docs/guide/").skip(1) {
        let file = task.split(')').next().unwrap_or_default();
        if file != "index.md" {
            assert!(index.contains(&format!("]({file})")), "missing {file}");
        }
    }
    for question in [
        "enthalpy",
        "PT flash",
        "boiling point",
        "vapor pressure",
        "Boyle",
        "Planck-Einstein",
    ] {
        assert!(index.contains(question), "missing synonym: {question}");
    }
    Ok(())
}

#[test]
fn virial_coefficients_and_boyle_temperature_block_1() -> Result<(), ricemath_helmholtz::Error> {
    use ricemath_helmholtz::{
        Error, Fluid, Ideal, PowerTerm, Residual, boyle_temperature, virial_b, virial_c,
    };
    // Made-up coefficients, not a real fluid. B changes sign at t_red.
    let term = |n, d, t| PowerTerm {
        n,
        d,
        t,
        l: 0,
        gamma: 0.0,
    };
    let power = [
        term(1.0_f64, 1, 0.0),
        term(-1.0, 1, 1.0),
        term(1.0 / 6.0, 2, 0.0),
    ];
    let fluid = Fluid {
        t_red: 300.0,
        rho_red: 1000.0,
        r: 8.314,
        molar_mass: 0.03,
        t_crit: 300.0,
        p_crit: 831_400.0,
        rho_crit: 1000.0,
        rho_max: 4000.0,
        ideal: Ideal {
            a1: 0.0,
            a2: 0.0,
            c: 2.5,
            power: &[],
            planck: &[],
        },
        residual: Residual {
            power: &power,
            gauss: &[],
            nonanalytic: &[],
        },
    };
    let b = virial_b(&fluid, 600.0)?;
    let c = virial_c(&fluid, 600.0)?;
    let boyle = boyle_temperature(&fluid, 150.0, 600.0)?;
    assert!(b > 0.0 && c > 0.0);
    assert!(virial_b(&fluid, boyle)?.abs() < 1e-12);
    assert!(matches!(
        boyle_temperature(&fluid, 400.0, 600.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        virial_b(&fluid, 0.0),
        Err(Error::InvalidInput { .. })
    ));
    Ok::<(), Error>(())
}

#[test]
fn helmholtz_energy_and_derivatives_block_1() -> Result<(), ricemath_helmholtz::Error> {
    use ricemath_helmholtz::{Error, Ideal, PlanckEinstein, PowerTerm, Residual, alpha0, alphar};
    // Made-up coefficients, not a real fluid. All reduced inputs are dimensionless.
    let planck = [PlanckEinstein {
        v: 1.0_f64,
        theta: 2.0,
    }];
    let ideal = Ideal {
        a1: 0.0,
        a2: 0.0,
        c: 2.5,
        power: &[],
        planck: &planck,
    };
    let power = [PowerTerm {
        n: -1.0,
        d: 1,
        t: 1.0,
        l: 0,
        gamma: 0.0,
    }];
    let residual = Residual {
        power: &power,
        gauss: &[],
        nonanalytic: &[],
    };
    let delta = 100.0 / 1000.0; // rho / rho_red, both in mol/m^3
    let tau = 300.0 / 350.0; // t_red / T, both in K
    let total = alpha0(&ideal, delta, tau)?.plus(alphar(&residual, delta, tau)?);
    let molar_energy = 8.314 * 350.0 * total.a; // R T alpha, J/mol
    assert!(molar_energy.is_finite() && total.a_dd.is_finite());
    assert_eq!(alphar(&residual, 0.0, tau)?.a, 0.0); // zero-density limit
    assert!(matches!(
        alpha0(&ideal, 0.0, tau),
        Err(Error::InvalidInput { .. })
    ));
    Ok::<(), Error>(())
}
