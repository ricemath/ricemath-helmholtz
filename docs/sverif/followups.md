# SVERIF follow-ups

This document disposes of the historical report findings; it does not assign a grade or
replace an independent recheck. `repaired` means evidence was added or an unsupported
sentence was replaced by the bounded statement in its row. It does **not** turn every
historical SKIPPED into a numerical yes. Original definitions and the historical report
are preserved so that differences remain visible.

## F1: independent fresh points and comparison bounds

`python3 -I tools/sverif/fresh_points.py --date 2026-12-31` produces 1,379 rows
for all 16 functions in the original PLAN scope. The original six families remain; new
families are power_terms, gauss_terms, nonanalytic_terms, alphar, state, density_pt,
saturation_t, saturation_p, boyle_temperature and flash_pt. Inputs are f32-exact;
`tests/sverif.rs::fresh_points_are_not_fixture_rows` compares all seven input columns.
The generator uses the repository oracle at 60 digits and independently differentiated
values at 110 digits for the added terms and states. Solver reference roots satisfy
independent pressure or coexistence residuals. Flash reference rows include density,
phase and all 13 state fields; the field scale propagates root noise through its slope. No crate code makes reference values.

The per-function k remains 16, 32/64 for Gaussian terms, and 128/256 for nonanalytic
terms and states (f64/f32). Scales use term magnitudes, state formula magnitudes, or
inverse-Jacobian propagated evaluation noise, as appropriate. Gaussian tail scales also
include `sum(abs(term_derivative) * (eta*(delta-epsilon)^2 + beta*(tau-gamma)^2))`:
rounding the exponent gives an absolute argument error that exp propagates into relative
output error. Without that term two new tiny Gaussian derivatives exceeded 32 eps of
their magnitudes. This corrects the new reference bound, not the library formula or
any existing fixture tolerance. f32 scales below 1e-30 are excluded by the documented
underflow rule. Sampled grids are evidence for those samples, not global error guarantees.

The new tests `fresh_points_cover_the_scope` and `every_skipped_statement_has_a_followup`
prevent a return to six-family coverage or the former catch-all follow-up. The latter
failed on the retained document before the statement rows below were written.

## F1: statement-by-statement disposition

Commands and test files below are focused checks. Execution results are recorded after
the table; where the text corrects a claim, it states exactly what remains unproved.

| Id | State | Proof or reason |
|---|---|---|
| D1.4 | repaired | tests/number_forms.rs and the f64/f32 replay tests in each module compile both precisions. This does not assert every newer API is generic: number forms also include concrete wrappers. |
| D1.6 | repaired | Documentation correction: the PLAN.md scope table describes the seed. Implemented extensions have their own spec and tests (flash_ph, flash_quality, flash_trho, saturation_auto, critical, double_exp, sinh_cosh, ancillary_slopes, state_derived, vaporization, saturation_slopes, virial_dt). |
| D1.7 | repaired | Documentation correction: the current src/lib.rs exports mixtures, water transport and water melting. The historical scope cuts are not a current absence claim; real-fluid EOS coefficient sets remain caller inputs. |
| D1.11 | repaired | tools/check_fixtures.py checks the generated made-up cases and their oracle source hashes. Water transport and ice correlations are not fluid EOS coefficient sets; see PROVENANCE.md for their separately recorded sources. |
| D2.2 | repaired | tests/sverif.rs fresh alpha0 replay now includes theta*tau about 1e-12 through 2000, checked by independent differentiation; tests/ideal.rs::planck_einstein_limits adds asymptotic limits. Sampled checks do not establish a uniform relative bound over all real inputs. |
| D2.3 | repaired | tests/sverif.rs::fresh_points_f64 and fresh_points_f32 replay new power-term derivatives, including delta zero; the generator checks route O against value-only route S differentiation. |
| D2.4 | repaired | tests/sverif.rs::fresh_points_f64 and fresh_points_f32 replay new Gaussian derivatives. See the conditioning bound below: k is unchanged; the new-point scale includes exponential argument error. |
| D2.5 | repaired | tests/sverif.rs fresh replay includes the nearest selected f32-exact neighbour above delta=1 and tau approximately 1.0001; route S checks all six derivatives. A decimal offset below one f32 ulp cannot be represented in f32. |
| D2.6 | repaired | tests/sverif.rs fresh replay checks the independent residual values; tests/residual.rs::alphar_is_the_sum_of_the_kinds checks the fixed sum order. |
| D2.7 | repaired | tests/double_exp.rs::replay_f64 and replay_f32 check independently generated tests/data rows. These are additional reference rows, not newly drawn points in this repair. |
| D2.8 | repaired | tests/sinh_cosh.rs::replay_f64 and replay_f32 check independent reference rows. These rows predate this repair; no additional fresh hyperbolic grid is claimed. |
| D2.9 | repaired | tests/sverif.rs fresh replay checks all 13 state outputs at stable new inputs, with dimensional-energy route S. Unstable candidates are not value rows. The grid is documented below, rather than claimed to exhaust the domain. |
| D2.10 | repaired | tests/state_derived.rs::replay_f64, replay_f32 and dilute_limits_and_identities check the independent derived-property references and identities; the reference grid predates this repair. |
| D2.11 | repaired | tests/sverif.rs fresh density replay checks liquid, vapor and stable roots. Oracle roots come from a pressure scan and are checked by dimensional-energy pressure residuals. |
| D2.12 | repaired | tests/sverif.rs fresh saturation_t replay covers both made-up fluids at T/Tc 0.637, 0.873 and 0.9937. Route S checks equal pressure and Gibbs energy; scales propagate the inverse Jacobian noise. |
| D2.13 | repaired | tests/sverif.rs fresh saturation_p replay checks all three outputs at rounded fresh pressures using independent coexistence equations and the oracle 3-by-3 Jacobian scale. |
| D2.14 | repaired | tests/vaporization.rs and tests/saturation_slopes.rs replay independent reference rows; saturation_slopes::signs_and_central_differences checks slopes. Those reference rows predate this repair. |
| D2.15 | repaired | tests/sverif.rs replays fresh values for the three ancillaries; tests/ancillary_slopes.rs::oracle_and_route_x_f64_and_f32 checks the slope and tension references. No new slope grid is claimed. |
| D2.16 | repaired | tests/saturation_auto.rs::replay_f64, replay_f32 and inversion_input_checks_and_lower_endpoint check inversion and automatic starts against generated references. |
| D2.18 | repaired | tests/sverif.rs replays fresh Boyle brackets; tests/virial_dt.rs::oracle_replay_f64_and_f32 and derivative_matches_central_difference_and_inversion_zeroes_mu check independently generated derivative and inversion references. |
| D2.19 | repaired | tests/sverif.rs fresh flash replay checks stable density on liquid, vapor and supercritical inputs; tests/flash.rs checks phase labels and state-pressure closure. All 13 fresh flash state fields and the phase label are separately compared; state scales propagate density-root noise through the local output slope. |
| D2.20 | repaired | tests/flash_quality.rs::reference_rows and thermodynamic_round_trips check generated references and the mixture conservation laws in both precisions. |
| D2.21 | repaired | tests/flash_ph.rs::reference_rows, single_phase_round_trip and coexistence_endpoints_and_interior check caloric closure and endpoint clamping; existing reference rows are independent oracle values. |
| D2.22 | repaired | tests/flash_trho.rs::reference_rows and thermodynamic_properties check independent references, single-phase selection and quality through the volume rule. |
| D2.23 | repaired | tests/critical.rs::replay_f64 and replay_f32 check independent spinodal references; its property checks evaluate zero pressure slope and ordered coexistence densities. |
| D2.24 | repaired | tests/ancillary_slopes.rs::oracle_and_route_x_f64_and_f32 checks generated surface-tension values and derivatives against route O and X; those references predate the repair. |
| D2.25 | cannot close here | Upstream not available: PROVENANCE.md forbids reading unapproved EOS library data/code, no authorized local upstream is supplied, and this session is offline. Route S is independent mathematics, not an upstream-library comparison. |
| D3.1 | repaired | tests/edge_inputs.rs sweeps f64 special arguments. This is sampled no-panic coverage; a Debug check for NaN is not a proof of every finite field. Single-phase PxFlash quality is intentionally NaN by the ABI. |
| D3.2 | repaired | tests/float.rs, tests/residual.rs::replay_f32 and the other module f32 replays exercise f32 limits. The existing edge_inputs sweep is f64 only; no exhaustive f32 sweep of every public API is claimed. |
| D3.3 | repaired | Input-order tests in tests/ideal.rs, tests/residual.rs, tests/state.rs, tests/saturation.rs and tests/saturation_p.rs check paired invalid inputs and fluid-before-scalar validation. |
| D3.4 | repaired | tests/sverif.rs::coefficient_and_fluid_boundaries and tests/residual.rs::input_checks_and_the_critical_point_of_a_term exercise coefficient and fluid boundaries. These are mathematical-domain checks, not real-fluid validity checks. |
| D3.5 | repaired | tests/residual.rs::limits_and_differences and input_checks_and_the_critical_point_of_a_term cover residual zero-density limits and rejected negative density or nonpositive tau. |
| D3.6 | repaired | tests/residual.rs::input_checks_and_the_critical_point_of_a_term checks the exact singular point; the fresh nonanalytic replay supplies finite nearby values in both precisions. |
| D3.7 | repaired | tests/ideal.rs::input_checks rejects delta zero and invalid tau with the first argument named; alpha0 has a logarithmic density term. |
| D3.8 | repaired | tests/ancillary.rs, tests/saturation.rs::input_checks_in_signature_order and tests/saturation_p.rs cover critical endpoints and out-of-domain calls. See their explicit endpoint cases, not a universal range extrapolation. |
| D3.9 | repaired | tests/sverif.rs::ancillary_at_critical_is_critical_value and tests/ancillary.rs cover ancillary critical endpoint values where theta is exactly zero. |
| D3.10 | repaired | tests/saturation.rs::input_checks_in_signature_order, tests/flash_trho.rs::validation_order and tests/density.rs check ordered starts and unavailable roots. |
| D3.11 | repaired | tests/state.rs::input_checks_and_instability checks the mechanically unstable band and nonpositive or invalid input domains; generated state error rows add NoValue cases. |
| D3.12 | repaired | tests/virial.rs::input_checks_and_no_sign_change and tests/virial_dt.rs check empty root brackets and reversed temperature bounds. |
| D3.13 | repaired | tests/saturation_auto.rs::inversion_input_checks_and_lower_endpoint checks the pressure bracket and exact lower endpoint against the ancillary fit. |
| D3.14 | repaired | tests/flash_ph.rs::coexistence_endpoints_and_interior checks quality zero, one and interior values, using the specified endpoint clamp. |
| D3.15 | repaired | tests/flash_quality.rs::validation_order checks invalid quality; thermodynamic_round_trips exercises both endpoints in both numeric precisions. |
| D3.16 | repaired | tests/saturation.rs::nearly_equal_starts_do_not_converge reaches NoConvergence from a public saturation call with nearly equal starting densities. |
| D3.17 | repaired | tests/saturation.rs reaches NoConvergence and InvalidInput; tests/state.rs reaches NoValue. Error Display and non-exhaustiveness are declared in src/error.rs; no extra error variant is inferred. |
| D3.18 | repaired | Documentation correction: convergence is sampled, not guaranteed for arbitrary starts. Existing saturation fixtures reach 0.995 Tc; the new independent grid reaches 0.9937 Tc. No 0.999 Tc success is claimed. |
| D3.19 | repaired | tests/state.rs::dilute_gas_limits checks z and ln_phi at 1e-4 rho_c. The new state grid includes 0.000137 rho_c; no new 1e-12 rho_c relative-accuracy assertion is made. |
| D3.20 | repaired | tests/double_exp.rs::limiting_power_sum_and_empty, tests/sinh_cosh.rs::identities_limits_and_inputs and residual limit tests exercise empty term slices as sums. |
| D3.21 | repaired | capi/tests/smoke.c checks the ABI term-count limit and layouts, while capi/tests/replay.rs checks the exported calls. The core borrowed slices have no ABI limit of 64 terms. |
| D4.1 | repaired | tests/ideal.rs::derivatives_agree_with_differences and tests/residual.rs::limits_and_differences check derivatives; new route S checks independently differentiate values. No new ten-point finite-difference grid is claimed. |
| D4.2 | repaired | Independent mpmath.diff route S checks a_dt in tools/sverif/fresh_points.py; tests/ideal.rs finite differences also check mixed derivatives. Analytic comparisons and finite differences are distinct routes. |
| D4.3 | repaired | tests/properties.rs::state_obeys_the_thermodynamic_identities and tests/state.rs::energy_identities_and_heat_capacities check stable-state identities; sampled coverage is not a claim over all states. |
| D4.4 | repaired | New state route S differentiates dimensional Helmholtz energy for pressure and entropy. tests/state.rs::pressure_derivatives_agree_with_differences separately checks both pressure derivatives. |
| D4.5 | repaired | tests/saturation_p.rs checks temperature/pressure round trips; fresh saturation_t and saturation_p rows independently check both equations. The new fresh grid has three temperatures per fluid, not twenty. |
| D4.6 | repaired | tests/properties.rs::density_and_pressure_are_a_round_trip and tests/density.rs check pressure closure. Fresh density reference roots cover each phase for both made-up fluids. |
| D4.7 | repaired | tests/flash.rs checks stable-root selection, phase labels and state pressure; new independent flash density rows cover three thermodynamic regions per fluid, not twenty per phase. |
| D4.8 | repaired | tests/saturation.rs::equilibrium_and_iteration_bounds and tests/properties.rs::saturation_has_equal_pressure_and_gibbs_energy_in_both_phases check coexistence; the fresh oracle also checks route S residuals. |
| D4.9 | repaired | tests/flash_quality.rs::thermodynamic_round_trips and tests/properties.rs::flash_of_quality_follows_the_saturation_line check quality-weighted energy and volume. |
| D4.10 | repaired | tests/flash_ph.rs::coexistence_endpoints_and_interior and tests/flash_quality.rs::thermodynamic_round_trips exercise caloric quality closure including endpoints. |
| D4.11 | repaired | tests/ancillary_slopes.rs, tests/ancillary.rs and tests/saturation_slopes.rs::signs_and_central_differences check signs and monotonicity on generated samples; arbitrary caller fits need not be monotone. |
| D4.12 | repaired | Documentation correction: ancillary endpoints meet for positive exponents; arbitrary caller coefficient fits or negative exponents need not. Saturation latent-heat limit is model-dependent, not a theorem for every accepted fluid. |
| D4.13 | repaired | tests/state.rs::dilute_gas_limits and tests/virial.rs::dilute_limit_matches_the_virial_expansion check the sampled dilute limit and virial relation. |
| D4.14 | repaired | tests/virial.rs::dilute_limit_matches_the_virial_expansion checks z against the second-order virial series for both fluids at two temperatures. |
| D4.15 | repaired | tests/virial.rs::second_virial_is_zero_at_the_boyle_temperature checks the residual; new Boyle values come from independent root equations and derivative-conditioned scales. |
| D4.16 | repaired | tests/virial_dt.rs::derivative_matches_central_difference_and_inversion_zeroes_mu checks the inversion relation. The finite-density mu limit has truncation error; it is not asserted exactly zero at finite density. |
| D4.17 | repaired | tests/state.rs::energy_identities_and_heat_capacities and tests/critical.rs check stability and spinodal ordering on the made-up fluids. Accepted caller coefficients do not generally imply positive heat capacities. |
| D4.18 | repaired | tests/ideal.rs::planck_einstein_limits checks the logarithmic small-argument behaviour with an asymptotic truncation allowance, rather than asserting exact equality at nonzero argument. |
| D4.19 | repaired | tests/residual.rs::alphar_is_the_sum_of_the_kinds checks fixed order; tests/plain_api_unchanged.rs pins result bits and public signatures. Repeated C calls are checked by the thread test. |
| D4.20 | repaired | Documentation correction: Cargo.toml now has libm and the patched num_core dependency. cargo build --offline --locked --no-default-features checks no_std; src/lib.rs forbids unsafe in the core (SIMD has its documented feature exception). |
| D5.1 | repaired | tools/gen_capi.py --check validates the generated header, including paired f64/f32 forms. tools/check_language_functions.py checks language function inventory consistency. |
| D5.2 | repaired | tools/check_language_functions.py checks the current function inventories across bindings; APIs beyond the historical 37 spec functions are checked against the current register. |
| D5.3 | repaired | capi/tests/mutants_1_null_at.rs checks code 4 and argument positions; capi/tests/replay.rs checks core-to-C results and error details. |
| D5.4 | repaired | capi/tests/replay.rs replays fixture calls through C with bit identity to Rust in both precisions; this is binding parity, while the Rust module tests independently check oracle tolerances. |
| D5.5 | repaired | capi/tests/smoke.c compiles C layout and term-count assertions against the generated header and linked native library. |
| D5.6 | repaired | capi/tests/threads.rs compares concurrent caller-owned results and error details in both precisions; no global error buffer is used. |
| D5.7 | repaired | wasm/tests/check-types.mjs checks declarations, and wasm/tests/replay.mjs exercises load, exported functions and mapped errors on the built module. |
| D5.8 | repaired | wasm/tests/replay.mjs replays both precisions against native Rust result bits, including errors; Rust module replays separately establish reference accuracy. |
| D5.9 | repaired | tools/check_language_functions.py checks the Go surface against the register; go test -tags ricemath_capi exercises the current pure and cgo packages. |
| D5.10 | repaired | Go error tests in go/ run through go test -tags ricemath_capi; typed error matching is a binding contract, independent of numerical reference tolerances. |
| D5.11 | repaired | Go replay tests compare both precisions against independent fixtures; go test -tags ricemath_capi runs the pure implementation as well as cgo. |
| D5.12 | repaired | Go cgo replay is enabled by go test -tags ricemath_capi with the native C library built first; no unsupported cgo equivalence is inferred from source names alone. |
| D5.13 | repaired | python/tests/test_part1.py, test_part2.py and test_replay.py check the current pyrmathhelmholtz surface and error classes. The old ricemath_helmholtz package path in the definition is historical. |
| D5.14 | repaired | python/tests/test_replay.py replays native fixture results through the ctypes package, with bit comparisons; references come from native fixture_results and are parity evidence. |
| D5.15 | repaired | Documentation correction: binding replays compare native fixture results, not five newly drawn points per function. Go uses its own math implementation; a universal one-ulp agreement claim is not established by these tests. |
| D5.16 | repaired | Documentation correction: pyo3, SIMD and additional bindings now exist. The old absent-on-base exception refers only to the historical report base, not the current tree. |
| D5.17 | repaired | tools/check_language_functions.py validates binding function inventories, including Excel, XLL, MATLAB and Perl, against the current register and C surface. |
| D6.1 | repaired | RUSTDOCFLAGS="-D missing_docs" cargo doc --offline --locked --no-deps checks public documentation with missing documentation as an error. |
| D6.3 | repaired | tools/lint/check_fn_docs.py checks required public-function doc sections; tests/docs_rustdoc.rs checks entry explanations. The per-function precision policy is documented in docs/number-forms.tsv and method pages. |
| D6.4 | repaired | cargo test --offline --locked --doc runs compiled Rust examples. This proves the actual examples, not a count-based promise that every generated wrapper has a unique example. |
| D6.5 | repaired | tools/bibliography.py --check validates the source register and explicit citation gaps. It cannot prove that an unavailable paper was read; missing sources remain explicit gaps. |
| D6.7 | repaired | tools/check_language_functions.py and tools/check_pages.py check current inventories and pages; binding replay tests check the actual error mappings. Historical package names are superseded by current docs. |
| D6.8 | repaired | Documentation correction: PLAN.md contains seed-era scope cuts and a later-work list that now overlap implemented specs; current specs and the function register define available functions. PLAN.md and README.md are outside this packet intent edit list. |
| D7.1 | repaired | tools/check_fixtures.py validates every MANIFEST entry, including generator source hashes. The new SVERIF points are a separate generator-owned TSV, not edits to the release fixtures. |
| D7.2 | repaired | Core replay tests use tests/common oracle columns; new SVERIF references come only from tools/oracle formulas and independent route S. Round-trip tests are property evidence, not independent expected values. |
| D7.3 | repaired | The existing fixture bounds are unchanged. New replay selects the PLAN per-function k and propagates the documented Gaussian exponent scale; fixed relative k alone is not a uniform bound in the tails. |
| D7.5 | repaired | tools/check_specs.py checks implemented specs and test paths; tests/api_names.rs::each_function_has_a_pin_an_edge_test_and_a_place_in_the_report checks inventory coverage. |
| D7.6 | cannot close here | Existing docs/mutants reports retain unresolved survivors, including docs/mutants/1-flash.md and 4-saturation-p-flash.md. A zero-survivor claim cannot be certified from those records; a fresh mutation campaign is separate evidence, not fabricated here. |
| D7.7 | repaired | Documentation correction: docs/validation-report.json covers the current API; the PLAN accuracy table is the historical 16-function snapshot. tests/validation_report_coverage.rs checks present coverage, not equality to that old snapshot. |
| D7.8 | repaired | Module tests explicitly cover error and endpoint cases, as linked under D3. Generated reference replays exercise additional error rows; no exhaustive proof over arbitrary caller coefficient sets is claimed. |

## Remaining tool and historical-check limits

- Upstream comparison: cannot close here. No authorized upstream source or real-fluid EOS
  data is supplied, and no network fetch or unapproved library read is allowed.
- Public API tool: repaired by the current function register, generated number-form check,
  API inventory tests and language inventory checker. `cargo public-api` is absent;
  these checks do not pretend to be that tool's output.
- Coverage: repaired with `cargo llvm-cov --offline --locked -j 2 --test sverif
  --summary-only`: 9 tests pass, 40.97% line coverage of instrumented library sources
  on the 1,253-row grid before the final flash and Planck expansion. This deliberately
  focused measurement is not a full-library coverage result or correctness proof.
- Ignored tests: the API-data writer remains ignored because it mutates pinned data;
  the HTTPS article checker remains ignored because this run is offline. Neither is a
  disabled numerical failure that now passes. No numerical ignore was found to remove.
- Historical clean-source claims D1.8, D7.4 and D7.9 are checked with the existing lint,
  spec and documentation checks; no lint exception or weaker existing check is added.
- Full gate: reserved for the factory by the session rules. Only its actual exit status
  and final `GATE GREEN` can establish acceptance criterion 3. No local green is claimed.

## Focused execution results

- `mw-test --full tests/sverif.rs`: 10 passed, 0 ignored; final fresh replay and follow-up/boundary checks pass.
  All 1,379 oracle rows replay in f64 and f32 subject to the stated underflow rule.
- Red/green evidence: the follow-up test first failed with `missing follow-up for D1.4`;
  the repaired document passes. The scope test rejects a six-family input with
  `missing fresh points for power_terms`, then passes with the full generated file.
- Generator rerun with the same date: 1,379 rows, byte-identical output. Release fixture
  MANIFEST check: seven files match; no release fixture or oracle source was changed.
- Focused Rust module replays, property checks, API inventory and report-coverage checks:
  `mw-test` exits 0. The module test set covers the original functions and implemented
  extension modules named in the statement table.
- C: replay (4), null/argument checks (3) and thread tests (2) pass. Compiled `smoke.c`
  reports `235 checks`; generated C header check passes.
- Wasm: declaration checker passes; `mw-test --full wasm/tests/replay.mjs` replays
  12,056 fixture rows with equal native bits, no skipped replay.
- Go: `CGO_ENABLED=1 GOMAXPROCS=2 go test -p 2 -tags ricemath_capi ./...` passes the
  pure and cgo packages; the internal fixture package has no tests.
- Python: the declared binding command on test_replay.py, test_part1.py, test_part2.py
  and test_threads.py reports `242 passed, 2 skipped`. This is evidence for the executed
  ctypes tests only; skipped paths are not counted as passing.
- `cargo build --offline --locked -j 2 --no-default-features` passes; rustdoc with
  missing-doc warnings denied passes; `cargo test --offline --locked -j 2 --doc` reports
  `122 passed`, no ignored doctests.
- Rust formatting, focused clippy, SVERIF ruff checks, parts consistency, fixture hashes,
  spec checks, bibliography checks, public-function docs, page checks and language
  inventory checks pass. No new lint exception is used.
- The complete gate remains for the factory, as required by this session. These results
  do not substitute for its exit status or final line.

## Author post-check: constant iteration containers

The three FURB109 findings in `tools/sverif/fresh_points.py` are repaired: the
term-family, residual-grid and density-grid loops now iterate over tuple literals.
`refurb tools/sverif/fresh_points.py` failed with all three findings before this
change and exits 0 after it. Focused Ruff lint and format checks also pass.
`mw-test --full tests/sverif.rs` passes all 10 tests with no ignored tests.
Regenerating with `python3 -I tools/sverif/fresh_points.py --date 2026-12-31`
produces 1,379 rows with a byte-identical SHA-256 digest to the retained output.

## Author post-check: package test boundary

The retained unpacked-package compilation failure is repaired. The unchanged
`every_skipped_statement_has_a_followup` test now lives in `tests/doc_examples.rs`,
an existing repository-only target excluded from the crate package. It still checks
every historical SKIPPED row for a disposition and proof or a specific reason.
`tests/sverif.rs` retains all nine numerical, freshness, scope and input-boundary tests;
it no longer embeds reports that are absent from the package.

Before this move, `cargo test --offline --locked -j 2 --test sverif --no-run`
on an unpacked archive failed because both `docs/sverif/report.md` and
`docs/sverif/followups.md` were missing. After the move, an unpacked archive without
these reports or `tests/doc_examples.rs` passes all nine SVERIF tests with python3,
node and git disabled, using the gate's local number-crate patch.
`mw-test --full tests/sverif.rs tests/doc_examples.rs` passes 9 and 20 tests,
respectively, with no ignored tests, after the gate's parts and bibliography
preparation commands. `tools/check_package_files.py` also passes on the package list.
The historical execution counts above describe earlier runs; the follow-up check's
current test id is `doc_examples::every_skipped_statement_has_a_followup`.
The complete gate remains reserved for factory merge tests; no full-gate result is
claimed here.
