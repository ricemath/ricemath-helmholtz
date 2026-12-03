Reduce the existing optional cgo implementation to the requested 400-line budget.
Preserve the public API, fixture agreement coverage, concurrency checks, and four benchmarks.
Run focused Go tests and the configured project gate; record results here.
Inspected the existing bridge and tests; duplication is in fixture construction and precision dispatch.
Replaced repeated error-position switches with a lookup table; public signatures remain unchanged.
Shared fixture decoding now exercises both precisions through the same table; focused race test started.
- 2026-12-03T00:09:23Z launcher: no commit for 60 s; 300 s elapsed. Files changed so far: docs/go.md, docs/worker-notes/demand-0ed9618ac5ad4682ae30d6ae4ed679de.md, go/cgo/doc.go, go/cgo/helmholtzcgo.go, go/cgo/helmholtzcgo_test.go.
- 2026-12-03T00:10:53Z launcher: no commit for 60 s; 390 s elapsed. Files changed so far: docs/go.md, docs/worker-notes/demand-0ed9618ac5ad4682ae30d6ae4ed679de.md, go/cgo/doc.go, go/cgo/helmholtzcgo.go, go/cgo/helmholtzcgo_test.go.
Consolidated C dispatch and Go signatures into a shared adapter; fixture decoding uses generated case tables only.
- 2026-12-03T00:13:23Z launcher: no commit for 60 s; 540 s elapsed. Files changed so far: docs/go.md, docs/worker-notes/demand-0ed9618ac5ad4682ae30d6ae4ed679de.md, go/cgo/doc.go, go/cgo/helmholtzcgo.go, go/cgo/helmholtzcgo_test.go.
- 2026-12-03T00:14:53Z launcher: no commit for 60 s; 631 s elapsed. Files changed so far: docs/go.md, docs/worker-notes/demand-0ed9618ac5ad4682ae30d6ae4ed679de.md, go/cgo/doc.go, go/cgo/helmholtzcgo.go, go/cgo/helmholtzcgo_test.go.
Focused race tests and lint pass; equal-bit counts are 2829 f64 and 2816 f32. Four benchmarks pass.
The three cgo files now total 400 lines; all 16 numerical functions and both precisions retain fixture agreement coverage. Full gate is running.
Gate passed Rust and C checks, then staticcheck could not write its default cache; rerunning with XDG_CACHE_HOME under /tmp.
Final review: cgo files total 400 lines; fixtures, public signatures, per-call errors, and four benchmarks are retained. Benchmark documentation now includes reflection harness overhead.
Second gate run passed Rust tests in std and no_std modes and continues with the writable caches.
Gate staticcheck and golangci-lint now pass with writable caches; Go race tests, benchmarks, and cross builds are running.
Completed: cgo files total 400 lines. Full tools/gate.sh exits 0 with GATE GREEN, including race tests, all four benchmarks, and five cross builds. Equal-bit rows: 2829 f64 and 2816 f32.
