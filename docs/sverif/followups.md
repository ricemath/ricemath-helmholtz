# SVERIF open follow-ups

Independent recheck: 2027-01-01, base
`9c5b7c25a5f1d3d538d3171483d7d0c19f6f6df1`. Grade B.
Only open original-statement gaps remain here; executed closures and reproduction
commands are in report.md. No implementation repair was made by this task.

F1 groups incomplete original checks; F2 is the authorized-source limit; F3
requires resolution of the recorded mutation survivors; F4 is historical
API/dependency/scope wording; F5 awaits the factory gate. These are all grade B.
A subsequent task must supply the missing test evidence or an owner-approved
change to the claim, rather than treating a narrower sentence as proof.

| Id | State | Remaining evidence or reason |
|---|---|---|
| D1.4 | cannot close here | Number-form and module tests pass for both precisions, but concrete generated wrappers refute the literal claim that every public function is generic. Inventory coverage is not a generic signature proof. |
| D2.5 | cannot close here | Fresh replays pass at delta=1.00000011920928955078125. This is more than 1e-7 from one; the requested closer f64 grid is not supplied by this f32-exact grid. |
| D2.7 | cannot close here | double_exp replay_f64 and replay_f32 pass on existing generated data; a newly drawn independent grid required by the original statement was not added. |
| D2.8 | cannot close here | sinh_cosh replay_f64 and replay_f32 pass on existing generated data; no newly drawn independent hyperbolic grid is supplied. |
| D2.9 | cannot close here | Fresh state replays pass for T/Tc=0.537, 0.873, 1.373, 2.731 and rho/rho_c=0.000137, 0.0317, 2.37 where stable. They do not span the full stated endpoints. |
| D2.10 | cannot close here | state_derived replays and identities pass on existing references; no fresh independent derived-property grid was supplied. |
| D2.14 | cannot close here | vaporization and saturation_slopes replays and central differences pass; the independent reference grid predates the repair, so the fresh-grid requirement remains unchecked. |
| D2.15 | cannot close here | Fresh ancillary values pass, and existing ancillary_slopes references pass; fresh slope and tension grids and the full 0.1 Tc to Tc span are not supplied. |
| D2.24 | cannot close here | Existing ancillary_slopes oracle and route-X references pass; no fresh independent surface-tension grid was supplied. |
| D2.25 | cannot close here | Upstream not available. The retained TSV upstream column is entirely absent values. No authorized local EOS library source or real-fluid EOS data is supplied; provenance and offline limits prevent this comparison. Grade B limit. |
| D3.1 | cannot close here | edge_inputs passes its f64 sweep, but its Debug-based NaN check does not reject infinity, and single-phase caloric-flash quality is intentionally NaN. It does not establish the original all-fields finiteness assertion. |
| D3.2 | cannot close here | f32 module replays and float tests pass, but the edge_inputs sweep is f64 only. The original every-function f32 special-value sweep is not established. |
| D3.18 | cannot close here | Existing fixtures reach 0.995 Tc and fresh coexistence points reach 0.9937 Tc; no successful 0.999 Tc solve with the original stop conditions was demonstrated. |
| D3.19 | cannot close here | state::dilute_gas_limits passes at 1e-4 rho_c and fresh values reach 0.000137 rho_c. This does not prove the original 1e-12 rho_c check. |
| D4.1 | cannot close here | Derivative and finite-difference module tests pass; route S checks fresh derivatives. The original ten-point central-difference prescription for every derivative was not demonstrated. |
| D4.4 | cannot close here | Fresh dimensional-energy differentiation and pressure-derivative differences pass; the specified central differences of both energy derivatives were not separately established. |
| D4.5 | cannot close here | Saturation round-trip and fresh replay tests pass, but the new grid has three temperatures per fluid rather than twenty fresh temperatures. |
| D4.6 | cannot close here | Density/pressure closure tests pass and fresh roots cover three phases for both fluids, but twenty fresh pressure/temperature pairs were not supplied. |
| D4.7 | cannot close here | Flash tests and all fresh flash state fields pass at three regions per fluid; twenty fresh points per phase were not supplied. |
| D4.9 | cannot close here | Quality conservation and thermodynamic round trips pass; twenty newly drawn temperature/quality pairs were not supplied. |
| D4.12 | cannot close here | Ancillary endpoint tests pass for the sampled positive-exponent fits. No five-point latent-heat/entropy limit up to 0.9999 Tc is supplied; arbitrary accepted fits do not imply this universal limit. |
| D4.13 | cannot close here | Dilute and virial module tests pass, but the exact 1e-8 rho_c limit evaluation specified by the original check was not established. |
| D4.14 | cannot close here | virial::dilute_limit_matches_the_virial_expansion passes at its sampled densities; the three-density fit prescribed in the original check was not demonstrated. |
| D4.16 | cannot close here | virial_dt inversion residual and derivative tests pass; the independent state_derived finite-density mu_jt vanishing test was not established. |
| D4.17 | cannot close here | Stability identities and spinodal tests pass for the made-up fluids; the original fifty-fresh-state check and a universal positive-cv guarantee for arbitrary coefficients are not established. |
| D4.20 | cannot close here | The no_std build passes, but Cargo.toml explicitly has libm and num_core dependencies. The original only-libm statement is false for the current API; this is a historical documentation mismatch (grade B). |
| D5.15 | cannot close here | C and wasm replay check native fixture bit parity, Go uses its own math implementation, and Python checks native references. Five fresh cross-binding points per function and a universal one-ulp bound are not established. |
| D6.2 | cannot close here | check_fn_docs passes all 110 public function sections and rustdoc passes missing-doc checks; semantic units, ranges and precision policy of every generated wrapper were not individually audited. |
| D6.3 | cannot close here | Function-doc and number-form checks pass; they do not establish that every generated public function has the literal per-function f32 policy sentence required by the original statement. |
| D6.4 | cannot close here | cargo test --offline --locked -j 2 --doc passes 117 examples. This is not a demonstration that every public function, including generated wrappers, owns an executed example. |
| D6.5 | cannot close here | bibliography --check passes the register and explicit missing-citation entries. This cannot certify locators against unavailable papers; no unapproved source was read. Grade B source limit. |
| D6.7 | cannot close here | Language inventory and page checks pass and binding tests pass; complete per-function documentation and error-mapping text was not independently audited across every binding. |
| D6.8 | cannot close here | PLAN retains seed-era scope cuts while implemented specs include later functions. This documentation difference remains a grade B finding; this recheck does not edit PLAN or README. |
| D7.2 | cannot close here | Fresh values were regenerated independently of the crate and module replays pass; every expected-value computation across every validation test was not independently audited. |
| D7.3 | cannot close here | Fresh replay uses the stated k and documented conditioning scales, and release fixture hashes are unchanged. A complete tolerance-to-spec audit of every existing test was not established. |
| D7.6 | cannot close here | docs/mutants/1-flash.md and 4-saturation-p-flash.md each explicitly retain three unresolved coexistence survivors and incomplete sweeps. These records cannot certify nonvacuity of every route-P property. Grade B evidence gap. |
| D7.8 | cannot close here | The named module tests pass endpoint and error cases; a complete function-by-function matrix proving every error variant and every range endpoint was not established. |
| D7.9 | cannot close here | The full gate is reserved for factory merge tests by the session rule. No current exit status or GATE GREEN line is claimed; focused checks cannot substitute for it. |
| D6.6 | cannot close here | This recheck introduces no machine, development-branch or home-folder names; a complete audit of existing document and source content remains unperformed. Original path-pattern examples are not a clean-tree proof. |
