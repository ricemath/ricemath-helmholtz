Implement Python state, saturation, flash, and virial wrappers using the existing ctypes factory.
Read the plan, provenance, and binding interfaces before changing the authorized files.
Add missing C exports only where required, and verify Python results against Rust core output.
Run focused binding tests, configured lint checks, and the repository gate.
- 2026-12-03T15:27:09Z launcher: no commit for 62 s; 92 s elapsed. Files changed so far: docs/worker-notes/demand-4d69da7beb8b42b7a8eb3fc07aaa6c12.md.

Added eleven missing C exports per precision and recursive immutable result conversion; the initial replay test exposed the old fixed public-name assertion, now adjusted for the expanded set.
Python replay suite passed (220 tests); added C smoke calls, documented the new result layouts, and updated only fixed export/name assertions in existing tests. Running the complete gate next.
Full gate started; reduced duplicate dispatch and initialization code to keep the change within the requested size while retaining explicit C layouts and tests.
C lint caught typedef/function name collisions; renamed the new result structs with Values suffixes and regenerated the header. Wrapper selection now derives directly from fallible prototypes, removing duplicate name lists.
Expanded reference selection to cover single- and two-phase density results and present/absent flash quality. Rust tests and doctests passed in the gate; final formatting and lint checks remain green.
- 2026-12-03T15:34:14Z launcher: no commit for 60 s; 517 s elapsed. Files changed so far: capi/include/ricemath_helmholtz.h, capi/src/lib.rs, capi/tests/smoke.c, docs/c-api.md, docs/worker-notes/demand-4d69da7beb8b42b7a8eb3fc07aaa6c12.md, python/ricemath_helmholtz/__init__.pyi, python/ricemath_helmholtz/_functions.py, python/tests/test_part1.py, python/tests/test_part2.py, wasm/src/lib.rs.
Final Python suite: 232 passed in 2.12 s; configured lint, format, generated-header check, and final workspace clippy passed. Full gate passed std/no_std Rust tests, docs, and the microcontroller core build; C and language integration checks continue.
C smoke passed all 235 checks and the microcontroller C static library built successfully. The gate is checking WebAssembly and remaining language integrations.
- 2026-12-03T15:37:16Z launcher: no commit for 60 s; 698 s elapsed. Files changed so far: capi/include/ricemath_helmholtz.h, capi/src/lib.rs, capi/tests/smoke.c, docs/c-api.md, docs/worker-notes/demand-4d69da7beb8b42b7a8eb3fc07aaa6c12.md, python/ricemath_helmholtz/__init__.pyi, python/ricemath_helmholtz/_functions.py, python/tests/test_part1.py, python/tests/test_part2.py, wasm/src/lib.rs.
WebAssembly replay passed all 12,056 reference rows with equal bits; Go integration checks are running before the gate's final Python steps.
The gate stopped at Go staticcheck because its default external cache is read-only; rerunning with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/ to keep cache writes inside the checkout.
- 2026-12-03T15:39:17Z launcher: no commit for 60 s; 819 s elapsed. Files changed so far: capi/include/ricemath_helmholtz.h, capi/src/lib.rs, capi/tests/smoke.c, docs/c-api.md, docs/worker-notes/demand-4d69da7beb8b42b7a8eb3fc07aaa6c12.md, python/ricemath_helmholtz/__init__.pyi, python/ricemath_helmholtz/_functions.py, python/tests/test_part1.py, python/tests/test_part2.py, wasm/src/lib.rs.
The cache-adjusted gate rerun passed clippy, C lint, and all standard Rust tests again; it is continuing through report validation and no_std checks with warm build artifacts.
- 2026-12-03T15:40:49Z launcher: no commit for 60 s; 912 s elapsed. Files changed so far: capi/include/ricemath_helmholtz.h, capi/src/lib.rs, capi/tests/smoke.c, docs/c-api.md, docs/worker-notes/demand-4d69da7beb8b42b7a8eb3fc07aaa6c12.md, python/ricemath_helmholtz/__init__.pyi, python/ricemath_helmholtz/_functions.py, python/tests/test_part1.py, python/tests/test_part2.py, wasm/src/lib.rs.
Writable cache resolved Go staticcheck and golangci-lint (0 issues). Race-detector tests, benchmarks, cross-builds, and final Python checks are the remaining gate steps.
