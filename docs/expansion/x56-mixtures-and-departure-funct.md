# X56: GERG term forms, mixtures and departure functions (Rust crate)

`PLAN.md:53-55` left these out of release 0.1. This file records what exists, what was added and what
is still to build. Line numbers are from the X56 term-form change.

Searched: `src/` by name and formula (`cosh`, `sinh`, `gerg`, `mixture`, `departure`, `reducing`,
exponent forms), `PLAN.md`, `PROVENANCE.md`, `AGENTS.md` and `docs/`. No recorded decision or licence
drops any of these functions. `PLAN.md` lists them as later work. The only limit is on data
(`AGENTS.md` section 1, rule 3; `PROVENANCE.md`): no coefficient set of a real fluid.
`mixture` in `src/flash.rs` is a two-phase (liquid and vapor) state of a pure fluid, not a fluid mixture.

| Function | Status | Where, child task or reason |
|---|---|---|
| Generalized Planck-Einstein `cosh`/`sinh` ideal terms (GERG-2008 ideal part) | already present | `src/ideal.rs:126`, `sinh_cosh_terms`; tests `tests/sinh_cosh.rs` |
| GERG-2008 polynomial and exponential residual terms | already present | `src/residual.rs:249`, `power_terms` (`l = 0`; `l >= 1` with `gamma = 1`) |
| GERG-2008 exponential-Gaussian residual term (`eta, epsilon, beta, gamma`) | already present (added by X56) | `src/residual.rs:488`, `gerg_terms`; tests `tests/gerg_terms.rs` |
| Lemmon double-exponential residual terms | already present | `src/residual.rs:554`, `double_exp_terms` |
| Mixture reducing functions (`T_r`, `rho_r` from composition) | to build | a later child of X56; the work packet gives no child task id |
| Mixture residual Helmholtz energy (mole-fraction sum plus departure) | to build | a later child of X56; the work packet gives no child task id |
| Departure functions (weighted sum of `power_terms` and `gerg_terms`) | to build | a later child of X56; the work packet gives no child task id |
| GERG-2008 fluid, binary-pair and departure coefficient tables | left out | real-fluid data needs a read source, a licence row and an owner decision (`AGENTS.md` section 1, rule 3; `PROVENANCE.md`) |

## Limits of `gerg_terms`

- The term form is written from recall of Kunz and Wagner (2012). The paper was not read, so the spec
  says `read: none`. The mpmath references check the code against that formula, not against the paper.
  Check the formula against the paper before you use published coefficients.
- It is in the Rust crate only. The C, Python, wasm and other language layers do not have it.
- References: `tests/data/gerg_terms.tsv` and `gerg_terms_f32.tsv`, made by
  `python3 tools/oracle/gen_gerg.py --date <date>` (mpmath 1.3.0, numpy 2.3.5) from made-up coefficients.
