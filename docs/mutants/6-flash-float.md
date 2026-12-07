Previously uncaught: 19; killed by new tests: 1; listed as equivalent: 17; open (not killed, not equivalent): 1.

Source: cargo-mutants 27.1.0 on `src/flash.rs`, `src/float.rs` and `src/density.rs`.
Production code, fixtures and dependencies are unchanged.

## Killed

| Location | Mutation | Regression |
|---|---|---|
| `src/flash.rs:183` col 30 (`coexistence`) | `-` to `+` | `tests/mutants_6_flash_float.rs::trivial_saturation_pair_is_not_coexistence`: in f32, `saturation_p` collapses to a trivial pair inside the bracket, and the mutant reports it as a two-phase result at that temperature. |

## Equivalent

| Location | Mutation | Why no test can see it |
|---|---|---|
| `src/density.rs:71` col 29 (`branch`) | `\|\|` to `&&` | The changed guard lets only a NaN or a non-positive `new` through. On the next pass `press` returns `None` for them (non-finite `f`, or `ln` of a value <= 0 makes `k` non-finite), and that is the same `None` as before. |
| `src/density.rs:192` col 16 (`spinodal`) | `<` to `<=` | `sa == 0` returns `Ok(a)` just above, so `sa <= 0` and `sa < 0` agree here. |
| `src/density.rs:192` col 34 (`spinodal`) | `<` to `<=` | `sb == 0` returns `Ok(b)` just above, so `sb <= 0` and `sb < 0` agree here. |
| `src/density.rs:202` col 24 (`spinodal`) | `<` to `<=` | `sm == 0` returns `Ok(mid)` just above, so `sm <= 0` and `sm < 0` agree here. |
| `src/density.rs:202` col 42 (`spinodal`) | `<` to `<=` | `sa` is the initial nonzero value or a nonzero `sm`, because both zero cases return before this line. |
| `src/flash.rs:164` col 26 (`coexistence`) | `\|\|` to `&&` | When only one of `p >= p_crit` or `lo >= t_crit` holds, every grid temperature is `>= lo`, so `saturation_p` rejects each call (`p < p_crit` and `t0 < t_crit` are its input rules), and the function still returns `None`. |
| `src/flash.rs:167` col 21 (`coexistence`) | `<` to `<=` | When `hi == t_crit`, both branches give the same value for `top`. |
| `src/flash.rs:251` col 11 (`flash_px`) | `>` to `>=` | `a == 0` returns above, so `a >= 0` and `a > 0` agree. A NaN `a` gives `false` for both. |
| `src/flash.rs:251` col 28 (`flash_px`) | `>` to `>=` | `b == 0` returns above, so `b >= 0` and `b > 0` agree. A NaN `b` gives `false` for both. |
| `src/flash.rs:266` col 15 (`flash_px`) | `>` to `>=` | `g == 0` returns just above, so `g >= 0` and `g > 0` agree. A NaN `g` gives `false` for both. |
| `src/flash.rs:266` col 32 (`flash_px`) | `>` to `>=` | `a` is the nonzero start value or an earlier nonzero `g`. |
| `src/float.rs:172` col 36 (`f32_from_f64`) | `\|` to `^` | `sign` uses only bit 31 and `0x7f80_0000` uses only bits 23 to 30. The bits do not overlap, so XOR is the same as OR. |
| `src/float.rs:172` col 50 (`f32_from_f64`) | `\|` to `^` | `payload` is `fraction >> 29` < 2^23 (bits 0 to 22), which does not overlap bits 23 to 31 of the left operand. |
| `src/float.rs:175` col 36 (`f32_from_f64`) | `\|` to `^` | `sign` (bit 31) and `0x7f80_0000` (bits 23 to 30) do not overlap. |
| `src/float.rs:182` col 32 (`f32_from_f64`) | `\|` to `^` | `fraction` is masked to bits 0 to 51, so it never holds bit 52. |
| `src/float.rs:183` col 29 (`f32_from_f64`) | `<` to `<=` | At `exponent == 897` both branches give `shift = 29` (`926 - 897`). |
| `src/float.rs:193` col 25 (`f32_from_f64`) | `\|` to `^` | `magnitude` is at most `(1150 - 897) << 23` plus `2^24`, which is below 2^31, so it does not overlap the `sign` bit 31. |

## Open

| Location | Mutation | Status |
|---|---|---|
| `src/flash.rs:183` col 42 (`coexistence`) | `>` to `>=` | Not equivalent. To kill it, `saturation_p` must return a pair with `rho_l - rho_v` exactly equal to `1024 * EPSILON * rho_l` (`rho_l * 2^-13` in f32). The scan did not find such a pair. |
