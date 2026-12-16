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
| Departure functions (weighted sum of `power_terms` and `gerg_terms`), `tau`, `delta` and composition derivatives | built | `mixture::departure(x, pairs: &[DeparturePair], delta, tau, dx) -> Result<Derivs, Error>`; `src/mixture.rs`, tests `tests/departure.rs` |
| Generalized departure (shared terms, scaled by `F_ij`) and binary-specific departure | built | the input type `mixture::DeparturePair { f, power, gerg }` of `departure`: share the slices between pairs, or give a pair its own |
| Departure term added to the mixture energy | built | `mixture::mixture_alpha_departure(x, components, reducing, pairs: &[DeparturePair], delta, tau, ideal_dx, residual_dx) -> Result<MixtureAlpha, Error>`; `mixture_alpha` is unchanged |
| Second composition derivatives and mixed composition-`delta`, composition-`tau` derivatives | left out | not asked for; a fugacity or phase-equilibrium task needs them |
| Check against a published test state (Kunz and Wagner 2012 or a published table) | left out | it needs real-fluid coefficients, which need a read source, a licence row and an owner decision; no source was read. The references use made-up data only |
| GERG-2008 fluid, binary-pair and departure coefficient tables | left out | real-fluid data needs a read source, a licence row and an owner decision (`AGENTS.md` section 1, rule 3; `PROVENANCE.md`) |

Mixture items (`src/mixture.rs`): no binary-parameter table is shipped, because no table was read and no
licence row exists; critical values and pair parameters are caller input. The GERG-2008 and Lemmon-Jacobsen
forms are from recall (`read: none`); check them against the papers before you use published parameters.
References: `tests/data/mixture.tsv`, made-up data, `python3 tools/oracle/gen_mixture.py <date>` (mpmath).

Limits of `gerg_terms` (Rust crate only, no other language layer): the form is from recall of Kunz and
Wagner (2012), not read (`read: none`), so check it against the paper before you use published
coefficients. References: `tests/data/gerg_terms*.tsv`, made from made-up coefficients by
`python3 tools/oracle/gen_gerg.py <date>` (mpmath 1.3.0, numpy 2.3.5).

Departure items (`src/mixture.rs`): the form is from recall of Kunz and Wagner (2012), not read
(`read: none`). References: `tests/data/departure.tsv`, made-up data,
`python3 tools/oracle/gen_departure.py <date>` (mpmath). Rust crate only, no other language layer.
`departure` returns exactly zero (value, `delta`, `tau` derivatives) for `F_ij = 0` or a pure
component; for a pure component, `dx` of another component is `F alphar` of that pair, not zero.
