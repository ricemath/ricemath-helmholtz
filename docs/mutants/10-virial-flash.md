31 mutants not caught before this row, 0 killed by this row, 31 listed as equivalent.

| Location | Mutation | Why no test can tell it apart |
|---|---|---|
| src/density.rs:71 col 29 | `\|\|` to `&&` | A step to a non-finite or non-positive density is not rejected, but the next `press` call then returns `None` (`ln` of a value at or below 0, or NaN, is not finite), and the stop test cannot pass first because `size <= 4 eps new` fails for `new <= 0`. |
| src/density.rs:192 col 16, col 34 | `<` to `<=` | `sa` and `sb` are both non-zero here, because the two `== ZERO` returns come first. |
| src/density.rs:202 col 24, col 42 | `<` to `<=` | `sm` is non-zero (its `== ZERO` return comes first) and `sa` is non-zero, so both comparisons agree. |
| src/flash.rs:164 col 26 | `\|\|` to `&&` | `saturation_p` rejects `p >= p_crit` and `t0 >= t_crit`, and every trial `t` is at least `min(hi, t_crit)`, so the search returns `None` either way. |
| src/flash.rs:167 col 21 | `<` to `<=` | At `hi == t_crit` both branches give `t_crit`. |
| src/flash.rs:183 col 42 | `>` to `>=` | Equality needs `rho_l - rho_v` to equal the rounded product `1024 eps rho_l` of two Newton outputs; no public input is known to give it. |
| src/flash.rs:251 col 11, col 28 | `>` to `>=` | `a` and `b` are non-zero here, because the loop above returns on a zero. |
| src/flash.rs:266 col 15, col 32 | `>` to `>=` | `g` is non-zero (`g == ZERO` returns first) and `a` is never zero. |
| src/float.rs:172 col 36, col 50 | `\|` to `^` | `sign`, `0x7f80_0000` and `payload` (23 bits) share no bit, so OR and XOR agree. |
| src/float.rs:175 col 36 | `\|` to `^` | `sign` (bit 31) and `0x7f80_0000` (bits 23 to 30) share no bit. |
| src/float.rs:182 col 32 | `\|` to `^` | `fraction` is below 2^52 and the other operand is 2^52, so OR and XOR agree. |
| src/float.rs:183 col 29 | `<` to `<=` | At `exponent == 897` the subnormal shift `926 - 897` is 29, the same as the normal shift. |
| src/float.rs:193 col 25 | `\|` to `^` | `magnitude` is below 2^31 (exponent at most 1150 gives at most 254 << 23), so it shares no bit with `sign`. |
| src/saturation.rs:379 col 23 | `>` to `>=` | When `el == ev` both branches give the same value for `e`. |
| src/saturation_p.rs:141 col 29 | `>` to `>=` | When `relative == e` the assignment stores the same value. |
| src/saturation_p.rs:292 col 21 | `<` to `<=` | `residual == ZERO` returns on the line before, so `residual < 0` and `residual <= 0` agree. |
| src/virial.rs:235 col 14, col 34 | `>` to `>=` | `b_lo` and `b_hi` are non-zero here, because the `abs() <= 0` returns come first. |
| src/virial.rs:246 col 22 | `\|\|` to `&&` | `mid <= lo` and `mid >= hi` cannot both hold since `lo < hi`; with `&&` the loop repeats the same `mid` and returns it after 200 passes. |
| src/virial.rs:253 col 19, col 39 | `>` to `>=` | `b_mid` (zero returns first) and `b_lo` (always a former non-zero `b_mid`) are non-zero. |
| src/virial.rs:430 col 14, col 34 | `>` to `>=` | `f_lo` and `f_hi` are non-zero here, because the `== ZERO` returns come first. |
| src/virial.rs:438 col 22 | `\|\|` to `&&` | Same as src/virial.rs:246: the two tests cannot both hold, and the repeated `mid` is returned unchanged. |
| src/virial.rs:445 col 19, col 39 | `>` to `>=` | `f_mid` and `f_lo` are non-zero, as the zero returns come first. |

The f32 tests in `tests/mutants_10_virial_flash.rs` guard the narrowing code beside the float entries. The row found no case where the real code is wrong. The mutation tool was not re-run in this session; the entries come from reading the code and, for src/density.rs:71, from a sweep of 100000 solves whose results did not change under the mutation.
