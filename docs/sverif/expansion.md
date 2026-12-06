# Expansion after release 0.1

This is a scoped backlog, not a change to PLAN.md or an implementation authorization.
Evidence read: AGENTS.md, PLAN.md (scope cuts, G1–G8, Later), PROVENANCE.md,
docs/sverif/dod.md, spec/ public signatures and formulas, and src/lib.rs exports.
SKIPPED: upstream downloads and upstream neighboring module docstrings; network is prohibited for this run.
CoolProp and thermo have version `-` in PROVENANCE.md and are marked not read.
No upstream version, function inventory, paper formula or data licence was independently verified.
Do not treat a recalled topic below as an upstream API equivalence claim.

PLAN.md is partly historical: spec/ already marks flash_ph/ps, flash_tq/pq, flash_trho,
ancillary_temperature, saturation_p_from_ancillary, spinodal_densities, double_exp_terms,
sinh_cosh_terms, state_derived, vaporization, saturation_slopes, virial_dt and
surface_tension/slopes implemented. These are not new expansion candidates.
In particular spinodals do not supply a critical-point solve, and automatic pressure
starts do not supply the temperature-start wrapper proposed below.
Some newer functions are module exports rather than src/lib.rs re-exports; API promotion
and done-bar verification belong to separate release work, not duplicate implementations.

Source keys and terms used in every table row:

- R: repository API/spec formulas, read directly at the paths shown; original wrapper
  design under the repository's MIT OR Apache-2.0 terms. No external code or data required.
- B: Span, Multiparameter Equations of State (2000), as named in PROVENANCE.md;
  copyright, text unread, locator missing. Research and formula verification remain prerequisites.
- C: CoolProp, version `-` (unpinned), code MIT per PROVENANCE.md, unread; fluid JSON
  source terms unverified. No code port is permitted. Owner must approve data separately.
- V: oracle documentation only: mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1,
  BSD-3-Clause per PROVENANCE.md; reference values only, no package code read.

All sketches have `T: Float`; `F` abbreviates `&Fluid<'_, T>`, `E` is `Error`.
These abbreviations are table notation only; draft specs use full signatures.
Every candidate retains no_std, no allocation, libm only, f32/f64, molar SI by default,
caller-owned data, fixed summation order and typed errors. No real coefficients are included.
O means an independent mpmath 60-digit evaluation/root, checked by S at 110 digits;
X means independent numpy/scipy formulas/roots, not an external EOS comparison;
P means Rust identities, inverse checks and error cases. Expected O/X values never call Rust.
A later oracle row must generate fixtures and derive tolerances with the float mirror;
these drafts neither supply numbers nor relax the fixture rule for function rows.

Size notation: each number is a count of tasks of size m, each limited to 40 minutes
of model writing plus separate testing time. `1+1` means one API/spec/Rust row and a
separate authorized oracle/fixture row. Novel solvers require a research/design row first.
For EACH candidate accepted into this crate, budget additionally C +1, wasm +1,
Go pure +1, Go cgo +1, ctypes +1, pyo3 +1 (six m rows, not six functions in one row).
Pyo3 is conditional on its surface being approved; D5.16 does not require an absent binding.
Existing Perl, MATLAB and Excel surfaces need an explicit owner coverage decision and
separately sized rows too; these estimates do not silently include their work.

| ID | Kind; name and Rust signature sketch | User reason and source | Source/licence; data | Oracle | Core size; needs/ownership |
|---|---|---|---|---|---|
| C1 | Convenience; `state_mass_density(F, t: T, rho_mass: T) -> Result<State<T>, E>` | Accept kg/m^3 from a process model without repeating the molar-mass conversion; PLAN.md units and spec/state.yaml. | R + V; no data. | O/X convert independently then evaluate state; P unit round trip. | 1+1; no new tools; THERMO-3; outputs stay molar. |
| C2 | Convenience; `state_tv(F, t: T, v: T) -> Result<State<T>, E>` | Accept molar volume m^3/mol directly; inverse density in spec/state.yaml. | R + V; no data. | O/X evaluate at reciprocal volume; P reciprocal closure. | 1+1; no new tools; THERMO-3. |
| C3 | Convenience; `state_batch(F, inputs: &[(T,T)], out: &mut [Result<State<T>, E>]) -> Result<(), E>` | Evaluate a caller-owned grid without repeated FFI calls; frequent-use hypothesis from state(T,rho), not a measured demand. | R + V; no data. | O/X each independent point; P order, empty/mismatched buffers, mixed errors. | 1+1; binding buffer/alias rules need design; no SIMD/dependency; THERMO-3. |
| C4 | Convenience; `saturation_t_from_ancillary(F, liquid: &[AncillaryTerm<T>], vapor: &[AncillaryTerm<T>], t: T) -> Result<Saturation<T>, E>` | Supply starts at known T just as the pressure wrapper does; spec/saturation_auto.yaml and spec/saturation.yaml. | R + V; caller fits only, real fit terms require source review. | O/X solve equilibrium independently; P agreement with explicit starts. | 1+1; no new tools; THERMO-3; no global-convergence promise. |
| C5 | Convenience; `state_prho(F, p: T, rho: T, t_lo: T, t_hi: T) -> Result<State<T>, E>` | Recover a homogeneous temperature when pressure and density are measured; inverse of spec/state.yaml pressure. | R + V; no data. | O findroot/S pressure; X brentq; P pressure closure and ambiguous-root rejection. | 2+1; first row must settle uniqueness and phase rules; THERMO-3. |
| S1 | Sibling; `critical_point(F, t0: T, rho0: T) -> Result<CriticalPoint<T>, E>` | Locate where spinodals merge rather than supplying critical constants externally; PLAN.md cut 3 and spec/critical.yaml. | R, B + V; unread book, no data. | O/S simultaneous first/second density pressure derivatives; X fsolve; P residuals. | Research + 2+1; higher derivatives and multiple-root policy; THERMO-3. Cut still holds for critical solve; spinodal part already exists. |
| S2 | Sibling; `gerg_terms(terms: &[GergTerm<T>], delta: T, tau: T) -> Result<Derivs<T>, E>` | Represent the remaining GERG-style term family; PLAN.md cut 4. | B/C + V; unread, unpinned C; no coefficient set authorized. | O/S value derivatives; X independently derived formulas; P empty sums/limits. | Research + 2+1; establish exact family distinct from double_exp; THERMO-3. Cut partly holds: double-exp and sinh/cosh already implemented. |
| S3 | Sibling; `mixture_state(model: &Mixture<'_, T>, t: T, rho: T, x: &[T]) -> Result<MixtureState<T>, E>` | Evaluate composition-dependent properties; PLAN.md cut 4 explicitly defers mixtures/departures. | B/C + V; unread; binary interaction/departure data need separate owner licence review. | O/S composition and state derivatives; X independent mixture formulas; P pure-component limit. | Research + at least 6 core rows, split before planning; ownership proposed THERMO-3, owner confirms. Cut still holds: new model/derivatives. |
| S4 | Sibling; `viscosity(model: &Transport<'_, T>, t: T, rho: T) -> Result<T, E>` | Obtain momentum transport for flow calculations; PLAN.md cut 5. | C, unread/unpinned; correlation publications/data terms unknown. | O/X selected correlation; P positivity and dilute limit only when justified. | Research + at least 2+1; no generic EOS-only formula; separate transport owner to be assigned, outside THERMO-3 core. Cut still holds. |
| S5 | Sibling; `thermal_conductivity(model: &Transport<'_, T>, t: T, rho: T) -> Result<T, E>` | Obtain heat transport alongside equilibrium states; PLAN.md cut 5. | C, unread/unpinned; critical enhancement/correlation data need owner terms check. | O/X selected model; P limiting behavior from that model. | Research + at least 3+1; critical enhancement design; separate transport owner to be assigned. Cut still holds. |
| S6 | Sibling; `solid_boundary_pressure(model: &SolidBoundary<'_, T>, t: T) -> Result<T, E>` | Bound fluid-only calculations by melting/sublimation pressure; PLAN.md cut 5. | B/C, unread; each correlation and coefficient source separately reviewed. | O/X selected boundary formula; P inverse/endpoint checks. | Research + 2+1; separate models for melting and sublimation; property-data owner THERMO-5 proposed. Cut still holds. |
| A1 | Adjacent; `load_fluid(record: &FluidRecord) -> Result<OwnedFluid, DataError>` | Provide reviewed coefficients without each user transcribing papers; PLAN.md cut 1/Later. | C and named IAPWS-95/Span-Wagner papers in PROVENANCE.md, unread; data licences unverified. | O/X generated checks of supplied record; P schema and provenance completeness. | Research + per-fluid data and adapter rows; owner THERMO-5 for records, THERMO-3 borrowed adapter only. Cut still holds; allocation/parser outside core. |
| A2 | Adjacent; `cubic_state(model: &Cubic<T>, t: T, rho: T) -> Result<CubicState<T>, E>` | Use a smaller EOS when multiparameter coefficients are unavailable; PLAN.md names cubic EOS separately. | R scope evidence; external formula source/licence not selected, must be admitted before reading. | O/X chosen cubic formula; P ideal limit and roots. | Research + at least 3 core rows; owner THERMO-4, not THERMO-3. No new core dependency. |
| A3 | Adjacent; `state_mass_units(F, t: T, rho_mass: T) -> Result<MassState<T>, E>` | Return J/kg and J/(kg K) as well as mass density to engineering callers; PLAN.md Later: units. | R + V; no data. | O/X dimensional conversions; P energy and derivative unit identities. | 2+1; owner confirms THERMO-3 boundary adapter versus shared units layer (no shelf id known); no dependency without approval. Distinct from C1's molar output. |

Drafts are C1–C4 in proposed/. They have the existing spec keys, status proposed,
future fixture/test paths (not files promised to exist now), and explicit GWT validations.
Those tests belong to later implementation rows; this docs row adds no runtime tests.
Each new test must finish in under one minute, using bounded generated cases; oracle
generation is a separate owner-environment operation, not part of a test invocation.
C5 is deliberately below them until its root-selection contract is settled.

Remaining-source decisions precede implementation: pin an allowed source, obtain permission
to read it under PROVENANCE.md, record the licence there in an authorized row, and read the
actual formula before claiming a locator. No GPL/LGPL code or other EOS code port is allowed.
A candidate outside THERMO-3 gets no new dependency in this crate by implication.
All deferred items preserve their scope cut until an explicit owner decision changes it.

Ranked list (use relative to total delivery size, including bindings; best first):

1. C1 — state_mass_density ([draft](proposed/state_mass_density.yaml)); decide public name and confirm molar outputs.
2. C4 — saturation_t_from_ancillary ([draft](proposed/saturation_t_from_ancillary.yaml)); approve fit validation order and bounded-start contract.
3. C2 — state_tv ([draft](proposed/state_tv.yaml)); confirm molar volume rather than mass-specific volume.
4. C3 — state_batch ([draft](proposed/state_batch.yaml)); approve element-error and FFI buffer contracts; confirm batch demand.
5. C5 — state_prho; choose unique-root/branch contract and decide if single-phase-only behavior is useful.
6. A3 — state_mass_units; assign units ownership and enumerate every derivative conversion.
7. S1 — critical_point; approve derivative strategy, brackets and singular/multiple-root failures.
8. A1 — load_fluid; approve THERMO-5 ownership and one fluid's actual source/data terms before any ingestion.
9. S2 — gerg_terms; identify an exact missing term form and read an admitted formula source.
10. A2 — cubic_state; hand to THERMO-4 and choose its first model/source.
11. S6 — solid_boundary_pressure; assign THERMO-5 boundary schema and first correlation/data licence.
12. S4 — viscosity; assign transport ownership and choose a licensed correlation family.
13. S5 — thermal_conductivity; assign transport ownership and critical-enhancement scope.
14. S3 — mixture_state; approve a separate multi-row design and data provenance policy before a work packet.
