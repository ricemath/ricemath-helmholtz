This attempt addresses the cgo line-budget findings without changing the task plan.
I will inspect existing wrappers and tests, preserve coverage, and reduce added code to 400 lines.
Validation will include focused Go tests, benchmarks, cgo-disabled builds, and the project gate.
The inherited implementation totals 400 cgo lines; paired precision declarations now remove 16 lines without dropping wrappers or tests. CodeGraph has no indexed symbols, so direct reads are used.
Focused cgo race tests pass: 2829 float64 and 2816 float32 rows have equal bits; concurrency checks pass. I removed a one-use helper and shortened the cgo documentation, preserving required content.
The cgo files now total 381 lines; all four benchmarks ran and docs now record this run. The full gate is running; initial fixture, formatting, lint and Rust checks pass.
The gate passed Rust and C checks, then stopped because staticcheck tried to write its read-only default cache. I will rerun with temporary staticcheck and golangci-lint cache directories.
The second gate run uses writable temporary lint caches; no source or fixture changes were needed for the cache failure. Required wrapper and test coverage is unchanged.
Lint rejected paired exported declarations. I restored separate declarations and compacted the internal argument-name table and C dispatch instead; no lint exceptions or coverage changes were added.
Further lint feedback requires the exported declaration comment, which is restored. Cgo source and tests total 383 lines; documentation adds 17 lines. The final gate rerun is in progress.
Final standalone golangci-lint passes with zero issues and cgo race tests pass. An overlapping gate saw the earlier missing-comment version; the final unchanged version now has a fresh gate run.
Fresh final gate is progressing through the unchanged final files; Rust tests and validation report checks pass. Awaiting the remaining Go and cross-build checks.
Complete: final tools/gate.sh exits 0 with GATE GREEN, including race tests, benchmarks and all five cgo-disabled cross builds. Cgo files total 383 lines; 17 added documentation lines bring task files to 400 added lines. Equal-bit counts remain 2829 float64 and 2816 float32.
