Not caught before this row: 28; killed by this row: 0; listed as equivalent: 27; open (not killed, not proved equivalent): 1.

Source: cargo-mutants 27.1.0 on `src/virial.rs`, `src/flash.rs`, `src/density.rs`, `src/float.rs`,
`src/saturation_p.rs` and `src/saturation.rs`. Production code, fixtures and dependencies are unchanged.
The new file `tests/mutants_7_virial_flash.rs` pins the `f32` narrowing bits at the normal/subnormal
exponent limit and the sign bit of special values; those tests pass on the real code and on each
equivalent narrowing mutant below, as an equivalent mutant must.

## Equivalent mutants

| Location | Function | Mutation | Why the result cannot change |
|---|---|---|---|
| density.rs:71:29 | `branch` | `\|\|` to `&&` | A newly admitted zero or negative density fails the step tolerance (its right side is not positive) and the next `press` call rejects it, so `branch` still returns `None`; NaN and infinities stay rejected by `new > rho_max` or fail `press`. |
| density.rs:192:16 | `spinodal` | `<` to `<=` | `sa == 0` returns at line 186 before this comparison. |
| density.rs:192:34 | `spinodal` | `<` to `<=` | `sb == 0` returns at line 189 before this comparison. |
| density.rs:202:42 | `spinodal` | `<` to `<=` | `sa` is nonzero on entry and is replaced only by an `sm` that passed the `sm == 0` return. |
| flash.rs:164:26 | `coexistence` | `\|\|` to `&&` | `saturation_p` rejects a pressure at or above critical, and `lo >= t_crit` cannot admit a subcritical result that also meets `sat.t >= lo`. |
| flash.rs:167:21 | `coexistence` | `<` to `<=` | At `hi == t_crit` both branches assign the same value `t_crit` to `top`. |
| flash.rs:251:11 | `flash_px` | `>` to `>=` | A zero lower-end residual has already returned in the endpoint loop. |
| flash.rs:251:28 | `flash_px` | `>` to `>=` | A zero upper-end residual has already returned in the endpoint loop. |
| flash.rs:266:15 | `flash_px` | `>` to `>=` | A zero midpoint residual returns at line 259 before this comparison. |
| flash.rs:266:32 | `flash_px` | `>` to `>=` | `a` is nonzero after the endpoint loop and is replaced only by a nonzero midpoint residual. |
| float.rs:172:36 | `f32_from_f64` | `\|` to `^` | `sign` is bit 31 only and `0x7f80_0000` has bit 31 clear, so the bits are disjoint. |
| float.rs:172:50 | `f32_from_f64` | `\|` to `^` | `payload` is `fraction >> 29`, at most 23 bits, disjoint from the sign and exponent bits. |
| float.rs:183:29 | `f32_from_f64` | `<` to `<=` | At `exponent == 897` both arms give `shift == 29`. |
| float.rs:193:25 | `f32_from_f64` | `\|` to `^` | `magnitude` is below `2^31` (at most `0x7f80_0000`), so it never sets the sign bit. |
| saturation.rs:379:23 | `saturation_t` | `>` to `>=` | When `el == ev` both arms give the same value, and NaN makes both comparisons false. |
| saturation_p.rs:141:29 | `halve_step` | `>` to `>=` | Assigning an equal nonnegative `relative` leaves the running maximum `e` with the same bits (positive zero included, since `value > 0`). |
| saturation_p.rs:292:21 | `ancillary_temperature` | `<` to `<=` | A zero residual has already returned at line 289. |
| virial.rs:235:14 | `boyle_temperature` | `>` to `>=` | A zero `b_lo` has already returned at line 229. |
| virial.rs:235:34 | `boyle_temperature` | `>` to `>=` | A zero `b_hi` has already returned at line 232. |
| virial.rs:246:22 | `boyle_temperature` | `\|\|` to `&&` | A midpoint rounded onto an endpoint gives that endpoint's sign, so the bracket stays unchanged until the 200-step limit returns the same `mid`. |
| virial.rs:253:19 | `boyle_temperature` | `>` to `>=` | A zero `b_mid` returns at line 250 before this comparison. |
| virial.rs:253:39 | `boyle_temperature` | `>` to `>=` | `b_lo` is nonzero on entry and is replaced only by a nonzero `b_mid`. |
| virial.rs:430:14 | `joule_thomson_inversion_zero_density` | `>` to `>=` | A zero `f_lo` has already returned at line 424. |
| virial.rs:430:34 | `joule_thomson_inversion_zero_density` | `>` to `>=` | A zero `f_hi` has already returned at line 427. |
| virial.rs:438:22 | `joule_thomson_inversion_zero_density` | `\|\|` to `&&` | A midpoint rounded onto an endpoint gives that endpoint's sign, so the bracket stays unchanged until the 200-step limit returns the same `mid`. |
| virial.rs:445:19 | `joule_thomson_inversion_zero_density` | `>` to `>=` | A zero `f_mid` returns at line 442 before this comparison. |
| virial.rs:445:39 | `joule_thomson_inversion_zero_density` | `>` to `>=` | `f_lo` is nonzero on entry and is replaced only by a nonzero `f_mid`. |

## Open mutant

| Location | Function | Mutation | Status |
|---|---|---|---|
| flash.rs:183:42 | `coexistence` | `>` to `>=` | Differs only when a returned `saturation_p` pair has `rho_l - rho_v` exactly equal to `1024 * EPSILON * rho_l`; `saturation_p` has no trivial-solution guard, so this is not proved unreachable, and no input that reaches it was found. |

## Mutants with a test run over 120 seconds

| Location | Function | Mutation | Loop limit |
|---|---|---|---|
| density.rs:202:24 | `spinodal` | `<` to `<=` | Equivalent (`sm == 0` returns at line 199 first); the bisection is `for _ in 0..200` inside `for i in 1..=512`, so it always stops. |
| float.rs:175:36 | `f32_from_f64` | `\|` to `^` | Equivalent (sign bit and `0x7f80_0000` are disjoint); the function has no loop. |
| float.rs:182:32 | `f32_from_f64` | `\|` to `^` | Equivalent (`fraction` is masked below bit 52, the hidden bit is bit 52); the function has no loop. |

All three are equivalent to the real code, so the over-time runs come from the length of the full
test suite under load, not from a loop without limit. No changed line found here can make a loop
run with no limit.
