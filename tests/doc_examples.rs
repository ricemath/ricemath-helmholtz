//! Executable README and guide examples and checks of the documentation acceptance criteria.

#[test]
fn readme_sections_and_root_function_index() {
    // Given the README, when its headings are read, then they come in the documented order.
    let readme = include_str!("../README.md");
    let headings = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut remaining = readme;
    for heading in headings {
        let (_, rest) = remaining
            .split_once(&format!("\n{heading}\n"))
            .unwrap_or_default();
        assert!(!rest.is_empty(), "missing or misplaced heading: {heading}");
        remaining = rest;
    }
}

#[test]
fn readme_function_sections_match_the_functions() {
    // Given the public root functions, when the README is read, then each has an index link and a section.
    let readme = include_str!("../README.md");
    let root = include_str!("../src/lib.rs");
    // Generated number forms inherit their plain function's README section.
    let generated: String =
        std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src/generated"))
            .into_iter()
            .flatten()
            .filter_map(|entry| std::fs::read_to_string(entry.ok()?.path()).ok())
            .collect();
    let forms: std::collections::BTreeSet<&str> = generated
        .lines()
        .filter_map(|line| line.strip_prefix("pub fn "))
        .filter_map(|line| line.split('(').next())
        .collect();
    let mut seen = 0;
    for export in root.split("\npub use ").skip(1) {
        let statement = export.split(';').next().unwrap_or_default();
        let (_, names) = statement.split_once("::").unwrap_or_default();
        for name in names.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
            if name.starts_with(char::is_lowercase) && !forms.contains(name) {
                seen += 1;
                assert!(
                    readme.contains(&format!("\n### `{name}`\n")),
                    "no section for {name}"
                );
                assert!(
                    readme.contains(&format!("- [`{name}`](#")),
                    "no index link for {name}"
                );
            }
        }
    }
    assert!(seen > 10, "too few functions found: {seen}");
    for field in [
        "In plain words",
        "Call",
        "Inputs",
        "Result",
        "Errors",
        "Example",
        "Method",
    ] {
        let marker = format!("- **{field}:**");
        let sections = readme.matches("\n### `").count();
        assert!(
            readme.matches(&marker).count() >= sections,
            "a section lacks {field}"
        );
    }
}

/// One fenced code block of the README: language, text without indentation, and the next block.
struct Block {
    lang: String,
    indented: bool,
    indent: usize,
    example: bool,
    body: String,
}

fn readme_blocks() -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut open: Option<Block> = None;
    let mut example = false;
    for line in include_str!("../README.md").lines() {
        let trimmed = line.trim_start();
        if let Some(block) = open.as_mut() {
            if trimmed == "```" {
                blocks.extend(open.take());
            } else {
                block
                    .body
                    .push_str(line.get(block.indent.min(line.len())..).unwrap_or_default());
                block.body.push('\n');
            }
        } else if trimmed.starts_with("- **") {
            example = trimmed.starts_with("- **Example:**");
        } else if let Some(lang) = trimmed.strip_prefix("```") {
            let indent = line.len() - trimmed.len();
            open = Some(Block {
                lang: lang.to_string(),
                indented: indent > 0,
                indent,
                example,
                body: String::new(),
            });
        }
    }
    blocks
}

#[test]
fn readme_rust_blocks_fit_in_72_characters() {
    // Given the Rust blocks of the README, when measured, then no line is over 72 characters.
    let blocks = readme_blocks();
    let rust: Vec<&Block> = blocks.iter().filter(|b| b.lang == "rust").collect();
    assert!(!rust.is_empty(), "no Rust block");
    for line in rust.iter().flat_map(|b| b.body.lines()) {
        assert!(line.chars().count() <= 72, "long line: {line}");
    }
}

/// Runs a generated crate with the given programs and returns the output of each.
fn run_programs(name: &str, programs: &[(String, String)]) -> Result<Vec<String>, std::io::Error> {
    let dir = std::env::temp_dir().join(format!("ricemath-readme-{name}-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("src/bin"))?;
    let manifest = format!(
        "[package]\nname = \"readme_check\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[dependencies]\nricemath-helmholtz = {{ path = {:?} }}\n\n[patch.crates-io]\nricemath-core = {{ path = {:?} }}\n",
        env!("CARGO_MANIFEST_DIR"),
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("vendor/generated/num-core")
    );
    std::fs::write(dir.join("Cargo.toml"), manifest)?;
    std::fs::write(dir.join("src/main.rs"), "fn main() {}\n")?;
    let mut outputs = Vec::new();
    for (bin, source) in programs {
        std::fs::write(dir.join(format!("src/bin/{bin}.rs")), source)?;
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    for (bin, _) in programs {
        let run = std::process::Command::new(&cargo)
            .args(["run", "--quiet", "--offline", "--bin", bin])
            .current_dir(&dir)
            .env("CARGO_TARGET_DIR", dir.join("target"))
            .output()?;
        assert!(
            run.status.success(),
            "{bin} failed: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        outputs.push(String::from_utf8_lossy(&run.stdout).into_owned());
    }
    Ok(outputs)
}

#[test]
fn readme_quick_start_programs() -> Result<(), std::io::Error> {
    // Given the quick start programs, when each runs, then it prints the block that follows it.
    let blocks = readme_blocks();
    let mut programs = Vec::new();
    let mut expected = Vec::new();
    for (at, block) in blocks.iter().enumerate() {
        if block.lang == "rust" && !block.indented && block.body.contains("fn main") {
            let next = blocks.get(at + 1);
            assert!(
                next.is_some_and(|b| b.lang == "text"),
                "no output block after program {at}"
            );
            programs.push((format!("quick{at}"), block.body.clone()));
            expected.push(next.map(|b| b.body.trim().to_string()).unwrap_or_default());
        }
    }
    assert_eq!(programs.len(), 2, "expected two quick start programs");
    for (output, want) in run_programs("quick", &programs)?.iter().zip(&expected) {
        assert_eq!(output.trim(), want);
    }
    Ok(())
}

#[test]
fn readme_function_examples_print_the_documented_results() -> Result<(), std::io::Error> {
    // Given the setup block and each function example, when they run, then each prints its documented result.
    let blocks = readme_blocks();
    let setup = blocks
        .iter()
        .find(|b| {
            b.lang == "rust"
                && !b.indented
                && !b.body.contains("fn main")
                && b.body.contains("let fluid")
        })
        .map(|b| b.body.clone())
        .unwrap_or_default();
    assert!(!setup.is_empty(), "no setup block");
    let mut source = String::from("fn main() {\n");
    source.push_str(&setup);
    let mut expected = Vec::new();
    for (at, block) in blocks.iter().enumerate() {
        if block.lang == "rust" && block.example {
            let next = blocks.get(at + 1);
            assert!(
                next.is_some_and(|b| b.lang == "text"),
                "no output block after example {at}"
            );
            source.push_str("println!(\"@@\");\n{\n");
            source.push_str(&block.body);
            source.push_str("}\n");
            expected.push(next.map(|b| b.body.trim().to_string()).unwrap_or_default());
        }
    }
    source.push_str("}\n");
    assert!(expected.len() >= 40, "too few examples: {}", expected.len());
    let outputs = run_programs("functions", &[("function_examples".to_string(), source)])?;
    let output = outputs.first().cloned().unwrap_or_default();
    let parts: Vec<&str> = output.split("@@\n").skip(1).collect();
    assert_eq!(parts.len(), expected.len());
    for (at, (part, want)) in parts.iter().zip(&expected).enumerate() {
        assert_eq!(part.trim(), want, "example {at}");
    }
    Ok(())
}

#[test]
fn worked_examples_print_the_documented_results() -> Result<(), std::io::Error> {
    // Given the worked examples, when each Rust block runs, then it matches the printed result.
    let page = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/pages/examples.md"
    ))?;
    let blocks: Vec<&str> = page.split("```rust\n").skip(1).collect();
    assert!(
        blocks.len() >= 3,
        "need at least three worked Rust examples"
    );
    let mut programs = Vec::new();
    let mut expected = Vec::new();
    for (at, block) in blocks.iter().enumerate() {
        let (source, after) = block.split_once("```").unwrap_or_default();
        let (_, after_python) = after.split_once("```python\n").unwrap_or_default();
        let (_, after_python) = after_python.split_once("```").unwrap_or_default();
        let (_, output) = after_python.split_once("```text\n").unwrap_or_default();
        let (output, _) = output.split_once("```").unwrap_or_default();
        assert!(!source.is_empty(), "empty Rust example {at}");
        assert!(!output.trim().is_empty(), "missing result for example {at}");
        programs.push((
            format!("worked{at}"),
            format!("fn main() {{\n{source}\n}}\n"),
        ));
        expected.push(output.trim().to_string());
    }
    for (at, (output, want)) in run_programs("worked", &programs)?
        .iter()
        .zip(&expected)
        .enumerate()
    {
        assert_eq!(output.trim(), want, "worked example {at}");
    }
    Ok(())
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
        let stem = path
            .file_stem()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        // The uncertainty page has its own sections, checked in tests/uncertainty_docs.rs.
        let own_sections = stem == "numbers-with-an-uncertainty";
        if !own_sections {
            pages += 1;
            assert!(page.lines().count() <= 70);
        }
        for heading in if own_sections {
            &[][..]
        } else {
            &[
                "## Run the calculation",
                "## Inputs, units and ranges",
                "## Handle the errors",
                "## Check the accuracy",
                "## Avoid these pitfalls",
                "## Related",
            ][..]
        } {
            assert!(page.contains(heading), "missing {heading}");
        }
        assert!(page.contains("```rust\n"), "guide needs a runnable example");
        for (number, block) in page.split("```rust\n").skip(1).enumerate() {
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
        // The Languages line is fixed by tools/check_pages.py; other pages may not exist yet.
        let text: String = text
            .lines()
            .filter(|line| !line.starts_with("**Languages:**"))
            .collect::<Vec<_>>()
            .join("\n");
        for link in text.split("](").skip(1) {
            let target = link.split(')').next().unwrap_or_default();
            let target = target.split('#').next().unwrap_or_default();
            let prefix = "https://github.com/ricemath/ricemath-helmholtz/blob/main/";
            let target = target.strip_prefix(prefix).unwrap_or(target);
            if target.starts_with("https://") {
                continue;
            }
            assert!(!target.contains(':'), "non-repository link: {target}");
            let base = if path.ends_with("README.md") {
                root
            } else {
                path.parent().unwrap_or(root)
            };
            let resolved = base.join(target);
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

#[test]
fn numbers_with_an_uncertainty_block_1() -> Result<(), ricemath_helmholtz::uncertain::UncertainError>
{
    use ricemath_helmholtz::uncertain::{Measured, UncertainError};
    use ricemath_helmholtz::water_melting::{IceForm, melting_pressure, melting_pressure_u};
    use ricemath_helmholtz::water_viscosity::{water_viscosity, water_viscosity_u};
    // Plain call: a number.
    let plain = water_viscosity(400.0_f64, 900.0)?;
    // Uncertain call: one measured number (value, std_dev) for each input, in the same order.
    let t = Measured::new(400.0_f64, 0.5)?;
    let rho = Measured::new(900.0_f64, 2.0)?;
    let r = water_viscosity_u(t, rho)?;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(r.std_dev > 0.0 && r.warning.is_none());
    // An exact input has std_dev 0, so the result has std_dev 0.
    let exact = water_viscosity_u(Measured::exact(400.0_f64), Measured::exact(900.0))?;
    assert_eq!(exact.std_dev, 0.0);
    // Near a limit: 251.5 K plus or minus 2 std_dev leaves the range of ice Ih.
    let edge = melting_pressure_u(IceForm::Ih, Measured::new(251.5_f64, 0.5)?)?;
    assert_eq!(
        edge.value.to_bits(),
        melting_pressure(IceForm::Ih, 251.5_f64)?.to_bits()
    );
    assert_eq!(
        edge.warning.map(|w| w.to_string()).as_deref(),
        Some("near_limit: t")
    );
    // A std_dev that is negative gives an error that names std_dev.
    let bad = Measured::new(400.0_f64, -1.0).unwrap_err();
    assert_eq!(bad.to_string(), "std_dev is negative, infinite or NaN");
    Ok::<(), UncertainError>(())
}

#[test]
fn readme_rust_blocks_have_no_rustdoc_hidden_lines() {
    // Given the README, when Rust fences are scanned, then hidden lines report their source line number.
    let mut in_rust = false;
    for (line_index, line) in include_str!("../README.md").lines().enumerate() {
        let line_number = line_index + 1;
        let trimmed = line.trim_start();
        assert!(
            !(in_rust && (trimmed == "#" || trimmed.starts_with("# "))),
            "rustdoc-hidden line at README.md:{line_number}: {line}"
        );
        if in_rust && trimmed.starts_with("```") {
            in_rust = false;
        } else if !in_rust
            && trimmed
                .strip_prefix("```")
                .is_some_and(|lang| lang == "rust")
        {
            in_rust = true;
        }
    }
}

// Repository-only reports are absent from the crate package; keep this check here.
/// Given a skipped statement, its follow-up must give evidence or a specific limitation.
#[test]
fn every_skipped_statement_has_a_followup() {
    let report = include_str!("../docs/sverif/report.md");
    let followups = include_str!("../docs/sverif/followups.md");
    for line in report.lines().filter(|l| l.contains("| SKIPPED |")) {
        let id = line.split('|').nth(1).unwrap().trim();
        let prefix = format!("| {id} |");
        let row = followups.lines().find(|l| l.starts_with(&prefix));
        assert!(row.is_some(), "missing follow-up for {id}");
        let cells: Vec<_> = row.unwrap().split('|').map(str::trim).collect();
        assert!(
            matches!(cells[2], "repaired" | "cannot close here"),
            "{id}: missing disposition"
        );
        assert!(cells[3].len() > 35, "{id}: missing proof or reason");
    }
}
