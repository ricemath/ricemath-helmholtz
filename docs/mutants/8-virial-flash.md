Not caught before this row: 30; killed by this row: 0; listed as equivalent: 29; open (not killed, not proved equivalent): 1.

The tests in `tests/mutants_8_virial_flash.rs` pin the zero-end returns of the two virial
temperature solvers. They pass on the real code and on the equivalent mutants.

## Equivalent mutants

| Location | Function | Mutation | Why the result cannot change |
|---|---|---|---|
| density.rs:71:29 | `branch` | `\|\|` to `&&` | A NaN, zero or negative `new` that is now admitted cannot pass the stop test, and the next `press` call (or the end of the loop) gives `None`, while infinities are still rejected. |
| density.rs:192:16 | `spinodal` | `<` to `<=` | `sa == 0` returns before this comparison. |
| density.rs:192:34 | `spinodal` | `<` to `<=` | `sb == 0` returns before this comparison. |
| density.rs:202:24 | `spinodal` | `<` to `<=` | `sm == 0` returns before this comparison. |
| density.rs:202:42 | `spinodal` | `<` to `<=` | `sa` is nonzero on entry and is replaced only by a nonzero `sm`. |
| flash.rs:164:26 | `coexistence` | `\|\|` to `&&` | `saturation_p` rejects `p >= p_crit`, and its result has `t < t_crit`, so it cannot meet `sat.t >= lo` when `lo >= t_crit`. |
| flash.rs:167:21 | `coexistence` | `<` to `<=` | At `hi == t_crit` both arms give the same `top`. |
| flash.rs:251:11 | `flash_px` | `>` to `>=` | A zero lower-end residual returns in the endpoint loop. |
| flash.rs:251:28 | `flash_px` | `>` to `>=` | A zero upper-end residual returns in the endpoint loop. |
| flash.rs:266:15 | `flash_px` | `>` to `>=` | `g == 0` returns before this comparison. |
| flash.rs:266:32 | `flash_px` | `>` to `>=` | `a` is nonzero after the endpoint loop and is replaced only by a nonzero `g`. |
| float.rs:172:36 | `f32_from_f64` | `\|` to `^` | `sign` is bit 31 only and `0x7f80_0000` has bit 31 clear. |
| float.rs:172:50 | `f32_from_f64` | `\|` to `^` | `payload` is `fraction >> 29`, below bit 23, so it shares no bit with the sign or the exponent. |
| float.rs:175:36 | `f32_from_f64` | `\|` to `^` | `sign` and `0x7f80_0000` share no bit. |
| float.rs:182:32 | `f32_from_f64` | `\|` to `^` | `fraction` is masked below bit 52 and the added bit is bit 52. |
| float.rs:183:29 | `f32_from_f64` | `<` to `<=` | At `exponent == 897` both arms give `shift == 29`. |
| float.rs:193:25 | `f32_from_f64` | `\|` to `^` | `magnitude` is at most `0x7f80_0000`, so it never sets the sign bit. |
| saturation.rs:379:23 | `saturation_t` | `>` to `>=` | When `el == ev` both arms give the same value. |
| saturation_p.rs:141:29 | `halve_step` | `>` to `>=` | Assigning an equal `relative`, which is never negative zero, leaves `e` with the same bits. |
| saturation_p.rs:292:21 | `ancillary_temperature` | `<` to `<=` | `residual == 0` returns before this comparison. |
| virial.rs:235:14 | `boyle_temperature` | `>` to `>=` | A zero `b_lo` returns earlier. |
| virial.rs:235:34 | `boyle_temperature` | `>` to `>=` | A zero `b_hi` returns earlier. |
| virial.rs:246:22 | `boyle_temperature` | `\|\|` to `&&` | A midpoint equal to one end has that end's sign, so the bracket does not change and the 200-step limit returns the same `mid`. |
| virial.rs:253:19 | `boyle_temperature` | `>` to `>=` | A zero `b_mid` returns before this comparison. |
| virial.rs:253:39 | `boyle_temperature` | `>` to `>=` | `b_lo` is nonzero on entry and is replaced only by a nonzero `b_mid`. |
| virial.rs:430:14 | `joule_thomson_inversion_zero_density` | `>` to `>=` | A zero `f_lo` returns earlier. |
| virial.rs:438:22 | `joule_thomson_inversion_zero_density` | `\|\|` to `&&` | A midpoint equal to one end has that end's sign, so the bracket does not change and the 200-step limit returns the same `mid`. |
| virial.rs:445:19 | `joule_thomson_inversion_zero_density` | `>` to `>=` | A zero `f_mid` returns before this comparison. |
| virial.rs:445:39 | `joule_thomson_inversion_zero_density` | `>` to `>=` | `f_lo` is nonzero on entry and is replaced only by a nonzero `f_mid`. |

## Open mutant

| Location | Function | Mutation | Status |
|---|---|---|---|
| flash.rs:183:42 | `coexistence` | `>` to `>=` | It differs only when `saturation_p` returns `rho_l - rho_v` exactly equal to `1024 * EPSILON * rho_l`; a search with made-up `f32` fluids came within 0.07 `EPSILON * rho_l` of that value but found no exact case. |

## Mutant with a test run over 120 seconds

| Location | Function | Mutation | Loop limit |
|---|---|---|---|
| virial.rs:430:34 | `joule_thomson_inversion_zero_density` | `>` to `>=` | Equivalent (a zero `f_hi` returns earlier); the only loop after it is `for _ in 0..200`, so it always stops. |
