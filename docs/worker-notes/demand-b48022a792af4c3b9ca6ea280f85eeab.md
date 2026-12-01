Implement the crate-root exports and deterministic validation report within the assigned file set.
Read the repository rules and reuse the fixture replay closures without changing fixtures or shared helpers.
Verify the root-import doctest, report bounds and determinism, then run the gate and a report tamper check.
The launcher owns commits; record the tamper result here for the commit message.
CodeGraph status points to this checkout, but its index contains zero files; exploration returned no code. Use direct source reads.
Added the root-import doctest first; it must fail on the missing root exports before implementation.
The root-import doctest failed as expected: 19 passed, 1 failed, with missing root exports.
A minimal required helper include failed Clippy with 53 errors inside protected tests/common/mod.rs (panic and indexing), plus 5 in the disposable probe.
The task explicitly says to stop if the helper include cannot compile unchanged. Removed the probe; completed the independent root exports and request an owner decision on helper lint handling.
Final verification: root-import doctest now passes (20 doctests total); tools/gate.sh exits 0 and ends GATE GREEN, including std/no_std tests and the microcontroller build.
Stopped at the task-required helper-include blocker. NEEDS_OWNER.json recommends a separate helper lint-cleanup prerequisite. Validation report, comparison step, and tamper trial remain unwritten; no fixture or helper changed.
