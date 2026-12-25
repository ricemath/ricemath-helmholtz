//! Release workflow contracts and mutation checks. No network or YAML dependency.

use std::{fs, path::PathBuf};

const RELEASE_IF: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

fn read_repo(path: &str) -> std::io::Result<String> {
    fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(path),
    )
}

fn valid_pins(workflow: &str) -> bool {
    let actions: Vec<_> = workflow
        .lines()
        .filter_map(|line| {
            line.trim()
                .trim_start_matches('-')
                .trim()
                .strip_prefix("uses:")
        })
        .collect();
    !actions.is_empty()
        && actions.iter().all(|action| {
            let Some((_, suffix)) = action.trim().split_once('@') else {
                return false;
            };
            let pin = suffix.split_whitespace().next().unwrap_or_default();
            pin.len() == 40 && pin.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
}

fn release_is_guarded(workflow: &str) -> bool {
    let Some((build, release)) = workflow.split_once("\n  release:\n") else {
        return false;
    };
    release
        .lines()
        .filter(|line| line.starts_with("    if:"))
        .eq([RELEASE_IF])
        && release.contains("    needs: build\n")
        && !build.contains("gh release")
        && !build.contains("contents: write")
}

#[test]
fn given_workflow_when_checked_then_archive_contract_holds() -> std::io::Result<()> {
    let workflow = read_repo(".github/workflows/c-release.yml")?;
    assert!(valid_pins(&workflow));
    assert!(release_is_guarded(&workflow));
    for required in [
        "    tags: ['v*', 'c-v*']",
        "  workflow_dispatch:",
        "permissions:\n  contents: read",
        "      fail-fast: false",
        "sha256sum *.tar.gz *.zip > SHA256SUMS.txt",
        "sha256sum -c SHA256SUMS.txt",
        "gh release view",
        "gh release create",
        "gh release upload",
        "--clobber",
        "GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}",
    ] {
        assert!(workflow.contains(required), "missing {required}");
    }
    for target in TARGETS {
        assert!(workflow.contains(target), "missing {target}");
    }
    Ok(())
}

#[test]
fn given_manual_release_or_unpinned_action_when_checked_then_rejected() -> std::io::Result<()> {
    let workflow = read_repo(".github/workflows/c-release.yml")?;
    assert!(release_is_guarded(&workflow));
    for replacement in [
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
        "",
    ] {
        assert!(!release_is_guarded(
            &workflow.replace(RELEASE_IF, replacement)
        ));
    }
    assert!(valid_pins(&workflow));
    let unpinned = workflow.replace("3d3c42e5aac5ba805825da76410c181273ba90b1", "v7.0.1");
    assert!(!valid_pins(&unpinned));
    assert!(!valid_pins(&workflow.replace(
        "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "      - name: Checkout\n        uses: actions/checkout@v7.0.1",
    )));
    Ok(())
}

#[test]
fn given_c_document_when_read_then_prebuilt_instructions_exist() -> std::io::Result<()> {
    let document = read_repo("docs/c-api.md")?;
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-helmholtz/releases",
        "ricemath-helmholtz-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        assert!(document.contains(required), "missing {required}");
    }
    for target in TARGETS {
        assert!(document.contains(target), "missing {target}");
    }
    Ok(())
}

#[test]
fn given_workflow_when_read_then_ten_archives_with_levels() -> std::io::Result<()> {
    let workflow = read_repo(".github/workflows/c-release.yml")?;
    assert_eq!(workflow.matches("          - target: ").count(), 10);
    assert_eq!(workflow.matches("            level: baseline\n").count(), 6);
    for level in ["x86-64-v3", "x86-64-v4"] {
        assert_eq!(
            workflow
                .matches(&format!("            level: {level}\n"))
                .count(),
            2
        );
        let flags =
            format!("            rustflags: -C target-cpu={level} -C target-feature=-fma\n");
        assert_eq!(workflow.matches(&flags).count(), 2);
    }
    assert!(workflow.contains("os: windows-11-arm"));
    assert!(!workflow.contains("target-cpu=native"));
    assert!(workflow.contains("-arch=$arch -host_arch=$arch"));
    assert!(workflow.contains("VC.Tools.ARM64"));
    assert!(workflow.contains("test \"${#archives[@]}\" -eq 10"));
    assert!(!workflow.contains("-eq 5"));
    assert!(workflow.contains("RICEMATH_HELMHOLTZ_LIB"));
    assert!(workflow.contains("built and not run"));
    let replay = workflow
        .find("Replay the fixture results")
        .unwrap_or(usize::MAX);
    let pack = workflow.find("Pack with stable").unwrap_or(0);
    assert!(replay < pack);
    let document = read_repo("docs/c-api.md")?;
    let normal = document
        .find("Normal archive. Recommended.")
        .unwrap_or(usize::MAX);
    assert!(normal < document.find("-x86-64-v3` |").unwrap_or(0));
    Ok(())
}
