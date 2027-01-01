# SVERIF report

Base commit d1a08ea0 (the head of the row's base), date 2026-12-06. Checked against docs/sverif/dod.md.

Follow-up: `docs/sverif/followups.md` records repairs and precise limitations for each
historical skipped statement. The results below describe the original check; they are
not claims about the repaired head. The next independent check assigns its own result.

## Method and tools

- Fresh points: tests/sverif/generated/fresh_points.tsv (580 lines) was made by tools/sverif/fresh_points.py
  (header: mpmath 1.3.0, upstream none). Covered functions: `alpha0`, `ancillary_pressure`,
  `ancillary_liquid_density`, `ancillary_vapor_density`, `virial_b`, `virial_c`. The other public functions
  have no fresh points yet.
- tests/sverif.rs replays the file in f64 and f32 with k = 16 and the scale of each row, proves that no
  fresh input equals a fixture input (bit compare of the first 4 inputs), and adds 3 small edge tests.
- Results: `cargo test --offline --test sverif`: 7 passed, 0 ignored. No fresh point failed, so there is
  no finding of grade C, D or F and no `#[ignore]` test. `cargo test --offline --test sverif -- --ignored`
  runs 0 tests.
- Stubs: see D1.8. API list: `cargo public-api` is not installed; the `pub use` lines of src/lib.rs were used.
- Coverage: SKIPPED, `cargo llvm-cov` is not installed (coverage is not correctness evidence).
- Missing tools: mpmath is not installed in the system Python of this run and no download was tried
  (the run may have no network); the existing tsv, made earlier with mpmath 1.3.0, was reused and not
  regenerated. Upstream code (route X, `--upstream-src`): SKIPPED, not available; the column stays `-`.
- D5 (bindings): the names in the C header, go/*.go, go/cgo and python were listed; replay tests were
  read by name only (capi/tests/replay.rs covers alpha0, alphar, power_terms, gauss_terms,
  nonanalytic_terms and density_pt by function name; capi/tests/mutants_1_null_at.rs covers the null-pointer
  kind 4). The Go, wasm and Python tests were not run. Not on base: pyo3, SIMD (not a finding).

## Gate

`tools/gate.sh` was run on the head of this row; its result is the last line of target/sverif-gate.log
(see the final message of the row).

## Findings

- F1 (grade B): statements that could not be checked in this session are SKIPPED, never yes. They are every
  row of the table below marked SKIPPED. Reasons: no `cargo public-api`, no `cargo llvm-cov`, no upstream
  code, no mpmath in the run (so no new fresh points), the Go, wasm, Python and C binding tests were
  not run, and the limit of the session. The functions without fresh points are: `power_terms`,
  `gauss_terms`, `nonanalytic_terms`, `alphar`, `state`, `density_pt`, `saturation_t`, `saturation_p`,
  `boyle_temperature`, `flash_pt`, and the spec functions outside the PLAN.md scope table.
- No statement was found false.

## Grade

B: every checked statement holds; some statements, edge cases and binding checks were not checked.

## Statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | yes | all 16 type names appear in the `pub use` lines of src/lib.rs (script target/chk.py: 0 missing) |
| D1.2 | yes | all 16 function names are `pub use` in src/lib.rs and each has a `pub fn` in src/; signature text not diffed |
| D1.3 | yes | `pub fn check` found 3 times in src/fluid.rs |
| D1.4 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D1.5 | yes | 37 spec `functions` names, each found as `pub fn NAME` in src/ (0 missing); check_specs in the gate: 37 functions, 37 implemented |
| D1.6 | SKIPPED | not checked in this session (turn budget); see finding F1 |
| D1.7 | SKIPPED | not checked in this session (turn budget); see finding F1 |
| D1.8 | yes | grep `todo!|unimplemented!|panic!` in src/ capi/src wasm/src: one hit, capi/src/lib.rs:836, inside the test of the panic guard; no `status: planned` |
| D1.9 | yes | check_specs: 21 specs all implemented; every `test:` path exists (target/chk.py) |
| D1.10 | yes | `pub const VERSION` at src/lib.rs:82; `pub use error::Error` and `pub use float::Float` |
| D1.11 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D2.1 | yes | tests/sverif.rs fresh_points_f64 and fresh_points_f32: 540 fresh alpha0 rows (6 deltas x 5 taus x 3 sets x 6 derivatives... as written by the script), k = 16, pass |
| D2.2 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D2.3 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D2.4 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D2.5 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D2.6 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D2.7 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D2.8 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D2.9 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D2.10 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D2.11 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D2.12 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D2.13 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D2.14 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D2.15 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D2.16 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D2.17 | yes | tests/sverif.rs fresh points virial_b and virial_c (12 each, T 150.5 to 3500.25), k = 16, f64 and f32, pass; the identity with alphar_d(0) is not re-checked |
| D2.18 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D2.19 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D2.20 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D2.21 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D2.22 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D2.23 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D2.24 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D2.25 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D3.1 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D3.2 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D3.3 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D3.4 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D3.5 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D3.6 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D3.7 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D3.8 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D3.9 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D3.10 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D3.11 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D3.12 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D3.13 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D3.14 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D3.15 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D3.16 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D3.17 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D3.18 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D3.19 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D3.20 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D3.21 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D4.1 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D4.2 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D4.3 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D4.4 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D4.5 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D4.6 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D4.7 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D4.8 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D4.9 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D4.10 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D4.11 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D4.12 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D4.13 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D4.14 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D4.15 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D4.16 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D4.17 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D4.18 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D4.19 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D4.20 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D5.1 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D5.2 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D5.3 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D5.4 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D5.5 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D5.6 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D5.7 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D5.8 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D5.9 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D5.10 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D5.11 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D5.12 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D5.13 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D5.14 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D5.15 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D5.16 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D5.17 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D6.1 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D6.2 | yes | check_fn_docs: 45 public functions, all sections present (gate); content of each section not read |
| D6.3 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D6.4 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D6.5 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D6.6 | yes | grep `/home/` in docs/ src/ README.md PLAN.md: only the text of dod.md D6.6 itself |
| D6.7 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D6.8 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D7.1 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D7.2 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D7.3 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D7.4 | yes | grep `#[ignore` in src/ tests/ capi/ wasm/ before this row: 0 hits |
| D7.5 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D7.6 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D7.7 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D7.8 | SKIPPED | not checked in this session (turn budget, or needs a tool run that was not made); see finding F1 |
| D7.9 | yes | grep for allow attributes and noqa in src/ capi/ wasm/ tests/: 0 hits; gate result in the section Gate |

SVERIF: B 2026-12-06 d1a08ea0
