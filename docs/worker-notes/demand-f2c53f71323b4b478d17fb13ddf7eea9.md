Implement and verify the shared language lint script within the assigned checkout.
Read PLAN.md and AGENTS.md, then inspect existing lint and gate coverage.
Keep existing checks strict, add focused Rust behavior tests, and run all language lint.
The full gate is reserved for the factory because it exceeds this session budget.
- 2026-12-31T07:30:54Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-f2c53f71323b4b478d17fb13ddf7eea9.md, tests/language_lint.rs.
Focused Rust tests first failed because tools/lint.sh was absent; implemented the shared entry point and moved independent gate checks.
The isolated tests exposed PATH wrappers for git and grep; use /usr/bin utilities in their private PATH. Hardened lint failure propagation before checking all languages.
All-language lint found an unused R covariance accessor and an Ada search-path requirement. Removed the unused accessor and mirrored the gate GPR_PROJECT_PATH. COBOL sources are free form, matching their existing build commands.
Ada, R, Fortran and COBOL focused lint now passes. Added committed-change selection and early-error regression tests; final full language lint is running with strict failure propagation.
Five new Rust tests pass in 0.58 seconds; existing JavaScript, Ada, version and gate-scope regression tests also pass. Checking the new tests with empty HOME and the crate-package folder guard next.
The isolated script tests pass with an empty HOME and PATH=/usr/bin:/bin; package-mode tests also pass with tools/ absent. Clippy and shell syntax checks pass. Building the C library solely to run affected R package tests.
The C library build and all affected R testthat suites pass. Lint standard v1, its mutation self-test, and rustfmt pass without new exceptions; final language lint has reached MATLAB with no findings so far.
Strict all-language lint detected system ESLint shadowing the gate-managed version. Matched gate PATH precedence so the identical Excel commands use the correct tool; R tests and no_std script tests passed.
Excel lint passes after correcting JavaScript tool precedence; all five script tests remain green. The final complete all-language run is in progress; the full project gate remains assigned to the factory.
Final review: affected Rust tests, empty-HOME test run, no_std mode, package-folder guards, R package suites, lint-standard self-test, rustfmt and shell syntax all pass. Awaiting completion of the all-language lint checks.
All-language verification continues through the compiler and formatting checks; no new source finding has appeared since the Excel tool-path fix.
The sequential check of all 17 folders exceeded the requested three-minute budget. Bounded language checks to two concurrent processes to shorten the full run while keeping resource use limited; rerunning behavior tests and the actual gate part.
The complete sequential lint run passed all 17 language folders. The two-worker gate-part run is being timed; behavior tests also pass again under the requested empty HOME and minimal PATH.
Added concurrent-failure coverage: --all must preserve a C compiler finding while the WebAssembly check succeeds. All 17 language checks previously passed; timing the bounded gate step continues.
Finished: the actual language lint gate part passed all 17 folders in 135 seconds (exit 0). Six behavior tests, empty-HOME/minimal-PATH run, no_std run, package-folder guard, affected R suites, gate regression tests, lint-standard self-test, clippy, rustfmt and shell syntax pass. Full project gate intentionally deferred to the factory as instructed.
