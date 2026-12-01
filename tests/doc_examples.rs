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

#[test]
fn density_and_flash_from_pressure_and_temperature_block_1() -> Result<(), ricemath_helmholtz::Error>
{
    use ricemath_helmholtz::{
        Error, Fluid, Ideal, Phase, PowerTerm, Residual, density_pt, flash_pt,
    };
    // Made-up coefficients, not a real fluid. T in K, density in mol/m^3, p in Pa.
    let power = [
        PowerTerm {
            n: -1.0_f64,
            d: 1,
            t: 1.0,
            l: 0,
            gamma: 0.0,
        },
        PowerTerm {
            n: 1.0 / 6.0,
            d: 2,
            t: 0.0,
            l: 0,
            gamma: 0.0,
        },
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
    let rho = density_pt(&fluid, 100_000.0, 350.0, Phase::Vapor)?;
    let flash = flash_pt(&fluid, 100_000.0, 350.0)?;
    println!("rho = {rho} mol/m^3, phase = {:?}", flash.phase);
    println!("h = {} J/mol", flash.state.h);
    assert!((flash.state.p - 100_000.0).abs() < 1e-6 && rho > 0.0);
    Ok::<(), Error>(())
}

#[test]
fn helmholtz_energy_and_derivatives_block_1() -> Result<(), ricemath_helmholtz::Error> {
    use ricemath_helmholtz::{Error, Ideal, PlanckEinstein, PowerTerm, Residual, alpha0, alphar};
    // Made-up coefficients, not a real fluid. All values are dimensionless.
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
    let (delta, tau) = (0.5, 1.2);
    let i = alpha0(&ideal, delta, tau)?;
    let r = alphar(&residual, delta, tau)?;
    println!("alpha = {}, Z = {}", i.a + r.a, 1.0 + delta * r.a_d);
    println!("d alphar / d tau = {}", r.a_t);
    assert!((r.a_d + tau).abs() < 1e-12);
    Ok::<(), Error>(())
}

#[test]
fn saturation_from_temperature_or_pressure_block_1() -> Result<(), ricemath_helmholtz::Error> {
    use ricemath_helmholtz::{
        Error, Fluid, Ideal, PowerTerm, Residual, saturation_p, saturation_t,
    };
    // Made-up coefficients, not a real fluid. T in K, density in mol/m^3, p in Pa.
    let power = [
        PowerTerm {
            n: -1.0_f64,
            d: 1,
            t: 1.0,
            l: 0,
            gamma: 0.0,
        },
        PowerTerm {
            n: 1.0 / 6.0,
            d: 2,
            t: 0.0,
            l: 0,
            gamma: 0.0,
        },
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
    let power = [
        PowerTerm {
            n: -1.0_f64,
            d: 1,
            t: 1.0,
            l: 0,
            gamma: 0.0,
        },
        PowerTerm {
            n: 1.0 / 6.0,
            d: 2,
            t: 0.0,
            l: 0,
            gamma: 0.0,
        },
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
fn virial_coefficients_and_boyle_temperature_block_1() -> Result<(), ricemath_helmholtz::Error> {
    use ricemath_helmholtz::{
        Error, Fluid, Ideal, PowerTerm, Residual, boyle_temperature, virial_b, virial_c,
    };
    // Made-up coefficients, not a real fluid. T in K, density in mol/m^3, p in Pa.
    let power = [
        PowerTerm {
            n: -1.0_f64,
            d: 1,
            t: 1.0,
            l: 0,
            gamma: 0.0,
        },
        PowerTerm {
            n: 0.5,
            d: 1,
            t: 0.0,
            l: 0,
            gamma: 0.0,
        },
        PowerTerm {
            n: 1.0 / 6.0,
            d: 2,
            t: 0.0,
            l: 0,
            gamma: 0.0,
        },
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
    let b = virial_b(&fluid, 300.0)?;
    let c = virial_c(&fluid, 300.0)?;
    let boyle = boyle_temperature(&fluid, 400.0, 900.0)?;
    println!("B = {b} m^3/mol, C = {c} m^6/mol^2, Boyle T = {boyle} K");
    assert!((b + 0.0005).abs() < 1e-12 && (boyle - 600.0).abs() < 1e-6);
    Ok::<(), Error>(())
}

#[test]
fn guide_pages_have_sections_and_tested_blocks() -> Result<(), std::io::Error> {
    // Given the guide pages, then each has the listed sections and each Rust block is a test here.
    let squash = |text: &str| text.replace(|c: char| c.is_whitespace() || c == ',', "");
    let tests = squash(include_str!("doc_examples.rs"));
    let mut pages = 0;
    for entry in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/guide"))? {
        let page = std::fs::read_to_string(entry?.path())?;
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
        for block in page.split("```rust\n").skip(1) {
            let body = block.split("```").next().unwrap_or_default();
            assert!(tests.contains(&squash(body)), "untested block: {body}");
        }
    }
    assert!((4..=6).contains(&pages));
    Ok(())
}
