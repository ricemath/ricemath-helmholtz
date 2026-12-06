I will examine the six assigned modules and existing tests, then add boundary regression tests.
I will preserve production code, fixtures, dependencies, and the existing task scope.
I will check representative mutations, document equivalent cases, and run the declared gate.
Initial mutation run started with two workers under the repository CPU limit; inspecting equality guards and conversion bit fields before adding tests.
Added NaN payload and IEEE tie regression tests; focused Rust test build is running. Most original sign-boundary mutants are guarded by exact-zero returns.
Both new tests pass in under a millisecond. Started the declared gate while the baseline mutation build proceeds; inspecting private coexistence coverage next.
The gate exposed an edition mismatch from standalone rustfmt; reran rustfmt with edition 2024 to preserve production imports. Focused mutation baseline and private regression build continue.
