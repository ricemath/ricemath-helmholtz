Implement optional cgo bindings for the existing C ABI without changing pure Go or core code.
Write fixture agreement, error isolation, and benchmark tests before the implementation.
Validate the static-library integration, cgo-disabled builds, and the declared project gate.
- 2026-12-02T23:54:47Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-0ed9618ac5ad4682ae30d6ae4ed679de.md.
Read the ABI, pure Go signatures, fixtures, and gate; CodeGraph has no indexed symbols. Wrote both-precision fixture tests and concurrent error tests first.
- 2026-12-02T23:56:47Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-0ed9618ac5ad4682ae30d6ae4ed679de.md, go/cgo/helmholtzcgo_test.go.
Implemented all 32 wrappers through pointer-free numeric buffers and C stack structs, avoiding unsafe and per-thread state. Next: format, build, and replay fixtures.
The initial tests failed before wrappers existed as required. First compiled bridge exposed a C macro parameter collision with the entropy field; corrected the macro and cached immutable case data for fast replay.
Both precision replays passed in 0.27 seconds, covering all 16 numerical functions and every reference row. Consolidating duplicate C marshaling code to stay below the size limit.
Race tests passed. Correct coverage is 6,685 rows (3,390 f64 and 3,295 f32), with 5,665 equal-bit successful rows. Lint found unkeyed imported literals and a long replay dispatcher; corrected both without exceptions.
Documented static-library setup, precision coverage, pure-Go-only APIs, term limits, and a measured four-benchmark run. Next: run the full declared gate with a writable lint cache.
Focused lint reports zero issues; race tests including boundary checks pass, and CGO_ENABLED=0 host build passes. Full gate has passed fixture integrity, lint, and initial Rust tests; remaining checks are running.
Full gate reached Go staticcheck after passing Rust and C checks, then stopped because its default cache is read-only. Rerunning the unchanged gate with XDG_CACHE_HOME and the lint cache under /tmp.
The final change remains below 800 added lines including documentation and this required note. Scope is the three cgo files, docs/go.md, and this required worker note; the repeated gate is progressing with writable caches.
Full Go lint and race suites passed; cgo tests completed in 1.954 seconds with race detection, and all four benchmarks ran. The gate is finishing its five cgo-disabled cross builds.
COMPLETE: tools/gate.sh exited 0 with final line GATE GREEN, including all five cross builds. Agreement covers 6,685 rows; 5,665 successful rows have equal bits (2,839 f64 and 2,826 f32). No fixture, core, gate, or dependency changes.
