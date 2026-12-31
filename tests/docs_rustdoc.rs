//! Acceptance checks for the public Rust entry paragraphs and reading links.

use std::fs;
use std::path::Path;

fn sources(dir: &Path) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        // Generated number forms inherit the plain function checks.
        if path.file_name().is_some_and(|name| name == "generated") {
            continue;
        }
        if path.is_dir() {
            found.extend(sources(&path));
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            found.push((
                path.display().to_string(),
                fs::read_to_string(path).unwrap(),
            ));
        }
    }
    found
}

fn public_docs(source: &str) -> Vec<(String, String)> {
    let mut entries = Vec::new();
    let mut doc = String::new();
    let mut float_trait = false;
    for line in source.split("#[cfg(test)]").next().unwrap().lines() {
        let text = line.trim();
        if text.starts_with("pub trait Float:") {
            float_trait = true;
        }
        if text.starts_with("macro_rules!") {
            float_trait = false;
        }
        if let Some(comment) = text.strip_prefix("///") {
            doc.push_str(comment.strip_prefix(' ').unwrap_or(comment));
            doc.push('\n');
        } else if text.starts_with("pub fn ") || (float_trait && text.starts_with("fn ")) {
            entries.push((text.to_string(), core::mem::take(&mut doc)));
        } else if !text.is_empty() && !text.starts_with("#[") && !text.starts_with("//") {
            doc.clear();
        }
    }
    entries
}

#[test]
fn explain_every_public_function_at_entry() {
    // Given public functions, when their entry is read, then it states a result and a use.
    let mut count = 0;
    for (path, source) in sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src")) {
        for (signature, doc) in public_docs(&source) {
            let first = doc.split("\n\n").next().unwrap();
            let first = first.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(first.contains("Use "), "{path}: {signature}: {first}");
            assert!(
                first.split_whitespace().count() >= 12,
                "{path}: {signature}"
            );
            count += 1;
        }
    }
    assert!(count >= 77, "only {count} functions checked");
}

#[test]
fn connect_related_rustdoc_entries() {
    // Given each entry, when its relationship paragraph is read, then it links calls and a method.
    for (path, source) in sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src")) {
        for (signature, doc) in public_docs(&source) {
            let fits = doc.split("# How it fits\n\n").nth(1).unwrap_or("");
            let fits = fits.split("\n\n").next().unwrap();
            assert!(
                fits.contains("[`"),
                "{path}: {signature}: no intra-doc link"
            );
            assert!(
                fits.contains("](https://en.wikipedia.org/wiki/"),
                "{path}: {signature}: no method reading link"
            );
        }
    }
}

#[test]
fn distinguish_public_entries_from_helpers_and_attributes() {
    // Given nested helpers and attributes, when scanned, then only caller-visible entries count.
    let source = "/// Public entry.\n///\n/// More detail.\n#[must_use]\npub fn visible() {}\n\n\
/// Internal helper.\npub(crate) fn internal() {}\n\n\
/// Ordinary helper.\nfn private() {}\n\n\
/// Next entry.\npub fn next() {}\n";
    let docs = public_docs(source);
    assert_eq!(docs.len(), 2);
    assert!(docs[0].1.starts_with("Public entry.\n\nMore detail."));
    assert_eq!(docs[1].1, "Next entry.\n");
}
