Previously uncaught: 34; killed by new tests: 2; proven equivalent: 30.

Two returned-gap mutations remain unresolved, so this row is partial.
Production code, fixtures, and dependencies are unchanged.

| Killed location | Mutation | Regression |
|---|---|---|
| float.rs:170:46 | `>>` to `<<` | `tests/mutants_5_virial_flash.rs::narrowing_preserves_nan_payload_and_quiets_signaling_nan` checks signed NaN payload bits. |
| flash.rs:176:14 | `-` to `+` | `flash::mutants_1_tests::near_critical_f32_phases_are_distinct` rejects false splits near the exact critical density. |

Locations use the packet's unchanged production line numbers.

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| density.rs:71:29 | logical OR to AND | A newly admitted nonpositive density cannot meet the nonnegative step tolerance and the next pressure evaluation rejects its domain or nonfinite logarithm, so the branch still returns None. |
| density.rs:192:16 | `<` to `<=` | Both endpoint stiffnesses have already returned on zero and are finite. |
| density.rs:192:34 | `<` to `<=` | Both endpoint stiffnesses have already returned on zero and are finite. |
| density.rs:202:24 | `<` to `<=` | Midpoint stiffness has already returned on zero and is finite. |
| density.rs:202:42 | `<` to `<=` | The saved endpoint stiffness is finite and nonzero, including after each update. |
| flash.rs:164:26 | logical OR to AND | If either guard alone holds, saturation_p rejects supercritical pressure or its subcritical returned temperature cannot satisfy the lower bound. |
| flash.rs:167:21 | `<` to `<=` | At equality both branches assign the identical critical temperature. |
| flash.rs:251:11 | `>` to `>=` | The lower endpoint residual has already returned on zero. |
| flash.rs:251:28 | `>` to `>=` | The upper endpoint residual has already returned on zero. |
| flash.rs:266:15 | `>` to `>=` | The midpoint residual has already returned on zero. |
| flash.rs:266:32 | `>` to `>=` | The saved lower residual is nonzero initially and after every update. |
| float.rs:172:36 | OR to XOR | The sign and infinity exponent occupy disjoint bits. |
| float.rs:172:50 | OR to XOR | The sign/exponent mask and the payload occupy disjoint bits. |
| float.rs:175:36 | OR to XOR | The sign and infinity exponent occupy disjoint bits. |
| float.rs:182:32 | OR to XOR | The masked fraction excludes the inserted hidden bit at position 52. |
| float.rs:183:29 | `<` to `<=` | At exponent 897 both shift expressions produce 29. |
| float.rs:193:25 | OR to XOR | The rounded magnitude never sets the sign bit. |
| saturation.rs:379:23 | `>` to `>=` | Equal finite nonnegative relative steps give the same maximum whichever operand is selected. |
| saturation_p.rs:141:29 | `>` to `>=` | Assigning an equal nonnegative relative error preserves the running maximum. |
| saturation_p.rs:292:21 | `<` to `<=` | The zero residual has already returned before the sign comparison. |
| virial.rs:235:14 | `>` to `>=` | The finite lower Boyle residual has already returned on zero. |
| virial.rs:235:34 | `>` to `>=` | The finite upper Boyle residual has already returned on zero. |
| virial.rs:246:22 | logical OR to AND | A rounded midpoint at an endpoint repeats that successfully evaluated endpoint with an unchanged bracket until the same midpoint is returned after 200 steps. |
| virial.rs:253:19 | `>` to `>=` | The finite midpoint Boyle residual has already returned on zero. |
| virial.rs:253:39 | `>` to `>=` | The saved lower Boyle residual is nonzero initially and after every update. |
| virial.rs:430:14 | `>` to `>=` | The finite lower inversion residual has already returned on zero. |
| virial.rs:430:34 | `>` to `>=` | The finite upper inversion residual has already returned on zero. |
| virial.rs:438:22 | logical OR to AND | A rounded midpoint at an endpoint repeats that successfully evaluated endpoint with an unchanged bracket until the same midpoint is returned after 200 steps. |
| virial.rs:445:19 | `>` to `>=` | The finite midpoint inversion residual has already returned on zero. |
| virial.rs:445:39 | `>` to `>=` | The saved lower inversion residual is nonzero initially and after every update. |

| Unresolved location | Mutation | Remaining proof |
|---|---|---|
| flash.rs:183:30 | `-` to `+` | This removes the returned-density separation filter; the phase-stability grids have not exposed a false split specific to this change. |
| flash.rs:183:42 | `>` to `>=` | A witness must return a gap exactly equal to `1024 eps rho_l`; no witness or equivalence proof is established. |

The unrestricted six-module scan was started with two workers (the repository
CPU limit); its baseline passed, but its 928 mutations exceed the session budget.
A filtered scan completed all 34 packet mutations: 1 caught, 33 missed, no timeouts.
That scan preceded the near-critical test. The final coexistence-only scan with
that test completed three mutations: 1 caught (`176:14`), 2 missed, no timeouts.
The 30 equivalent mutants and the two unresolved mutants account for the remaining
32 misses. Mutation output and build artifacts are not committed.

All new conversion tests pass; all private flash tests pass. The final near-critical
test takes 0.67 seconds. The final no_std run passes all 38 unit tests in 2.34
seconds and both new integration tests in under 0.01 seconds.
The declared gate is run with writable caches under ignored `target/`, because
the default staticcheck cache is read-only in the execution environment.

An exploratory f32 case exposed an existing production defect, left unchanged:
with the unit-test polynomial fluid, `p = p_crit * (1 - 64 eps)` and
`coexistence(fluid, p, 0.9999, 1)` returns temperature `0.99999845`, liquid
`0.9883764`, vapor `0.98824084`, and one iteration. Both densities are below
the exact critical density 1, so this is a spurious split on the vapor branch.
The returned-gap filter at `flash.rs:183` admits it; `saturation_p` can accept
rounded zero Newton steps for nearly coincident starts. The failing exploratory
case is recorded here rather than committing a failing test or changing production.

The full gate did not finish within the session budget. Its last observed stage
was Python binding tests, after Go cross builds passed; GATE GREEN was not observed.
