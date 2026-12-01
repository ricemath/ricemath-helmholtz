I will inspect the derived-state generator, spec checker, and recent gate output to locate retained failures.
I will repair only task-scoped files, preserve generated fixture provenance, and keep the task formulas unchanged.
I will run the focused Rust tests and project gate after edits, then record exact outcomes.
I fixed generator syntax, spec fixture path, and malformed error-row width; Python dependencies were unavailable for regeneration.
Focused state-derived tests pass. Gate stops in clippy because mod common is unused, while its replay helper reads unrelated values.tsv.
The task forbids editing tests/common and fixtures, so this test/gate conflict remains; spec checker and fixture manifest checks pass.
