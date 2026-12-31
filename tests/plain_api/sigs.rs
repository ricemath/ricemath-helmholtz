//! Reads the public function signatures from `src/`.

use std::fs;
use std::path::Path;
use std::path::PathBuf;

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(read) = fs::read_dir(dir) else { return };
    let mut entries: Vec<PathBuf> = read.filter_map(|e| e.ok().map(|e| e.path())).collect();
    entries.sort();
    for p in entries {
        // Generated number forms inherit the plain function checks.
        if p.file_name().is_some_and(|name| name == "generated") {
            continue;
        }
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|e| e == "rs") && !p.ends_with("uncertain.rs") {
            // The uncertain module is not a plain call: its helpers are not pinned here.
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
        let name = file
            .to_string_lossy()
            .replace(std::path::MAIN_SEPARATOR, "/");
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
            // An uncertain form (`_u`, `_u_f32`, `_propagate`) is not a plain call.
            let fn_name = t
                .trim_start_matches("pub const fn ")
                .trim_start_matches("pub fn ")
                .split(['<', '('])
                .next()
                .unwrap_or("");
            if ["_u", "_u_f32", "_propagate"]
                .iter()
                .any(|end| fn_name.ends_with(end))
            {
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
            let sig = collapse(&sig[..cut])
                .replace("( ", "(")
                .replace(", )", ")")
                .replace(",)", ")");
            let after = sig.split("fn ").nth(1).unwrap_or("");
            let fname: String = after
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            let n = if let Some((_, c)) = seen.iter_mut().find(|(k, _)| *k == fname) {
                *c += 1;
                *c
            } else {
                seen.push((fname.clone(), 0));
                0
            };
            out.push(format!("sig {name}::{fname}#{n} {sig}"));
        }
    }
    out
}
