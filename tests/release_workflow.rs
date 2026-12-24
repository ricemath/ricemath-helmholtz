//! Given/When/Then coverage for the release workflow: trusted publishing with no stored token,
//! and a check job that does not run tools/gate.sh. Reads only the checked-in workflow file.

use std::fs;
use std::path::Path;

fn workflow() -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/release.yml"))
        .unwrap()
}

#[test]
fn release_workflow_has_no_secret_reference() {
    assert!(!workflow().contains("secrets."));
}

#[test]
fn release_workflow_publishes_from_crates_io_environment_with_id_token() {
    let text = workflow();
    assert!(text.contains("environment: crates-io"));
    assert!(text.contains("id-token: write"));
    assert!(text.contains("if: startsWith(github.ref, 'refs/tags/v')"));
    assert!(text.contains("tags: [\"v*\"]"));
}

#[test]
fn release_workflow_check_job_does_not_run_gate() {
    let text = workflow();
    let check_start = text.find("  check:").unwrap();
    let publish_start = text.find("  publish-crate:").unwrap();
    let check_job = &text[check_start..publish_start];
    assert!(!check_job.contains("tools/gate.sh"));
    assert!(check_job.contains("cargo test --workspace --locked --release"));
}
