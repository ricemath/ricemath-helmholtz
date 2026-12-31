//! Pins the plain API: each public signature of `src/`, each function of the C header and the
//! result bits (f64 and f32) of the public scalar functions at normal points.
//! The data is `tests/data/plain_api.txt`. To write it again run
//! `cargo test --test plain_api_write -- --ignored`. This test never writes it.
//! A new function is allowed; a pinned line that changed or is missing fails the test.

mod plain_api;

use std::collections::HashMap;

fn key(line: &str) -> String {
    let mut it = line.split(' ');
    let kind = it.next().unwrap_or("");
    let name = it.next().unwrap_or("");
    if kind == "res" {
        // The key is everything before the result bits (the last word).
        line.rsplit_once(' ')
            .map_or(line, |(head, _)| head)
            .to_owned()
    } else {
        format!("{kind} {name}")
    }
}

fn check(kind: &str, now: Vec<String>) {
    let pinned = std::fs::read_to_string(plain_api::DATA).expect("data file");
    let now: HashMap<String, String> = now.into_iter().map(|l| (key(&l), l)).collect();
    let prefix = format!("{kind} ");
    let mut bad = Vec::new();
    for line in pinned.lines().filter(|l| l.starts_with(&prefix)) {
        match now.get(&key(line)) {
            None => bad.push(format!("MISSING {}", key(line))),
            Some(l) if l != line => {
                bad.push(format!(
                    "CHANGED {}\n  pinned: {line}\n  now:    {l}",
                    key(line)
                ));
            }
            Some(_) => {}
        }
    }
    assert!(bad.is_empty(), "plain API changed:\n{}", bad.join("\n"));
}

#[test]
fn rust_signatures_are_unchanged() {
    check("sig", plain_api::signatures());
}

#[test]
fn c_header_functions_are_unchanged() {
    check("capi", plain_api::capi());
}

#[test]
fn result_bits_are_unchanged() {
    check("res", plain_api::results());
}

#[test]
fn data_has_all_three_kinds() {
    let pinned = std::fs::read_to_string(plain_api::DATA).expect("data file");
    for kind in ["sig ", "capi ", "res "] {
        assert!(
            pinned.lines().filter(|l| l.starts_with(kind)).count() >= 20,
            "{kind}"
        );
    }
    assert!(pinned.contains(" f32 ") && pinned.contains(" f64 "));
}

#[test]
fn libm_version_is_exact() {
    let manifest = std::fs::read_to_string("Cargo.toml").expect("Cargo.toml");
    let line = manifest
        .lines()
        .find(|l| l.trim_start().starts_with("libm"))
        .expect("libm line");
    assert!(
        line.contains("\"=0.2.16\""),
        "the version of libm must be exactly =0.2.16: {line}"
    );
    assert!(!line.contains("force-soft-floats"), "{line}");
}

// not here: error_kind: C function of the header that maps an error to a code; the header test pins its line
// not here: error_kind_name: C function of the header that gives a text, no number
// not here: note_text: C function of the header that gives a text, no number
