//! Shared code of `plain_api_unchanged.rs` and `plain_api_write.rs`: it reads the public signatures
//! from `src/` and the C header, and calculates the result bits of the public scalar functions.

use ricemath_helmholtz::water_melting::{IceForm, melting_pressure, melting_range, sublimation_pressure};
use ricemath_helmholtz::{
    AncillaryTerm, WaterConductivityCritical, ancillary_liquid_density, ancillary_pressure,
    ancillary_vapor_density, water_conductivity, water_conductivity_enhanced, water_viscosity,
    water_viscosity_enhanced,
};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

/// Path of the pinned data.
pub(crate) const DATA: &str = "tests/data/plain_api.txt";

/// Header of the data file.
pub(crate) const HEADER: &str = concat!(
    "# Pinned plain API of ricemath-helmholtz: signatures, C functions, result bits.\n",
    "# Written by: cargo test --test plain_api_write -- --ignored\n",
    "# Read by tests/plain_api_unchanged.rs, which never writes it.\n",
    "# sig <file>::<name>#<n> <signature> | capi <name> <declaration> | res <function> <type> <point> <bits>\n",
);

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(read) = fs::read_dir(dir) else { return };
    let mut entries: Vec<PathBuf> = read.filter_map(|e| e.ok().map(|e| e.path())).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.push(p);
        }
    }
}

fn collapse(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// One line per `pub fn` of `src/`, read from the source text. Module doc lines are not read.
pub(crate) fn signatures() -> Vec<String> {
    let mut files = Vec::new();
    rust_files(Path::new("src"), &mut files);
    let mut out = Vec::new();
    for file in files {
        let text = fs::read_to_string(&file).unwrap_or_default();
        let name = file.to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/");
        let mut seen: Vec<(String, usize)> = Vec::new();
        let mut lines = text.lines();
        let mut in_tests = false;
        while let Some(line) = lines.next() {
            let t = line.trim_start();
            if t.starts_with("mod tests") {
                in_tests = true;
            }
            if in_tests || !(t.starts_with("pub fn ") || t.starts_with("pub const fn ")) {
                continue;
            }
            let mut sig = String::from(t);
            while !sig.contains('{') && !sig.ends_with(';') {
                match lines.next() {
                    Some(l) => {
                        sig.push(' ');
                        sig.push_str(l.trim());
                    }
                    None => break,
                }
            }
            let cut = sig.find('{').unwrap_or(sig.len());
            let sig = collapse(&sig[..cut]).replace("( ", "(").replace(", )", ")").replace(",)", ")");
            let after = sig.split("fn ").nth(1).unwrap_or("");
            let fname: String = after.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            let n = match seen.iter_mut().find(|(k, _)| *k == fname) {
                Some((_, c)) => {
                    *c += 1;
                    *c
                }
                None => {
                    seen.push((fname.clone(), 0));
                    0
                }
            };
            out.push(format!("sig {name}::{fname}#{n} {sig}"));
        }
    }
    out
}

/// One line per function of the C header, with the declaration on one line.
pub(crate) fn capi() -> Vec<String> {
    let text = fs::read_to_string("capi/include/ricemath_helmholtz.h").unwrap_or_default();
    let mut out = Vec::new();
    for line in text.lines() {
        let decl = line.split("//").next().unwrap_or("");
        if let Some(open) = decl.find('(') {
            let head = &decl[..open];
            if decl.trim_end().ends_with(';') && !head.contains("typedef") {
                if let Some(name) = head.split_whitespace().last() {
                    let name = name.trim_start_matches('*');
                    out.push(format!("capi {name} {}", collapse(decl)));
                }
            }
        }
    }
    out
}

macro_rules! results_for {
    ($t:ty, $label:expr, $out:expr) => {{
        type F = $t;
        let bits = |r: Result<F, ricemath_helmholtz::Error>| match r {
            Ok(v) => format!("{:#x}", v.to_bits()),
            Err(e) => format!("err:{e:?}"),
        };
        let mut push = |f: &str, p: String, r: String| {
            let _ = writeln!($out, "res {f} {} {p} {r}", $label);
        };
        let tr: [(F, F); 3] = [(300.0, 1000.0), (450.0, 800.0), (600.0, 400.0)];
        for (t, rho) in tr {
            push("water_viscosity", format!("t={t} rho={rho}"), bits(water_viscosity(t, rho)));
            push("water_conductivity", format!("t={t} rho={rho}"), bits(water_conductivity(t, rho)));
            push(
                "water_viscosity_enhanced",
                format!("t={t} rho={rho} d=1e-6 r=1e-6"),
                bits(water_viscosity_enhanced(t, rho, 1.0e-6, 1.0e-6)),
            );
            let c = WaterConductivityCritical {
                cp: 4200.0,
                cv: 4000.0,
                viscosity: 0.001,
                drho_dp: 1.0e-6,
                drho_dp_ref: 1.0e-6,
            };
            push(
                "water_conductivity_enhanced",
                format!("t={t} rho={rho} cp=4200 cv=4000 mu=1e-3 d=1e-6 r=1e-6"),
                bits(water_conductivity_enhanced(t, rho, &c)),
            );
        }
        let ices: [(IceForm, [F; 3]); 4] = [
            (IceForm::Ih, [255.0, 265.0, 272.0]),
            (IceForm::III, [252.0, 254.0, 256.0]),
            (IceForm::V, [258.0, 265.0, 272.0]),
            (IceForm::VI, [275.0, 300.0, 350.0]),
        ];
        for (ice, ts) in ices {
            for t in ts {
                push("melting_pressure", format!("{ice:?} t={t}"), bits(melting_pressure(ice, t)));
            }
        }
        for ice in [IceForm::Ih, IceForm::III, IceForm::V, IceForm::VI, IceForm::VII] {
            let (lo, hi) = melting_range::<F>(ice);
            push("melting_range", format!("{ice:?}"), format!("{:#x},{:#x}", lo.to_bits(), hi.to_bits()));
        }
        for t in [200.0, 250.0, 270.0] {
            push("sublimation_pressure", format!("t={t}"), bits(sublimation_pressure::<F>(t)));
        }
        let terms: [AncillaryTerm<F>; 2] = [AncillaryTerm { n: -7.0, t: 1.0 }, AncillaryTerm { n: 1.5, t: 1.5 }];
        for t in [180.0, 200.0, 220.0] {
            let p = format!("tc=250 yc=2e6 t={t}");
            push("ancillary_pressure", p.clone(), bits(ancillary_pressure(&terms, 250.0, 2.0e6, t)));
            push("ancillary_liquid_density", p.clone(), bits(ancillary_liquid_density(&terms, 250.0, 300.0, t)));
            push("ancillary_vapor_density", p, bits(ancillary_vapor_density(&terms, 250.0, 300.0, t)));
        }
    }};
}

/// One line per function, type and point, with the result bits.
pub(crate) fn results() -> Vec<String> {
    let mut out = String::new();
    results_for!(f64, "f64", out);
    results_for!(f32, "f32", out);
    out.lines().map(str::to_owned).collect()
}

/// The text of the data file.
pub(crate) fn data_text() -> String {
    let mut s = String::from(HEADER);
    for l in signatures().into_iter().chain(capi()).chain(results()) {
        s.push_str(&l);
        s.push('\n');
    }
    s
}
