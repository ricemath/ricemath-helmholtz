Continue the existing uncertainty implementation and resolve the retained review failures.
Read the repository plan and rules, then inspect documentation checks and the XLL prerequisite regression.
Make the smallest scoped fixes and run focused tests; the full gate is reserved for factory validation.
Preserve the existing numerical implementation and acceptance criteria.
The XLL prerequisite regression passes unchanged (101 Node tests); both static-libgcc flags are present. The initial mw-test Rust invocation failed in affected-test selection, so the requested test files are now running with --full.
Documentation and uncertainty tests pass unchanged; bibliography, number-form completeness, and page checks pass. All 36 requested names already have a measured form or a recorded reason. Checking README, verification, uncertainty docs, and C API coverage; the C API check needs its workspace package selected explicitly.
