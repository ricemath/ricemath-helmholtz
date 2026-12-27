//! Checks that each wheel job of the release workflow stages the licence files before `maturin build`
//! and checks its wheels before the upload. The workflow text is read from the repository, and the
//! checks are also shown to refuse a changed copy of the text.

const WHEELS: &str = include_str!("../.github/workflows/wheels.yml");
const STAGE: &str = "tools/python/stage_licences.sh";
const CHECK: &str = "tools/python/check_wheel_licences.py";

/// Splits the text into the steps of a job: a step starts at a line of the form `      - `.
fn steps(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        if line.starts_with("      - ") {
            out.push(String::new());
        }
        if let Some(current) = out.last_mut() {
            current.push_str(line);
            current.push('\n');
        }
    }
    out
}

/// Splits the workflow into its jobs: a job starts at a line with two spaces, a name and a colon.
fn jobs(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        let is_job = line.len() > 2
            && line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && line
                .trim()
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == ':');
        if is_job {
            out.push(String::new());
        }
        if let Some(current) = out.last_mut() {
            current.push_str(line);
            current.push('\n');
        }
    }
    out
}

/// Returns one problem for each step that runs `maturin build` without a stage call before it.
fn unstaged_builds(text: &str) -> Vec<String> {
    let mut problems = Vec::new();
    for (index, step) in steps(text).iter().enumerate() {
        let Some(build) = step.find("maturin build") else {
            continue;
        };
        match step.find(STAGE) {
            Some(stage) if stage < build => {}
            _ => problems.push(format!(
                "step {index} runs maturin build without {STAGE} before it"
            )),
        }
    }
    problems
}

/// Returns one problem for each job that builds wheels and does not check them before its upload.
fn unchecked_wheel_jobs(text: &str) -> Vec<String> {
    let mut problems = Vec::new();
    for job in jobs(text) {
        if !job.contains("maturin build") {
            continue;
        }
        let name = job.lines().next().unwrap_or("").trim().to_string();
        let upload = job.find("upload-artifact").unwrap_or(job.len());
        match job.find(CHECK) {
            Some(check) if check < upload => {}
            _ => problems.push(format!(
                "job '{name}' builds wheels without {CHECK} before its upload"
            )),
        }
    }
    problems
}

#[test]
fn every_maturin_build_step_stages_the_licence_files_first() {
    let problems = unstaged_builds(WHEELS);
    assert!(problems.is_empty(), "{problems:?}");
    // Three build steps (Linux container, macOS and Windows, free-threaded) must be found.
    let builds = steps(WHEELS)
        .iter()
        .filter(|s| s.contains("maturin build"))
        .count();
    assert_eq!(
        builds, 3,
        "the workflow has a different number of maturin build steps"
    );
}

#[test]
fn every_wheel_job_checks_its_wheels_before_the_upload() {
    let problems = unchecked_wheel_jobs(WHEELS);
    assert!(problems.is_empty(), "{problems:?}");
    // The source package job builds with `maturin sdist`, so it is not a wheel job.
    assert!(
        !jobs(WHEELS)
            .iter()
            .any(|j| j.contains("maturin sdist") && j.contains(CHECK))
    );
}

#[test]
fn a_step_that_drops_the_stage_call_is_refused() {
    let changed = WHEELS.replacen(&format!("sh {STAGE}\n"), "", 1);
    assert_ne!(changed, WHEELS, "the mutation must change the text");
    let problems = unstaged_builds(&changed);
    assert_eq!(problems.len(), 1, "{problems:?}");
}

#[test]
fn a_wheel_job_that_drops_the_check_is_refused() {
    // Every call of the check is renamed, so each wheel job (the wheels job and the free-threaded job) loses it.
    let changed = WHEELS.replace(CHECK, "tools/python/renamed_check.py");
    assert_ne!(changed, WHEELS, "the mutation must change the text");
    let problems = unchecked_wheel_jobs(&changed);
    assert_eq!(problems.len(), 2, "{problems:?}");
}

#[test]
fn a_stage_call_after_the_build_is_refused() {
    // Moving the call after the build keeps the text but not the order: the build runs first.
    let stage_line = format!("sh {STAGE}\n");
    let changed = WHEELS.replacen(&stage_line, "", 1).replacen(
        "python -m maturin build --release --locked --out ../wheelhouse\n",
        &format!("python -m maturin build --release --locked --out ../wheelhouse\n{stage_line}"),
        1,
    );
    assert_ne!(changed, WHEELS, "the mutation must change the text");
    assert_eq!(unstaged_builds(&changed).len(), 1);
}
