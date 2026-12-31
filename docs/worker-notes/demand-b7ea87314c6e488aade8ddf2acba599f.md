I will inspect the repository plan and the install-text work already present, then address the reported Rust formatting findings.
I will keep edits within the task paths and avoid the full gate because the task says it is too long for this session.
I will run the focused install-text tests and the applicable formatting check, then record the evidence.
The first format check showed rustfmt differences in tests/install_lines_no_version.rs; cargo fmt --all applied only those formatting changes.
The focused test target passed all 3 tests, and cargo fmt --all --check passed; the full gate was intentionally not run per task instructions.
Final: the working diff is limited to formatting the existing test; no install behavior changes were needed for this lint finding.
