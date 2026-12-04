Previously uncaught: 21; killed: 10; equivalent: 8; unresolved: 3.

Counts concern the 21 named variants. The three unresolved survivors are not
claimed equivalent. Production code is unchanged.

| Equivalent location | Mutation | Checkable reason |
|---|---|---|
| `flash.rs:164:26`, `coexistence` | `\|\|` to `&&` | Critical or higher pressure is rejected by `saturation_p`, and a lower bound at or above critical temperature cannot admit a strictly subcritical result satisfying `sat.t >= lo`. |
| `flash.rs:167:21`, `coexistence` | `<` to `<=` | At equality both branches assign exactly `fluid.t_crit` to `top`. |
| `flash.rs:251:11`, `flash_px` | `>` to `>=` | The endpoint loop already returned when the lower residual was either signed zero. |
| `flash.rs:251:28`, `flash_px` | `>` to `>=` | The endpoint loop already returned when the upper residual was either signed zero. |
| `flash.rs:266:15`, `flash_px` | `>` to `>=` | A zero midpoint residual returns before this sign comparison. |
| `flash.rs:266:32`, `flash_px` | `>` to `>=` | The lower residual starts nonzero and can only be replaced by a midpoint residual that passed the zero-return check. |
| `saturation_p.rs:141:29`, `halve_step` | `>` to `>=` | Each relative step is nonnegative with a strictly positive finite denominator, so assigning an equal maximum preserves its bits, including positive zero. |

| `saturation_p.rs:292:21`, `ancillary_temperature` | `<` to `<=` | A zero residual has already returned at line 289 before the bracket-update comparison. |

| Unresolved location | Mutation | Status |
|---|---|---|
| `flash.rs:176:14`, `coexistence` | `-` to `+` | Admits nearly coincident starts; no proof that those extra Newton starts are redundant. |
| `flash.rs:183:30`, `coexistence` | `-` to `+` | Weakens final separation; no proof that nearly trivial outputs are unreachable. |
| `flash.rs:183:42`, `coexistence` | `>` to `>=` | Changes acceptance at exactly the separation tolerance; reachability is unproved. |

| Targeted location | Mutation | Regression |
|---|---|---|
| `fluid.rs:330:23` | `>` to `>=` | `nonanalytic_beta_excludes_zero` rejects both signed zeros. |
| `fluid.rs:449:26` | `>` to `>=` | `maximum_density_must_strictly_exceed_critical` rejects equal limits. |
| `saturation_p.rs:99:17`, `99:27` | `*` to `/` | `pressure_temperature_derivative_cancels_residual` checks exact temperature derivatives of two synthetic polynomial pressures. |
| `saturation_p.rs:99:42` | `-` to `+` | The same derivative test checks cancellation of temperature-independent residual pressure. |
| `saturation_p.rs:132:15`, `133:19`, `135:19` | `>` to `>=`, `<` to `<=`, `>` to `>=` | `step_halving_rejects_exact_boundaries` checks the bits after rejecting each exact domain boundary. |
| `saturation_p.rs:221:42` | `*` to `+`, `*` to `/` | `saturation_restarts_preserve_oracle_equilibrium` checks successful restarts against the independent oracle rows. |

An exploratory test exposed an existing production issue, which this tests-only
row does not fix: for the polynomial model already defined in the `flash.rs`
test module, `coexistence(&fluid(), 0.001, 0.05, 0.8)` returns approximately
`t = 0.06322446431800127`, `rho_l = 0.031643913397633026`, and
`rho_v = 0.031643859824772726` after 77 steps. Both densities lie below the
model's critical density of one. The final separation check at `flash.rs:183`
accepts this nearly trivial vapor pair as coexistence. These diagnostic numbers
are observations, not fixture values or test expectations.

The complete prescribed sweep has 469 variants. Its baseline passed (34 seconds
build, 41 seconds test); the sweep was interrupted to prioritize the named
variants. Focused verification uses the library unit tests and
`tests/mutants_4_saturation_p_flash.rs`, with two workers and two jobserver tasks.
The full project gate separately checks every existing test and no_std mode.

Final focused verification: 24 variants tested in 81 seconds, 13 caught,
11 missed, no timeouts or unviable variants. This includes all 21 named variants
and three additional arithmetic variants, all three caught. Of the named set,
10 are caught and the 11 survivors comprise the eight equivalents and three
unresolved entries above. Every reported MISSED variant has a table entry here.
New tests passed in the focused run; its complete test phase took at most three
seconds per variant. Full-sweep verification remains incomplete.

Validation: `tools/gate.sh` exited 0 and ended with `GATE GREEN`. The successful
run used writable XDG, golangci-lint, and ruff caches under `target/` after the
first run encountered the read-only default staticcheck cache. Both std and
no_std tests passed; the two new integration tests took 0.29 seconds together
in the first full Rust run and 0.18 seconds together in the no_std rerun.
Only `#[cfg(test)]` sections of `src/fluid.rs` and `src/saturation_p.rs` changed;
`src/flash.rs` has no final diff. The task remains partial because the three
coexistence survivors are unresolved and the full 469-variant sweep did not
finish.
