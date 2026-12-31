//! Given/When/Then checks of the release workflows: each program is installed before use, each
//! `$LIB_` name is defined, and each Java job has the setup-java step. The workflow folder is
//! absent from the unpacked crate file; then the tests print a message and pass.

use std::fs;
use std::path::{Path, PathBuf};

fn workflow_dir() -> Option<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if dir.is_dir() {
        Some(dir)
    } else {
        println!("no .github/workflows folder here; check skipped");
        None
    }
}

fn workflows() -> Vec<(String, String)> {
    let Some(dir) = workflow_dir() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "yml") {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            out.push((name, fs::read_to_string(&path).unwrap()));
        }
    }
    out.sort();
    out
}

/// Split a workflow into (job name, job text) at the two-space-indented keys under `jobs:`.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_key = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim_start().starts_with('#');
        if is_key {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn code_lines(job: &str) -> Vec<&str> {
    job.lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .collect()
}

fn first_line_with(job: &str, needle: &str) -> Option<usize> {
    code_lines(job).iter().position(|l| l.contains(needle))
}

#[test]
fn every_lib_name_that_is_used_is_defined() {
    for (name, text) in workflows() {
        let mut used = Vec::new();
        let mut defined = Vec::new();
        for line in text.lines().filter(|l| !l.trim_start().starts_with('#')) {
            let mut rest = line;
            while let Some(i) = rest.find("LIB_") {
                let tail = &rest[i..];
                let len = tail
                    .find(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))
                    .unwrap_or(tail.len());
                let word = &tail[..len];
                let before_ok = i == 0 || !rest.as_bytes()[i - 1].is_ascii_alphanumeric();
                if before_ok && len > 4 {
                    if tail[len..].starts_with(':') && line.trim_start().starts_with(word) {
                        defined.push(word.to_string());
                    } else {
                        used.push(word.to_string());
                    }
                }
                rest = &tail[len.max(1)..];
            }
        }
        for word in used {
            assert!(
                defined.contains(&word),
                "{name}: {word} is used but not defined"
            );
        }
    }
}

#[test]
fn cpanm_jobs_install_it_with_perl5lib_first() {
    for (name, text) in workflows() {
        for (job, body) in jobs(&text) {
            let Some(call) = code_lines(&body)
                .iter()
                .position(|l| l.contains("run: cpanm ") || l.trim_start().starts_with("cpanm "))
            else {
                continue;
            };
            let install = first_line_with(&body, "apt-get install -y cpanminus")
                .unwrap_or_else(|| panic!("{name}/{job}: cpanm is not installed"));
            assert!(
                install < call,
                "{name}/{job}: cpanm installed after its use"
            );
            assert!(
                body.contains("PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\""),
                "{name}/{job}: no PERL5LIB"
            );
            assert!(
                body.contains("$HOME/perl5/bin\" >> \"$GITHUB_PATH\""),
                "{name}/{job}: no PATH"
            );
        }
    }
}

#[test]
fn pytest_jobs_install_it_first() {
    for (name, text) in workflows() {
        for (job, body) in jobs(&text) {
            let lines = code_lines(&body);
            let Some(call) = lines
                .iter()
                .position(|l| l.contains("-m pytest") || l.trim_start().starts_with("pytest "))
            else {
                continue;
            };
            let install = lines
                .iter()
                .position(|l| l.contains("pip install") && l.contains("pytest"))
                .unwrap_or_else(|| panic!("{name}/{job}: pytest is not installed"));
            assert!(
                install <= call,
                "{name}/{job}: pytest installed after its use"
            );
        }
    }
}

#[test]
fn java_jobs_have_setup_java_and_no_machine_java_search() {
    for (name, text) in workflows() {
        assert!(!text.contains("JAVA_HOME_"), "{name}: names a machine Java");
        for (job, body) in jobs(&text) {
            let lines = code_lines(&body);
            let uses = lines.iter().position(|l| {
                let t = l
                    .trim_start()
                    .trim_start_matches("- ")
                    .trim_start()
                    .trim_start_matches("run: ");
                ["javac ", "java ", "mvn ", "bash java/ci.sh replay"]
                    .iter()
                    .any(|p| t.starts_with(p))
                    || t.contains("java/ci.sh replay")
            });
            let Some(uses) = uses else { continue };
            let setup = lines
                .iter()
                .position(|l| {
                    l.contains("actions/setup-java@b6effb05e454b25005698d916606bdc6ffcbf961")
                })
                .unwrap_or_else(|| panic!("{name}/{job}: no setup-java step"));
            assert!(setup < uses, "{name}/{job}: setup-java after first use");
            assert!(body.contains("distribution: temurin") && body.contains("java-version: '25'"));
        }
    }
}

#[test]
fn job_splitter_finds_jobs() {
    let jobs = jobs("name: x\njobs:\n  a:\n    steps: []\n  b:\n    steps: []\n");
    assert_eq!(jobs.len(), 2);
}
