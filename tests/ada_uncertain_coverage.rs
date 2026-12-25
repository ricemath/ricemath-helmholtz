//! Coverage of the Ada binding: each function with an uncertainty form (`_u` or `_propagate`) in
//! `capi/include/ricemath_helmholtz_uncertain.h` must have a same-name overload in `ada/src/` that
//! takes a `Measured` argument, or be in the reasoned list below. The `_f32` form counts with the
//! f64 form: the Ada packages are generic over the float type.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

/// Names that have no Ada overload, each with its reason.
const NO_ADA_FORM: [(&str, &str); 1] = [(
    "water_conductivity_critical",
    "a record type of the enhanced conductivity call (Conductivity_Critical in Ada), not a function",
)];

/// Functions whose Ada overload is the work of the continuation task. They are listed here so the
/// gate stays green; the list must shrink to empty, and the test below fails when a name in it
/// already has an Ada form (so the entry must then be removed).
const PENDING_CONTINUATION: [&str; 4] = [
    "water_viscosity",
    "water_viscosity_enhanced",
    "water_conductivity",
    "water_conductivity_enhanced",
];

/// The names of the functions with an uncertainty form in the C header text.
fn header_functions(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for word in text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        let Some(rest) = word.strip_prefix("rm_helmholtz_") else {
            continue;
        };
        let rest = rest.strip_suffix("_f32").unwrap_or(rest);
        for suffix in ["_propagate", "_u"] {
            let core = rest.strip_suffix(suffix).or_else(|| {
                rest.strip_suffix("_f32")
                    .and_then(|r| r.strip_suffix(suffix))
            });
            if let Some(name) = core {
                if !name.is_empty() && !name.ends_with("_f32") {
                    out.insert(name.to_string());
                }
            }
        }
    }
    out
}

/// The Ada function names (lower case) that have a declaration with a `Measured` argument.
fn ada_measured_functions(texts: &[String]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for text in texts {
        for chunk in text.split("function ").skip(1) {
            // The parameter list holds semicolons: the declaration ends at the `;` after `return`.
            let decl = match chunk.find("return ") {
                Some(i) => &chunk[..i + chunk[i..].find(';').unwrap_or(chunk.len() - i)],
                None => "",
            };
            let name: String = decl
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            if decl.contains("Meas.Measured") {
                out.insert(name.to_ascii_lowercase());
            }
        }
    }
    out
}

fn missing(header: &str, ada: &[String]) -> Vec<String> {
    let have = ada_measured_functions(ada);
    header_functions(header)
        .into_iter()
        .filter(|n| !have.contains(n) && !NO_ADA_FORM.iter().any(|(x, _)| x == n))
        .collect()
}

fn load() -> (String, Vec<String>) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let header =
        fs::read_to_string(root.join("capi/include/ricemath_helmholtz_uncertain.h")).unwrap();
    let mut ada = Vec::new();
    for e in fs::read_dir(root.join("ada/src")).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "ads") {
            ada.push(fs::read_to_string(p).unwrap());
        }
    }
    (header, ada)
}

// Given the C header and ada/src, when the names are compared, then every function with an
// uncertainty form has an Ada form, except the reasoned list and the pending continuation.
#[test]
fn every_uncertain_function_has_an_ada_form() {
    let (header, ada) = load();
    let names = header_functions(&header);
    assert!(names.len() >= 14, "{names:?}");
    let left: Vec<String> = missing(&header, &ada)
        .into_iter()
        .filter(|n| !PENDING_CONTINUATION.contains(&n.as_str()))
        .collect();
    assert!(left.is_empty(), "no Ada form for {left:?}");
    for (name, reason) in NO_ADA_FORM {
        assert!(names.contains(name) && reason.len() > 20, "{name}");
    }
    for name in PENDING_CONTINUATION {
        assert!(
            missing(&header, &ada).iter().any(|n| n == name),
            "{name} has an Ada form now: remove it from PENDING_CONTINUATION"
        );
    }
}

// Given the Ada text with one form removed, when the names are compared, then the test finds it.
#[test]
fn removing_one_ada_form_is_found() {
    let (header, ada) = load();
    let cut: Vec<String> = ada
        .iter()
        .map(|t| {
            t.replace(
                "function Sublimation_Pressure (T : Meas.Measured)",
                "function X (T : Real)",
            )
        })
        .collect();
    assert!(
        missing(&header, &cut)
            .iter()
            .any(|n| n == "sublimation_pressure")
    );
    let cut: Vec<String> = ada
        .iter()
        .map(|t| t.replace("function Surface_Tension_Dt\n     (Terms : Term_Array; T_Crit : Real; T : Meas.Measured)", "function X\n     (Terms : Term_Array; T_Crit : Real; T : Real)"))
        .collect();
    assert!(
        missing(&header, &cut)
            .iter()
            .any(|n| n == "surface_tension_dt")
    );
}
