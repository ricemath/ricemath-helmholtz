# SVERIF follow-ups

Each finding of docs/sverif/report.md has a state here. `repaired` needs a test or a command. A finding that
this repository cannot close says why. No grade is written here: the next check writes it.

## F1 (grade B): statements marked SKIPPED

| Part | State | Proof or reason |
|---|---|---|
| Fresh points for `alpha0`, `ancillary_*`, `virial_b`, `virial_c` | repaired (already) | `cargo test --offline --test sverif`: 7 passed, 0 ignored |
| D1.8 no stub, no `status: planned` | repaired | grep `todo!\|unimplemented!` in src/ capi/src wasm/src: 0 hits; grep `status: planned` spec/: 0 hits |
| D7.4 `#[ignore]` has a reason | repaired | two `#[ignore]` in tests/ (tests/plain_api_write.rs, tests/docs_functions.rs), both with a reason string; neither test passes by default on purpose (one writes a file, one needs HTTPS), so neither is removed |
| D7.9 no `#[allow]`, no `noqa` | repaired | grep in src/ capi/ wasm/ tests/: 0 hits |
| D6.6 no home path | repaired | grep `/home/` in docs/ src/ README.md PLAN.md, outside dod.md itself: 0 hits |
| Fresh points for `power_terms`, `gauss_terms`, `nonanalytic_terms`, `alphar`, `state`, `density_pt`, `saturation_t`, `saturation_p`, `boyle_temperature`, `flash_pt` | open | needs new generator code in tools/sverif/fresh_points.py and replay code in tests/sverif.rs for each function; not written in this session. The next task must add them in small groups |
| D2.25 upstream comparison | cannot be closed here | CoolProp and `thermo` are not read and not installed (PROVENANCE.md); the report line is `SKIPPED: upstream not available` |
| Coverage (`cargo llvm-cov`) | open | the tool is present on this machine but the run is too long for this session; coverage is not correctness evidence |
| `cargo public-api` list | cannot be closed here | the tool is not installed; the `pub use` lines of src/lib.rs are the fallback |
| D5 binding replays (Go cgo, wasm, Python, C) | open | not run in this session; the whole gate runs the binding steps. The next check must read the gate log of each step |
| Other SKIPPED rows of the report (D1 to D4) | open | not re-checked one by one in this session |

No code was wrong in this session, so no code and no change log line changed.
