Previously uncaught: 27; killed: 18; equivalent: 6; unresolved: 3.

Locations below refer to the unchanged production lines of `src/flash.rs`.
Counts concern the original 27 reported mutants, not every generated variant.
This report is incomplete: the three unresolved survivors are not claimed equivalent.

| Equivalent location | Mutation | Checkable reason |
|---|---|---|
| 164:26, `coexistence` | `\|\|` to `&&` | A pressure at or above the critical pressure is rejected by `saturation_p`, while a lower temperature at or above the critical temperature cannot satisfy both its strict subcritical-temperature constraint and the final `sat.t >= lo` check. |
| 167:21, `coexistence` | `<` to `<=` | At equality both branches assign exactly `fluid.t_crit` to `top`. |
| 251:11, `flash_px` | `>` to `>=` | A zero lower-end residual has already returned in the preceding endpoint loop. |
| 251:28, `flash_px` | `>` to `>=` | A zero upper-end residual has already returned in the preceding endpoint loop. |
| 266:15, `flash_px` | `>` to `>=` | A zero midpoint residual returns before the sign comparison. |
| 266:32, `flash_px` | `>` to `>=` | The initial lower residual is nonzero after the endpoint loop, and subsequent assignments use a midpoint residual that has passed the zero-return check. |

| Unresolved location | Mutation | Remaining question |
|---|---|---|
| 176:14, `coexistence` | `-` to `+` | This admits nearly coincident starts, but the final separation check still rejects trivial outputs; the tests do not establish that every newly admitted start is observationally redundant. |
| 183:30, `coexistence` | `-` to `+` | This weakens the final separation check; no tested search produced a newly admitted near-trivial saturation result, and the preceding start check alone does not prove equivalence. |
| 183:42, `coexistence` | `>` to `>=` | A counterexample requires a returned saturation density gap exactly equal to the computed tolerance; no such input or proof that it is unreachable has been established. |

| Killed locations | Mutation | Regression test |
|---|---|---|
| 136:22, 136:42, 138:19 | `>` to `>=` | `tests/mutants_1_flash.rs`: `critical_equalities` |
| 167:21 | `<` to `==` | private `subcritical_search_brackets`, with elevated caller critical metadata |
| 176:14 | `-` to `/` | private `density_scales` |
| 176:41, 176:54 | `*` to `+`, `*` to `/` | private `distinct_coexistence_and_bounds` and `density_scales` |
| 181:17, 182:17, 183:17 | `&&` to `\|\|` | private `subcritical_search_brackets`, with tight brackets outside coexistence |
| 183:30 | `-` to `/` | private `density_scales` |
| 183:64, 183:77 | `*` to `+`, `*` to `/` | private `distinct_coexistence_and_bounds` and `density_scales` |
| 201:34, 201:54 | `<` to `<=`, `>` to `>=` | private `mixture_tolerance_endpoints` |
| 230:41 | `>` to `>=` | `tests/mutants_1_flash.rs`: `equal_temperature_bracket` |
| 251:11 | `>` to `==` | `tests/mutants_1_flash.rs`: `endpoint_and_sign_brackets` |
| 266:32 | `>` to `==` | `tests/mutants_1_flash.rs`: `decreasing_enthalpy_bracket` |

Tests use exact ideal-gas cases and a made-up polynomial fluid from the existing
module example. Coexistence references come from the separate saturation solver;
density rescaling preserves the reduced equation and provides an independent
invariance check. Mixture tests construct the exact tolerance boundaries and
verify endpoint quality bits and rejection beyond the boundaries.

The prescribed full command was attempted, including a rerun. Initial scratch
builds exhausted `/tmp`; their unviable outcomes are not counted as kills.
Subsequent runs use repository-backed scratch storage and disable debug and
incremental data. Focused mutation runs build the unit and regression targets;
the project gate separately exercises the complete suite. The full 211-mutant
run did not finish; its results are not represented as a completed verification.

Final focused verification tested 72 variants: 59 caught, nine missed, four
unbuildable constructor replacements, and no timeouts. All nine survivors are
listed above: six equivalents and three unresolved cases. This confirms 18
kills among the original 27.

Validation: `tools/gate.sh` exited 0 and ended with `GATE GREEN`, using writable
build and tool caches under `target/`. Both std and no_std regression tests pass.
