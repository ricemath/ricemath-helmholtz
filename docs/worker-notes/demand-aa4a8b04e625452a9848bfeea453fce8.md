Implement the MATLAB error forms and complete fixture replay within the three named MATLAB files.
Read the repository plan and provenance before consulting existing binding and replay code.
Write error tests first, verify they fail, then implement and run focused tests and the project gate.
Record replay counts, timing, and any environment limitations here for the launcher commit.
Confirmed generated wrappers expose one output and generated MEX calls pass NULL for detail; wrote public-wrapper regression tests before implementation.
Focused Octave regression confirms the public wrapper rejects two outputs before calling the gateway; building the C library to confirm the one-output message failure with the real MEX.
Compiled the real MEX: both regression tests fail in 0.097 seconds (two outputs rejected; one output reports only code 769). Recorded the protected-path decision in NEEDS_OWNER.json; full gate is running.
- 2026-12-06T20:32:21Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: docs/worker-notes/demand-aa4a8b04e625452a9848bfeea453fce8.md, matlab/tests/test_errors.m.
MATLAB style/lint/metrics pass for the new test. The full gate has passed its initial checks and is running the existing Rust suites; no protected source file has been changed.
- 2026-12-06T20:33:54Z launcher: no commit for 60 s; 275 s elapsed. Files changed so far: docs/worker-notes/demand-aa4a8b04e625452a9848bfeea453fce8.md, matlab/tests/test_errors.m.
Gate continues through existing project checks; implementation remains paused for the protected gateway/wrapper prerequisite.
Gate continues through existing project checks; implementation remains paused for the protected gateway/wrapper prerequisite.
Gate continues through existing project checks; implementation remains paused for the protected gateway/wrapper prerequisite.
Gate continues through existing project checks; implementation remains paused for the protected gateway/wrapper prerequisite.
Gate continues through existing project checks; implementation remains paused for the protected gateway/wrapper prerequisite.
Gate continues through existing project checks; implementation remains paused for the protected gateway/wrapper prerequisite.
Gate continues through existing project checks; implementation remains paused for the protected gateway/wrapper prerequisite.
Gate continues through existing project checks; implementation remains paused for the protected gateway/wrapper prerequisite.
Gate remains active in the existing binding checks; no production-code changes while awaiting owner scope decision.
Gate remains active in the existing binding checks; no production-code changes while awaiting owner scope decision.
Gate remains active in the existing binding checks; no production-code changes while awaiting owner scope decision.
Gate exited 1 before MATLAB: staticcheck could not write its cache on the read-only filesystem. Earlier Rust, no_std, embedded, C, and WebAssembly checks passed; WebAssembly replay covered 12056 rows.
Stopped pending the owner decision in NEEDS_OWNER.json. Two focused MATLAB regression tests are written and fail in 0.097 seconds; MATLAB replay and production error handling remain unwritten because the necessary generator/generated/MEX paths are protected. No GATE GREEN was obtained.
