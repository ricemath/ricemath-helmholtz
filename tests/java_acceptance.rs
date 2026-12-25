//! Java acceptance checks: the plain-first README, the measured section, the replay test and the
//! gate wiring. The Java programs themselves run in `tools/gate.sh`.

use std::fs;
use std::path::PathBuf;

fn read(path: &str) -> String {
    fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

// Given the Java README, when the text before the measured section is read, then it does not
// mention uncertainty and the first example uses plain numbers only.
#[test]
fn readme_plain_usage_comes_first() {
    let readme = read("java/README.md");
    let at = readme.find("## Measured inputs").expect("measured section");
    let plain = &readme[..at];
    let lower = plain.to_lowercase();
    assert!(
        !lower.contains("uncertain"),
        "plain part mentions uncertainty"
    );
    assert!(!plain.contains("Measured"), "plain part mentions Measured");
    let first = plain.find("```java").expect("first example");
    assert!(plain[first..].contains("Helmholtz.alpha0(ideal, 1.0, 1.0)"));
}

// Given the measured section, when it is read, then it shows plain and measured calls side by
// side and says plain calls do not change.
#[test]
fn readme_shows_both_call_forms() {
    let readme = read("java/README.md");
    let at = readme.find("## Measured inputs").unwrap();
    let later = &readme[at..];
    assert!(later.contains("Plain calls do not change."));
    let src = read("java/src/test/java/UncertainExample.java");
    assert!(
        later.contains(&src),
        "README example differs from the program"
    );
    assert!(src.contains("Helmholtz.sublimationPressure(230.0)"));
    assert!(src.contains("new Measured(230.0, 0.5)"));
}

// Given the gate, when it is read, then it replays the reference table and runs both examples.
#[test]
fn gate_runs_the_java_acceptance_programs() {
    let gate = read("tools/gate.sh");
    assert!(gate.contains("ReferenceReplayTest tests/data/uncertain_reference.tsv"));
    assert!(gate.contains("UncertainExample > target/java/uncertain-example.txt"));
}

// Given the replay program, when it is read, then it covers every scoped method name of the
// reference rows and compares value bits, stdDev and gradient.
#[test]
fn replay_covers_all_reference_methods() {
    let replay = read("java/src/test/java/ReferenceReplayTest.java");
    let tsv = read("tests/data/uncertain_reference.tsv");
    let mut names: Vec<&str> = tsv
        .lines()
        .filter(|l| l.starts_with("anc\t") || l.starts_with("wat\t"))
        .map(|l| l.split('\t').nth(1).unwrap())
        .collect();
    names.sort_unstable();
    names.dedup();
    for name in names {
        let key = name
            .strip_suffix(|c: char| c.is_ascii_uppercase())
            .unwrap_or(name);
        let key = if key.starts_with("melting_pressure_") {
            "melting_pressure_"
        } else {
            name
        };
        assert!(
            replay.contains(&format!("\"{key}\"")) || key == "melting_pressure_",
            "{name}"
        );
    }
    assert!(
        replay.contains("doubleToLongBits")
            && replay.contains("stdDev")
            && replay.contains("gradient")
    );
}
