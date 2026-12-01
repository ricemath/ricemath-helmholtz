Task: repair public function documentation lint failures.
Plan: inspect the checker and both affected functions; add the required usage, example and related API sections.
Keep runtime behavior, fixtures, dependencies and public signatures unchanged.
Validate with the existing failing check, affected Rust tests and the declared project gate.
Inspection: merged virial inversion docs already have all required sections; state_derived and StateDerived::to_array still need sections. CodeGraph reports the checkout path but has no indexed symbols; inspected the named files directly.
Reproduced failure: fn_docs_check had 9 passes and one failure naming state_derived and StateDerived::to_array. Added their missing rustdoc sections with executable examples; focused Rust and documentation tests are running.
Focused validation passed: 10 documentation-check tests, 6 state tests, 3 derived-state tests, 2 virial derivative tests and 4 state doctests. Full declared gate is running; fixture, spec, rustdoc-section and formatting checks passed.
Gate progress: all lint checks, workspace Rust tests, 34 doctests and deterministic validation-report comparison passed; no-default-features validation is running. No runtime changes were required.
Complete: tools/gate.sh exited successfully with GATE GREEN, including workspace tests, no-default-features tests, all 34 doctests in both modes, warnings-as-errors rustdoc, validation report comparison and the microcontroller no_std build. Changes are limited to state rustdoc and this required work record.
