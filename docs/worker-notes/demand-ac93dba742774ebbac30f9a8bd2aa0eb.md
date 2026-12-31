I will verify the retained Excel ESLint gate finding against the declared base.
I will restore the required gate command without weakening other checks.
I will run focused lint and regression tests; the full gate is reserved for factory validation.
Confirmed that Excel ESLint runs in tools/lint.sh but its explicit gate command is absent; added a regression test before restoring that command.
The regression test failed on the missing gate call as expected; restored the exact ESLint invocation and started all-language lint. mw-test cannot collect Rust tests (--collect-only is rejected by cargo), so focused validation uses cargo directly.
All seven focused Rust tests pass, including under empty HOME and PATH=/usr/bin:/bin; focused clippy and syntax/format checks pass. Packaged-crate validation and standalone language lint remain in progress.
Packaged-crate tests pass with the required missing-tools guard; the restored ESLint command passes. Removed the unused patch entry that cargo package generated in Cargo.lock. All-language lint has passed capi, wasm, go and ada so far.
Gate-scope regression and all three JavaScript gate tests pass. Kept the restored ESLint invocation at its original position between the Excel functions.json and manifest checks; standalone lint continues without findings.
Standalone lint passed MATLAB and Excel as well; remaining language folders are still running. The full gate is intentionally not run in this session, per the factory-only validation instruction.
Final: sh tools/lint.sh --all completed with exit 0 for every language. The retained Excel gate finding is fixed and covered by a passing regression; focused Rust, restricted-environment, packaged-crate, clippy, shell syntax, and formatting checks pass. Full gate remains for factory execution.
