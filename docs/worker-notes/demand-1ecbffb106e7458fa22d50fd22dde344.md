Implement the authorized sinh/cosh ideal contribution in the named file set.
Read the plan, provenance rules, and nearby implementations before writing code.
Generate reference data, demonstrate a failing Rust test, then implement and run the gate.
Keep existing ideal behavior unchanged and record progress here.
Generated O/X tables; direct sinh overflow at x=800 required the half-argument identity in route X. Added Rust replays and properties; focused test fails because the new API is absent, as expected.
Implemented checked sinh-first summation with q/expm1 formulas and the required spec. All three focused Rust tests pass in both precisions; fixing generator lint findings before the full gate.
First gate reached clippy and found one missing test-statement semicolon; corrected it. Spec and fixture checks passed. Running the complete gate again.
Second gate passed specs, rustdoc structure, clippy, fixture integrity, and all lint checks; cargo test compilation is in progress. Focused replay already passed with 30 values and six errors per precision.
Default-feature Rust tests and doctests passed, and the validation report matches committed measurements. The gate is now checking no_std tests and builds; no further source changes are needed.
Finished: full tools/gate.sh exited successfully with GATE GREEN, including no_std tests, warnings-as-errors documentation, and the microcontroller build. Generated data, focused tests, spec, and implementation are complete; existing validation measurements remain unchanged.
