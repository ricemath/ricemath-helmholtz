Implement the authorized C release workflow and archive documentation.
Read repository rules and current workflow conventions before edits.
Add Rust regression tests first, including unsafe publication and missing pin cases.
Run focused checks and the declared gate without network access.
Read gate and workflow conventions; gate requires macos-15-intel/macOS-15 instead of retired macos-14. Existing C cargo tests cover the new check without gate changes.
Added dependency-free Rust workflow contract and mutation tests first. Preparing staged native C smoke checks, deterministic archive metadata, and tag-only release checks.
Confirmed red tests before implementation. Added five-target workflow, staged C checks, normalized archive metadata, complete-set checksum verification, and prebuilt documentation. Running focused Rust tests and clippy.
Focused tests and clippy pass. Full gate stops at pre-existing gate-prerequisites.mjs OIDC contract failure for unchanged release.yml; that workflow still uses CARGO_REGISTRY_TOKEN. Keeping unrelated publication behavior unchanged and verifying new archive scripts locally.
All C crate tests pass (42 tests, including 3 new contract tests). Added mutation coverage for named-step action pins. Native release compilation is completing before staged archive smoke verification.
Native release build and all-target C clippy pass; repository action-pin and user-page checks pass. Full gate remains blocked by its existing crates.io OIDC assertion, outside this row's file set.
Both staged Unix C link checks passed (235 checks each). Local archive execution found that only python3 is installed here; adjusted workflow to prefer python3 with a python fallback for Windows. Rechecking actual tar/ZIP packing.
Final verification: tar.gz and ZIP contents and repeatability pass after input timestamp changes; generated SHA256SUMS.txt verifies both archives. All 3 workflow tests pass again. Implemented work is complete; full gate cannot reach GATE GREEN because the unchanged release.yml fails the existing OIDC test. No remote actions were run.
