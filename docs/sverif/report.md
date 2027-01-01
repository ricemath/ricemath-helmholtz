# SVERIF independent recheck

Date: 2027-01-01. Task base: `9c5b7c25a5f1d3d538d3171483d7d0c19f6f6df1`.
The merged checkout inspected before these document/test changes was
`769a1f322a5e4bff17da138b6101a773217813e8`.
The original definitions in `docs/sverif/dod.md` are unchanged.

Grade B. Numerical checks executed here pass. The lowest open finding is B:
several original checks remain broader than the supplied evidence, mutation
survivors remain unresolved, and the full gate awaits the factory.
A repair author's bounded replacement sentence is not proof of the original
statement. `SKIPPED` includes partial checks whose exact remaining gap is named.
`no` identifies historical documentation assertions contradicted by the current
API, rather than a newly observed numerical error. No numerical C, D or F
failure was observed in the executed tests.

## Reproduction and observed results

Run from the repository root after `python3 -I tools/parts.py --write` and
`python3 -I tools/bibliography.py --write`. Cargo checks use offline, locked
resolution and two jobs; builds run at nice level 10.

- R1: `mw-test --full` on tests/{sverif,doc_examples,ideal,residual,state,density,
  saturation,saturation_p,ancillary,virial,flash,double_exp,sinh_cosh,state_derived,
  vaporization,saturation_slopes,ancillary_slopes,saturation_auto,virial_dt,
  flash_quality,flash_ph,flash_trho,critical,edge_inputs,float,properties}.rs:
  all 26 named targets pass (split invocations if needed; mw-test allows at most
  30 arguments). The nine existing SVERIF tests pass; the two added report tests
  first fail on the old report and then validate this report and its follow-ups.
  `mw-test --full tests/plain_api_unchanged.rs tests/number_forms.rs
  tests/api_names.rs tests/validation_report_coverage.rs tests/docs_rustdoc.rs`
  also passes. These are replay, identity and sampled-edge checks, with the
  limitations in the statement table.
- R2: `cargo test --offline --locked -j 2 -p ricemath-helmholtz-capi --test replay
  --test mutants_1_null_at --test threads`: 4, 3 and 2 tests pass respectively.
  `cargo build --offline --locked -j 2 --release -p ricemath-helmholtz-capi`,
  then `cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include
  capi/tests/smoke.c target/release/libricemath_helmholtz_capi.a -ldl -lpthread
  -lm -o target/capi/smoke` and `target/capi/smoke`: 235 checks pass.
- R3: `cargo build --offline --locked -j 2 --release --target
  wasm32-unknown-unknown -p ricemath-helmholtz-wasm`, copy its output to
  target/wasm/helmholtz.wasm, and `cargo run --offline --locked -j 2 --quiet
  -p ricemath-helmholtz-wasm --example fixture_results` redirected to
  target/wasm/fixture_results.tsv prepare replay inputs.
  `mw-test --full wasm/tests/replay.mjs`: 12,056 rows have equal native bits.
  `node wasm/tests/check-types.mjs`: 3 value exports, 53 Functions members.
  From go/, `CGO_ENABLED=1 GOMAXPROCS=2 go test -p 2 -tags ricemath_capi ./...`:
  pure and cgo packages pass, internal fixture package has no tests.
  A first wasm replay without build artifacts failed with ENOENT; building them
  resolves the setup failure.
  `PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1
  RICEMATH_HELMHOLTZ_LIB="$PWD/target/release/libricemath_helmholtz_capi.so"
  RICEMATH_HELMHOLTZ_RESULTS="$PWD/target/wasm/fixture_results.tsv"
  python3 -m pytest -q -p no:cacheprovider python/tests/test_replay.py
  python/tests/test_part1.py python/tests/test_part2.py python/tests/test_threads.py`:
  242 passed, 2 skipped. Skipped paths are not counted as passing; this is the
  existing Python binding test command, not a new Python test for this task.
- R4: `python3 -I -c 'import mpmath; print(mpmath.__version__)'`: 1.3.0.
  `python3 -I tools/sverif/fresh_points.py --date 2026-12-31`: 1,379 rows;
  SHA-256 before and after is
  `73ce2e75caa46c028d611d4cc196f796e913bef25f74813b29776b950a4cf465`.
  No crate code computes these values. `python3 -I tools/check_fixtures.py`:
  seven files match MANIFEST. `tools/check_specs.py`: 30 specs, 56 functions,
  98 implemented. `tools/gen_capi.py --check`, `tools/check_language_functions.py`
  (161 functions, 13 languages), `tools/bibliography.py --check`,
  `tools/lint/check_fn_docs.py` (110 public functions), `tools/check_pages.py`
  and `tools/parts.py --check` all pass when invoked with `python3 -I`.
- R5: `cargo build --offline --locked -j 2 --no-default-features` and
  `RUSTDOCFLAGS="-D missing_docs" cargo doc --offline --locked -j 2 --no-deps`
  pass. `cargo test --offline --locked -j 2 --doc`: 117 pass, none ignored.
  API inventory/pin and report-coverage tests pass as named under R1.
  An independent standard-library comparison reads the 16 PLAN accuracy rows,
  keys JSON by function and precision, and asserts equality of worst and k:
  all 32 precision rows match exactly (D7.7).

`cargo public-api --version` reports the command is unavailable. Signature pins,
number forms and inventory checks were used instead; their results are not
represented as public-api output. `cargo llvm-cov --offline --locked -j 2 --test sverif --summary-only`
passes all 11 tests and measures 41.16% line coverage (782 of 1,900 instrumented
library lines). This focused measurement is not full-suite coverage or correctness
evidence. No external source or unapproved upstream code was read.

Fresh-point bounds remain `k * eps * scale`: k=16 normally, 32/64 for
Gaussian derivatives and 128/256 for nonanalytic derivatives and states
(f64/f32). Scales include term magnitudes or propagated solver noise. For
Gaussian tails, `tools/sverif/fresh_points.py` additionally propagates exponent
rounding with the sum of absolute derivative contributions times
`eta*(delta-epsilon)^2 + beta*(tau-gamma)^2`. This is a conditioning allowance,
not an increase to k. f32 rows with scale below 1e-30 are excluded, so replay
success does not claim relative accuracy for underflowed tails. The generator
uses 60-digit formula values and independent 110-digit differentiation/residual
checks for added terms, states and roots; the upstream column remains `-`.
The freshness test compares all seven supplied input columns with release rows.

## Findings

| Id | Grade | State | Evidence or remaining work |
|---|---|---|---|
| F1 | B | open | Historical catch-all partly closed by R1-R5; every remaining original-statement gap is enumerated below and in followups.md. Narrower repair text cannot close an unexecuted original check. |
| F2 | B | limit | D2.25: no authorized upstream source or real-fluid EOS coefficient input is supplied, and offline/provenance restrictions prevent comparison. Route S is independent mathematics, not upstream parity. |
| F3 | B | open | D7.6: docs/mutants/1-flash.md and 4-saturation-p-flash.md explicitly list three unresolved coexistence survivors and incomplete campaigns. Reading those conclusions cannot certify zero unresolved survivors. |
| F4 | B | open | D1.4, D4.20 and D6.8: current concrete wrappers, libm plus num_core, and implemented extensions contradict historical blanket API/dependency/scope wording. The definitions and implementation are unchanged by this recheck. |
| F5 | B | open | D7.9 and task criterion 3 require the factory full gate exit status and final GATE GREEN. Session instructions prohibit executing the whole gate here; focused passing checks do not establish it. |
| F6 | B | closed | Original six-family fresh-point limitation: R4 regenerates 1,379 rows byte-identically, while R1 fresh_points_cover_the_scope, fresh_points_are_not_fixture_rows and f64/f32 replays pass for all 16 original families. |
| F7 | B | closed | Original C binding execution omission: R2 reruns the C replay (4), null/argument checks (3), thread checks (2) and C99 smoke program (235 checks), all passing. |
| F8 | B | closed | Original wasm, Go and Python execution omissions: R3 reruns 12,056 wasm comparisons, Go pure and cgo packages, and Python ctypes checks (242 passed, 2 skipped). Closure covers executed checks; D5.15 fresh cross-binding parity remains open. |

All open findings and source limits have grade B, so the minimum grade is B.
The existing mutation reports also describe a possible nearly trivial coexistence
pair; this recheck does not treat unrerun diagnostic numbers as a new confirmed
numerical finding or as fixture values. The unresolved evidence remains F3.

## Statements

The original 111 IDs are retained. Each result assesses the original wording,
not the word `repaired` in the prior follow-up. R1-R5 above name the actual checks.
Totals: 72 yes, 36 SKIPPED, 3 no; the three no entries are documentation mismatches.

| Id | Result | Evidence |
|---|---|---|
| D1.1 | yes | Source check: src/lib.rs public re-exports include all 16 original types; API signature pin tests pass. |
| D1.2 | yes | plain_api_unchanged::rust_signatures_are_unchanged passes; original public scope functions remain exported in src/lib.rs. |
| D1.3 | yes | Source check: src/fluid.rs declares the three check methods; coefficient_and_fluid_boundaries and module validation tests pass. |
| D1.4 | no | Number-form and module tests pass for both precisions, but concrete generated wrappers refute the literal claim that every public function is generic. Inventory coverage is not a generic signature proof. |
| D1.5 | yes | check_specs passes: 30 specs, 56 functions, 98 implemented, all consistent; API inventory tests pass. |
| D1.6 | yes | Documentation correction: the PLAN.md scope table describes the seed. Implemented extensions have their own spec and tests (flash_ph, flash_quality, flash_trho, saturation_auto, critical, double_exp, sinh_cosh, ancillary_slopes, state_derived, vaporization, saturation_slopes, virial_dt). |
| D1.7 | yes | Documentation correction: the current src/lib.rs exports mixtures, water transport and water melting. The historical scope cuts are not a current absence claim; real-fluid EOS coefficient sets remain caller inputs. |
| D1.8 | yes | Source scan finds no todo!, unimplemented!, unreachable! placeholder or status planned in the checked production/spec files; spec checker passes. |
| D1.9 | yes | check_specs passes all 30 specs and their validation test paths; the named focused module targets pass. |
| D1.10 | yes | Source check: src/lib.rs exports VERSION, Float and Error; public signature pin and documentation tests pass. |
| D1.11 | yes | tools/check_fixtures.py checks the generated made-up cases and their oracle source hashes. Water transport and ice correlations are not fluid EOS coefficient sets; see PROVENANCE.md for their separately recorded sources. |
| D2.1 | yes | R1 PASS. sverif::fresh_points_f64 and fresh_points_f32 pass all generated alpha0 values; six deltas times five taus give 30 points per ideal set, plus Planck extremes. |
| D2.2 | yes | R1 PASS. tests/sverif.rs fresh alpha0 replay now includes theta*tau about 1e-12 through 2000, checked by independent differentiation; tests/ideal.rs::planck_einstein_limits adds asymptotic limits. Sampled checks do not establish a uniform relative bound over all real inputs. |
| D2.3 | yes | R1 PASS. tests/sverif.rs::fresh_points_f64 and fresh_points_f32 replay new power-term derivatives, including delta zero; the generator checks route O against value-only route S differentiation. |
| D2.4 | yes | R1 PASS. tests/sverif.rs::fresh_points_f64 and fresh_points_f32 replay new Gaussian derivatives. The generator includes exponential-argument rounding sensitivity in the new-point scale; the per-function k is unchanged. |
| D2.5 | SKIPPED | Fresh replays pass at delta=1.00000011920928955078125. This is more than 1e-7 from one; the requested closer f64 grid is not supplied by this f32-exact grid. |
| D2.6 | yes | R1 PASS. tests/sverif.rs fresh replay checks the independent residual values; tests/residual.rs::alphar_is_the_sum_of_the_kinds checks the fixed sum order. |
| D2.7 | SKIPPED | double_exp replay_f64 and replay_f32 pass on existing generated data; a newly drawn independent grid required by the original statement was not added. |
| D2.8 | SKIPPED | sinh_cosh replay_f64 and replay_f32 pass on existing generated data; no newly drawn independent hyperbolic grid is supplied. |
| D2.9 | SKIPPED | Fresh state replays pass for T/Tc=0.537, 0.873, 1.373, 2.731 and rho/rho_c=0.000137, 0.0317, 2.37 where stable. They do not span the full stated endpoints. |
| D2.10 | SKIPPED | state_derived replays and identities pass on existing references; no fresh independent derived-property grid was supplied. |
| D2.11 | yes | R1 PASS. tests/sverif.rs fresh density replay checks liquid, vapor and stable roots. Oracle roots come from a pressure scan and are checked by dimensional-energy pressure residuals. |
| D2.12 | yes | R1 PASS. tests/sverif.rs fresh saturation_t replay covers both made-up fluids at T/Tc 0.637, 0.873 and 0.9937. Route S checks equal pressure and Gibbs energy; scales propagate the inverse Jacobian noise. |
| D2.13 | yes | R1 PASS. tests/sverif.rs fresh saturation_p replay checks all three outputs at rounded fresh pressures using independent coexistence equations and the oracle 3-by-3 Jacobian scale. |
| D2.14 | SKIPPED | vaporization and saturation_slopes replays and central differences pass; the independent reference grid predates the repair, so the fresh-grid requirement remains unchecked. |
| D2.15 | SKIPPED | Fresh ancillary values pass, and existing ancillary_slopes references pass; fresh slope and tension grids and the full 0.1 Tc to Tc span are not supplied. |
| D2.16 | yes | R1 PASS. tests/saturation_auto.rs::replay_f64, replay_f32 and inversion_input_checks_and_lower_endpoint check inversion and automatic starts against generated references. |
| D2.17 | yes | R1 PASS. Fresh virial replay and virial module tests pass in both precisions; derivative-at-zero and dilute-expansion identities are exercised. |
| D2.18 | yes | R1 PASS. tests/sverif.rs replays fresh Boyle brackets; tests/virial_dt.rs::oracle_replay_f64_and_f32 and derivative_matches_central_difference_and_inversion_zeroes_mu check independently generated derivative and inversion references. |
| D2.19 | yes | R1 PASS. tests/sverif.rs fresh flash replay checks stable density on liquid, vapor and supercritical inputs; tests/flash.rs checks phase labels and state-pressure closure. All 13 fresh flash state fields and the phase label are separately compared; state scales propagate density-root noise through the local output slope. |
| D2.20 | yes | R1 PASS. tests/flash_quality.rs::reference_rows and thermodynamic_round_trips check generated references and the mixture conservation laws in both precisions. |
| D2.21 | yes | R1 PASS. tests/flash_ph.rs::reference_rows, single_phase_round_trip and coexistence_endpoints_and_interior check caloric closure and endpoint clamping; existing reference rows are independent oracle values. |
| D2.22 | yes | R1 PASS. tests/flash_trho.rs::reference_rows and thermodynamic_properties check independent references, single-phase selection and quality through the volume rule. |
| D2.23 | yes | R1 PASS. tests/critical.rs::replay_f64 and replay_f32 check independent spinodal references; its property checks evaluate zero pressure slope and ordered coexistence densities. |
| D2.24 | SKIPPED | Existing ancillary_slopes oracle and route-X references pass; no fresh independent surface-tension grid was supplied. |
| D2.25 | SKIPPED | Upstream not available. The retained TSV upstream column is entirely absent values. No authorized local EOS library source or real-fluid EOS data is supplied; provenance and offline limits prevent this comparison. Grade B limit. |
| D3.1 | SKIPPED | edge_inputs passes its f64 sweep, but its Debug-based NaN check does not reject infinity, and single-phase caloric-flash quality is intentionally NaN. It does not establish the original all-fields finiteness assertion. |
| D3.2 | SKIPPED | f32 module replays and float tests pass, but the edge_inputs sweep is f64 only. The original every-function f32 special-value sweep is not established. |
| D3.3 | yes | R1 PASS. Input-order tests in tests/ideal.rs, tests/residual.rs, tests/state.rs, tests/saturation.rs and tests/saturation_p.rs check paired invalid inputs and fluid-before-scalar validation. |
| D3.4 | yes | R1 PASS. tests/sverif.rs::coefficient_and_fluid_boundaries and tests/residual.rs::input_checks_and_the_critical_point_of_a_term exercise coefficient and fluid boundaries. These are mathematical-domain checks, not real-fluid validity checks. |
| D3.5 | yes | R1 PASS. tests/residual.rs::limits_and_differences and input_checks_and_the_critical_point_of_a_term cover residual zero-density limits and rejected negative density or nonpositive tau. |
| D3.6 | yes | R1 PASS. tests/residual.rs::input_checks_and_the_critical_point_of_a_term checks the exact singular point; the fresh nonanalytic replay supplies finite nearby values in both precisions. |
| D3.7 | yes | R1 PASS. tests/ideal.rs::input_checks rejects delta zero and invalid tau with the first argument named; alpha0 has a logarithmic density term. |
| D3.8 | yes | R1 PASS. tests/ancillary.rs, tests/saturation.rs::input_checks_in_signature_order and tests/saturation_p.rs cover critical endpoints and out-of-domain calls. See their explicit endpoint cases, not a universal range extrapolation. |
| D3.9 | yes | R1 PASS. tests/sverif.rs::ancillary_at_critical_is_critical_value and tests/ancillary.rs cover ancillary critical endpoint values where theta is exactly zero. |
| D3.10 | yes | R1 PASS. tests/saturation.rs::input_checks_in_signature_order, tests/flash_trho.rs::validation_order and tests/density.rs check ordered starts and unavailable roots. |
| D3.11 | yes | R1 PASS. tests/state.rs::input_checks_and_instability checks the mechanically unstable band and nonpositive or invalid input domains; generated state error rows add NoValue cases. |
| D3.12 | yes | R1 PASS. tests/virial.rs::input_checks_and_no_sign_change and tests/virial_dt.rs check empty root brackets and reversed temperature bounds. |
| D3.13 | yes | R1 PASS. tests/saturation_auto.rs::inversion_input_checks_and_lower_endpoint checks the pressure bracket and exact lower endpoint against the ancillary fit. |
| D3.14 | yes | R1 PASS. tests/flash_ph.rs::coexistence_endpoints_and_interior checks quality zero, one and interior values, using the specified endpoint clamp. |
| D3.15 | yes | R1 PASS. tests/flash_quality.rs::validation_order checks invalid quality; thermodynamic_round_trips exercises both endpoints in both numeric precisions. |
| D3.16 | yes | R1 PASS. tests/saturation.rs::nearly_equal_starts_do_not_converge reaches NoConvergence from a public saturation call with nearly equal starting densities. |
| D3.17 | yes | R1 PASS. tests/saturation.rs reaches NoConvergence and InvalidInput; tests/state.rs reaches NoValue. Error Display and non-exhaustiveness are declared in src/error.rs; no extra error variant is inferred. |
| D3.18 | SKIPPED | Existing fixtures reach 0.995 Tc and fresh coexistence points reach 0.9937 Tc; no successful 0.999 Tc solve with the original stop conditions was demonstrated. |
| D3.19 | SKIPPED | state::dilute_gas_limits passes at 1e-4 rho_c and fresh values reach 0.000137 rho_c. This does not prove the original 1e-12 rho_c check. |
| D3.20 | yes | R1 PASS. tests/double_exp.rs::limiting_power_sum_and_empty, tests/sinh_cosh.rs::identities_limits_and_inputs and residual limit tests exercise empty term slices as sums. |
| D3.21 | yes | R1 PASS. capi/tests/smoke.c checks the ABI term-count limit and layouts, while capi/tests/replay.rs checks the exported calls. The core borrowed slices have no ABI limit of 64 terms. |
| D4.1 | SKIPPED | Derivative and finite-difference module tests pass; route S checks fresh derivatives. The original ten-point central-difference prescription for every derivative was not demonstrated. |
| D4.2 | yes | R1 PASS. Independent mpmath.diff route S checks a_dt in tools/sverif/fresh_points.py; tests/ideal.rs finite differences also check mixed derivatives. Analytic comparisons and finite differences are distinct routes. |
| D4.3 | yes | R1 PASS. tests/properties.rs::state_obeys_the_thermodynamic_identities and tests/state.rs::energy_identities_and_heat_capacities check stable-state identities; sampled coverage is not a claim over all states. |
| D4.4 | SKIPPED | Fresh dimensional-energy differentiation and pressure-derivative differences pass; the specified central differences of both energy derivatives were not separately established. |
| D4.5 | SKIPPED | Saturation round-trip and fresh replay tests pass, but the new grid has three temperatures per fluid rather than twenty fresh temperatures. |
| D4.6 | SKIPPED | Density/pressure closure tests pass and fresh roots cover three phases for both fluids, but twenty fresh pressure/temperature pairs were not supplied. |
| D4.7 | SKIPPED | Flash tests and all fresh flash state fields pass at three regions per fluid; twenty fresh points per phase were not supplied. |
| D4.8 | yes | R1 PASS. tests/saturation.rs::equilibrium_and_iteration_bounds and tests/properties.rs::saturation_has_equal_pressure_and_gibbs_energy_in_both_phases check coexistence; the fresh oracle also checks route S residuals. |
| D4.9 | SKIPPED | Quality conservation and thermodynamic round trips pass; twenty newly drawn temperature/quality pairs were not supplied. |
| D4.10 | yes | R1 PASS. tests/flash_ph.rs::coexistence_endpoints_and_interior and tests/flash_quality.rs::thermodynamic_round_trips exercise caloric quality closure including endpoints. |
| D4.11 | yes | R1 PASS. tests/ancillary_slopes.rs, tests/ancillary.rs and tests/saturation_slopes.rs::signs_and_central_differences check signs and monotonicity on generated samples; arbitrary caller fits need not be monotone. |
| D4.12 | SKIPPED | Ancillary endpoint tests pass for the sampled positive-exponent fits. No five-point latent-heat/entropy limit up to 0.9999 Tc is supplied; arbitrary accepted fits do not imply this universal limit. |
| D4.13 | SKIPPED | Dilute and virial module tests pass, but the exact 1e-8 rho_c limit evaluation specified by the original check was not established. |
| D4.14 | SKIPPED | virial::dilute_limit_matches_the_virial_expansion passes at its sampled densities; the three-density fit prescribed in the original check was not demonstrated. |
| D4.15 | yes | R1 PASS. tests/virial.rs::second_virial_is_zero_at_the_boyle_temperature checks the residual; new Boyle values come from independent root equations and derivative-conditioned scales. |
| D4.16 | SKIPPED | virial_dt inversion residual and derivative tests pass; the independent state_derived finite-density mu_jt vanishing test was not established. |
| D4.17 | SKIPPED | Stability identities and spinodal tests pass for the made-up fluids; the original fifty-fresh-state check and a universal positive-cv guarantee for arbitrary coefficients are not established. |
| D4.18 | yes | R1 PASS. tests/ideal.rs::planck_einstein_limits checks the logarithmic small-argument behaviour with an asymptotic truncation allowance, rather than asserting exact equality at nonzero argument. |
| D4.19 | yes | R1 PASS. tests/residual.rs::alphar_is_the_sum_of_the_kinds checks fixed order; tests/plain_api_unchanged.rs pins result bits and public signatures. Repeated C calls are checked by the thread test. |
| D4.20 | no | The no_std build passes, but Cargo.toml explicitly has libm and num_core dependencies. The original only-libm statement is false for the current API; this is a historical documentation mismatch (grade B). |
| D5.1 | yes | R2/R3 PASS. tools/gen_capi.py --check validates the generated header, including paired f64/f32 forms. tools/check_language_functions.py checks language function inventory consistency. |
| D5.2 | yes | R2/R3 PASS. tools/check_language_functions.py checks the current function inventories across bindings; APIs beyond the historical 37 spec functions are checked against the current register. |
| D5.3 | yes | R2/R3 PASS. capi/tests/mutants_1_null_at.rs checks code 4 and argument positions; capi/tests/replay.rs checks core-to-C results and error details. |
| D5.4 | yes | R2/R3 PASS. capi/tests/replay.rs replays fixture calls through C with bit identity to Rust in both precisions; this is binding parity, while the Rust module tests independently check oracle tolerances. |
| D5.5 | yes | R2/R3 PASS. capi/tests/smoke.c compiles C layout and term-count assertions against the generated header and linked native library. |
| D5.6 | yes | R2/R3 PASS. capi/tests/threads.rs compares concurrent caller-owned results and error details in both precisions; no global error buffer is used. |
| D5.7 | yes | R2/R3 PASS. wasm/tests/check-types.mjs checks declarations, and wasm/tests/replay.mjs exercises load, exported functions and mapped errors on the built module. |
| D5.8 | yes | R2/R3 PASS. wasm/tests/replay.mjs replays both precisions against native Rust result bits, including errors; Rust module replays separately establish reference accuracy. |
| D5.9 | yes | R2/R3 PASS. tools/check_language_functions.py checks the Go surface against the register; go test -tags ricemath_capi exercises the current pure and cgo packages. |
| D5.10 | yes | R2/R3 PASS. Go error tests in go/ run through go test -tags ricemath_capi; typed error matching is a binding contract, independent of numerical reference tolerances. |
| D5.11 | yes | R2/R3 PASS. Go replay tests compare both precisions against independent fixtures; go test -tags ricemath_capi runs the pure implementation as well as cgo. |
| D5.12 | yes | R2/R3 PASS. Go cgo replay is enabled by go test -tags ricemath_capi with the native C library built first; no unsupported cgo equivalence is inferred from source names alone. |
| D5.13 | yes | R2/R3 PASS. python/tests/test_part1.py, test_part2.py and test_replay.py check the current pyrmathhelmholtz surface and error classes. The old ricemath_helmholtz package path in the definition is historical. |
| D5.14 | yes | R2/R3 PASS. python/tests/test_replay.py replays native fixture results through the ctypes package, with bit comparisons; references come from native fixture_results and are parity evidence. |
| D5.15 | SKIPPED | C and wasm replay check native fixture bit parity, Go uses its own math implementation, and Python checks native references. Five fresh cross-binding points per function and a universal one-ulp bound are not established. |
| D5.16 | yes | Source comparison: the current tree includes python/pyo3, src/simd and additional bindings. The old absent-on-base allowance is historical; none is claimed absent here. |
| D5.17 | yes | R2/R3 PASS. tools/check_language_functions.py validates binding function inventories, including Excel, XLL, MATLAB and Perl, against the current register and C surface. |
| D6.1 | yes | R4/R5 PASS. RUSTDOCFLAGS="-D missing_docs" cargo doc --offline --locked --no-deps checks public documentation with missing documentation as an error. |
| D6.2 | SKIPPED | check_fn_docs passes all 110 public function sections and rustdoc passes missing-doc checks; semantic units, ranges and precision policy of every generated wrapper were not individually audited. |
| D6.3 | SKIPPED | Function-doc and number-form checks pass; they do not establish that every generated public function has the literal per-function f32 policy sentence required by the original statement. |
| D6.4 | SKIPPED | cargo test --offline --locked -j 2 --doc passes 117 examples. This is not a demonstration that every public function, including generated wrappers, owns an executed example. |
| D6.5 | SKIPPED | bibliography --check passes the register and explicit missing-citation entries. This cannot certify locators against unavailable papers; no unapproved source was read. Grade B source limit. |
| D6.6 | SKIPPED | This recheck introduces no machine, development-branch or home-folder names; a complete content audit of existing docs and sources was not performed. The original definition itself includes path-pattern examples. |
| D6.7 | SKIPPED | Language inventory and page checks pass and binding tests pass; complete per-function documentation and error-mapping text was not independently audited across every binding. |
| D6.8 | no | PLAN retains seed-era scope cuts while implemented specs include later functions. This documentation difference remains a grade B finding; this recheck does not edit PLAN or README. |
| D7.1 | yes | R4/R5 PASS. tools/check_fixtures.py validates every MANIFEST entry, including generator source hashes. The new SVERIF points are a separate generator-owned TSV, not edits to the release fixtures. |
| D7.2 | SKIPPED | Fresh values were regenerated independently of the crate and module replays pass; every expected-value computation across every validation test was not independently audited. |
| D7.3 | SKIPPED | Fresh replay uses the stated k and documented conditioning scales, and release fixture hashes are unchanged. A complete tolerance-to-spec audit of every existing test was not established. |
| D7.4 | yes | Source scan finds two ignored tests, each with a reason: HTTPS article checking and explicit API-data writing. Neither is a skipped numerical failure. |
| D7.5 | yes | R4/R5 PASS. tools/check_specs.py checks implemented specs and test paths; tests/api_names.rs::each_function_has_a_pin_an_edge_test_and_a_place_in_the_report checks inventory coverage. |
| D7.6 | SKIPPED | docs/mutants/1-flash.md and 4-saturation-p-flash.md each explicitly retain three unresolved coexistence survivors and incomplete sweeps. These records cannot certify nonvacuity of every route-P property. Grade B evidence gap. |
| D7.7 | yes | Independent stdlib comparison of PLAN table and JSON passes: 16 functions and 32 precision rows match worst and k exactly; report coverage tests also pass. |
| D7.8 | SKIPPED | The named module tests pass endpoint and error cases; a complete function-by-function matrix proving every error variant and every range endpoint was not established. |
| D7.9 | SKIPPED | The full gate is reserved for factory merge tests by the session rule. No current exit status or GATE GREEN line is claimed; focused checks cannot substitute for it. |

SVERIF: B 2027-01-01 9c5b7c25a5f1d3d538d3171483d7d0c19f6f6df1
