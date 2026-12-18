# X56: GERG term forms, mixtures and departure functions (Rust crate)

`PLAN.md:53-55` left these out of release 0.1. Line numbers are from the X56 term-form change.
Searched `src/` by name and formula, `PLAN.md`, `PROVENANCE.md`, `AGENTS.md` and `docs/`: no decision or
licence drops any of these functions; only real-fluid coefficient data is barred (`AGENTS.md` section 1,
rule 3). `mixture` in `src/flash.rs` is a two-phase state of a pure fluid, not a fluid mixture.

| Function | Status | Where, child task or reason |
|---|---|---|
| Generalized Planck-Einstein `cosh`/`sinh` ideal terms (GERG-2008 ideal part) | already present | `src/ideal.rs:126`, `sinh_cosh_terms`; tests `tests/sinh_cosh.rs` |
| GERG-2008 polynomial and exponential residual terms | already present | `src/residual.rs:249`, `power_terms` (`l = 0`; `l >= 1` with `gamma = 1`) |
| GERG-2008 exponential-Gaussian residual term (`eta, epsilon, beta, gamma`) | already present (added by X56) | `src/gerg.rs:103`, `gerg_terms`; tests `tests/gerg_terms.rs` |
| Lemmon double-exponential residual terms | already present | `src/residual.rs:443`, `double_exp_terms` |
| GERG-2008 reducing functions (`beta_T, gamma_T, beta_v, gamma_v`) | built | `mixture::reducing_gerg(x, pure: &[PureCritical], pairs: &[GergPair], dt_dx, drho_dx) -> Result<Reducing, Error>`; `src/mixture.rs`, tests `tests/mixture.rs` |
| Lemmon-Jacobsen reducing functions | built | `mixture::reducing_lj(x, pure: &[PureCritical], pairs: &[LjPair], dt_dx, drho_dx) -> Result<Reducing, Error>` |
| Mixture Helmholtz energy without departure, with composition derivatives | built | `mixture::mixture_alpha(x, components: &[Component], reducing, delta, tau, ideal_dx, residual_dx) -> Result<MixtureAlpha, Error>` |
| Departure term added to the mixture energy | built | `mixture::mixture_alpha_departure(x, components: &[Component], reducing, pairs: &[DeparturePair], delta, tau, ideal_dx, residual_dx) -> Result<MixtureAlpha, Error>`; `mixture_alpha` is unchanged |
| Departure function `sum_{i<j} x_i x_j F_ij alphar_ij` with `tau`, `delta` and composition derivatives | built | `mixture::departure(x, pairs: &[DeparturePair], delta, tau, dx) -> Result<Derivs, Error>`; `src/mixture.rs`, tests `tests/mixture.rs` |
| Generalized and binary-specific departure functions | built | `mixture::DeparturePair { f, power: &[PowerTerm], gerg: &[GergTerm] }`: pairs that borrow the same terms with their own `f` are generalized; own terms (`f = 1`) are binary-specific |
| `delta` and `tau` derivatives of the composition derivatives, fugacity coefficients | left out | not in the X56 departure items; `mixture_alpha` gives the composition derivatives of the value only |
| GERG-2008 fluid, binary-pair and departure coefficient tables | left out | real-fluid data needs a read source, a licence row and an owner decision (`AGENTS.md` section 1, rule 3; `PROVENANCE.md`) |

Mixture items (`src/mixture.rs`): no binary-parameter table is shipped, because no table was read and no
licence row exists; critical values and pair parameters are caller input. The GERG-2008 and Lemmon-Jacobsen
forms are from recall (`read: none`); check them against the papers before you use published parameters.
References: `tests/data/mixture.tsv`, made-up data, `python3 tools/oracle/gen_mixture.py <date>` (mpmath).

Limits of `gerg_terms` (Rust crate only, no other language layer): the form is from recall of Kunz and
Wagner (2012), not read (`read: none`), so check it against the paper before you use published
coefficients. References: `tests/data/gerg_terms*.tsv`, made from made-up coefficients by
`python3 tools/oracle/gen_gerg.py <date>` (mpmath 1.3.0, numpy 2.3.5).

Departure references: synthetic (made-up) data only, forms recalled from Kunz and Wagner 2012 (`read: none`).
`departure_matches_synthetic_mpmath`, `alpha_with_departure_matches_synthetic_mpmath_f64` and `_f32` use mpmath
1.3.0 (`tools/oracle/gen_departure.py`); `departure_is_exactly_zero` and `departure_bad_inputs` are exact.
Later work: check against a licensed source of departure coefficients and a published test state.

## C, WebAssembly, JavaScript and TypeScript (X56-C)

The five functions with status "built" are exported: `rm_helmholtz_reducing_gerg`, `_reducing_lj`,
`_mixture_alpha`, `_departure` and `_mixture_alpha_departure`, each also with `_f32`, in `capi/` (at most 8
components); and `reducingGerg`, `reducingLj`, `mixtureAlpha`, `departure` and `mixtureAlphaDeparture` in
`wasm/`. Tests `capi/tests/mixture.rs` and `wasm/tests/mixture.rs` compare the bits with the Rust core.
`gerg_terms` has no call of its own in these layers (its status is not "built"); departure pairs accept GERG terms.

Go (`go/mixture.go`, tests `go/mixture_test.go`): `ReducingGerg`, `ReducingLj`, `MixtureAlphaOf` (Rust `mixture_alpha`), `MixtureAlphaDeparture`, `Departure`, their types and `GergTerm`/`GergTerms`. Go agrees with Rust within 64 epsilon on `tests/data/mixture.tsv` and `tests/data/departure.tsv`, in both precisions. No coefficient data is added.

## Ada and Perl (X56-ADAPL)

Ada: `ada/src/ricemath_helmholtz-mixture.ads` and `.adb` hold the five built functions (`Reducing_Gerg`, `Reducing_Lj`, `Mixture_Alpha`, `Departure`, `Mixture_Alpha_Departure`), with replay tests in `ada/tests/mixture_replay.adb`. The body was split (`Check_Reduce_Inputs`, `Reduce_Finite`, `Check_Alpha_Inputs`) to meet the gnatcheck complexity limit of 20.
Perl: not done. The binding calls the C ABI through `perl/lib/Math/RiceMath/Helmholtz/FFI.pm`, whose generic `call` has no support yet for the array and out-array arguments of the mixture functions. No Perl mixture function exists.

## MATLAB/Octave and Excel (X56-MLXL)

- MATLAB/Octave (`tools/matlab/gen_mex.py`, `matlab/generated/`, `matlab/tests/test_mixture.m`): the five built functions (`reducing_gerg`, `reducing_lj`, `mixture_alpha`, `departure`, `mixture_alpha_departure`, each also `_f32`) are generated through the MEX gateway and verified against `tests/data/mixture.tsv` and `tests/data/departure.tsv` within 64 epsilon.
- Excel Office.js (`excel/src/functions.ts`, `excel/src/register.ts`, `excel/generated/functions.json`, `excel/tests/mixture.test.ts`): `HELMHOLTZ.REDUCING_GERG`, `HELMHOLTZ.REDUCING_LJ`, `HELMHOLTZ.MIXTURE_ALPHA`, `HELMHOLTZ.DEPARTURE`, and `HELMHOLTZ.MIXTURE_ALPHA_DEPARTURE` call the wasm module and match the wasm/Rust f64 results bit-for-bit.
- Excel XLL (`excel-xll/src/udf_list.h`, `excel-xll/src/xll.c`, `excel-xll/tests/harness.c`): the same five `HELMHOLTZ.*` UDFs are registered and tested under Wine against the C API bit-for-bit.

## Python (X56-PY)

Python (`python/pyrmathhelmholtz/_mixture.py` for ctypes and `python/pyo3/src/mixture.rs` for pyo3, tests `python/tests/test_mixture.py` and `python/tests/test_pyo3_wheel.py`): all five built functions (`reducing_gerg`, `reducing_lj`, `mixture_alpha`, `mixture_alpha_departure`, `departure`, each also with `_f32`) are exported in both layers (at most 8 components and 28 pairs) and agree with the Rust core. No coefficient data is added.
