Mutants not caught before this row: 7; killed by this row: 0; listed as equivalent: 7 (the rerun also showed 5 more in `spinodal`, listed below).

| Location | Mutation | Why equal |
|---|---|---|
| src/float.rs `f32_from_f64`, NaN/infinity return, col 36 | `sign \| 0x7f80_0000` to `^` | `sign` is bit 31 only and `0x7f80_0000` has bit 31 clear, so the two never share a bit. |
| src/float.rs `f32_from_f64`, NaN/infinity return, col 50 | `\| payload` to `^` | `payload` is at most 23 bits (`fraction >> 29`), so it shares no bit with `sign \| 0x7f80_0000`. |
| src/float.rs `f32_from_f64`, overflow return | `sign \| 0x7f80_0000` to `^` | `sign` is bit 31 only and `0x7f80_0000` has bit 31 clear, so the two never share a bit. |
| src/float.rs `f32_from_f64`, significand | `fraction \| (1 << 52)` to `^` | `fraction` is masked to 52 bits, so bit 52 is never set in it. |
| src/float.rs `f32_from_f64`, shift | `exponent < 897` to `<=` | At exponent 897 the first branch gives `926 - 897 = 29`, the same as the second branch. |
| src/float.rs `f32_from_f64`, result | `sign \| magnitude` to `^` | `magnitude` is at most `0x7f80_0000`, so bit 31 is clear and shares no bit with `sign`. |
| src/density.rs `branch`, line 71 | `!new.is_finite() \|\| new <= 0` to `&&` | A value that the `&&` form lets through is NaN, a negative number or zero, and the next `press` call returns `None` for it (`ln` is not finite), so `branch` still returns `None`. |
| src/density.rs `spinodal`, lines 192 and 202 (5 mutants) | `<` to `<=` in the sign tests | Zero is returned before each test (`sa == 0`, `sb == 0`, `sm == 0`) and the values are finite, so `x < 0` and `x <= 0` agree. |

