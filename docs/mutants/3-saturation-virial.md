33 previously missed; confirmed killed: pending; equivalent: 16; remaining verification: pending.

Locations below use the production line and column from the supplied mutation list.
Only test modules in production files are changed.

| Location | Mutation | Code fact establishing equivalent returned values |
|---|---|---|
| density.rs:71:29 | `||` to `&&` | Newly admitted nonpositive or NaN densities fail the following `press` evaluation, so the branch still returns `None`. |
| density.rs:192:16 | `<` to `<=` | `sa == 0` returns before the sign comparison. |
| density.rs:192:34 | `<` to `<=` | `sb == 0` returns before the sign comparison. |
| density.rs:202:24 | `<` to `<=` | `sm == 0` returns before the sign comparison. |
| density.rs:202:42 | `<` to `<=` | `sa` starts nonzero and is replaced only by a nonzero `sm`. |
| saturation.rs:383:23 | `>` to `>=` | Equal nonnegative relative errors select equal values for `e`. |
| virial.rs:235:14 | `>` to `>=` | The lower endpoint's zero residual returns before this comparison. |
| virial.rs:235:34 | `>` to `>=` | The upper endpoint's zero residual returns before this comparison. |
| virial.rs:253:19 | `>` to `>=` | The midpoint's zero residual returns before this comparison. |
| virial.rs:253:39 | `>` to `>=` | The lower residual is nonzero initially and is updated only from a nonzero midpoint. |
| virial.rs:430:14 | `>` to `>=` | The lower endpoint's zero residual returns before this comparison. |
| virial.rs:430:34 | `>` to `>=` | The upper endpoint's zero residual returns before this comparison. |
| virial.rs:445:19 | `>` to `>=` | The midpoint's zero residual returns before this comparison. |
| virial.rs:445:39 | `>` to `>=` | The lower residual is nonzero initially and is updated only from a nonzero midpoint. |
| virial.rs:246:22 | `||` to `&&` | A rounded endpoint midpoint either returns as an exact root or leaves the bracket unchanged through the 200-step limit, returning the same midpoint. |
| virial.rs:438:22 | `||` to `&&` | A rounded endpoint midpoint either returns as an exact root or leaves the bracket unchanged through the 200-step limit, returning the same midpoint. |

The last two mutations can add repeated evaluations; the public return type exposes
neither an evaluation count nor an iteration count, and these entries describe
returned-value equivalence rather than equal execution cost.

Regressions use exact polynomial identities, exact endpoint mathematics, and changes
of reduced coordinates; no fixture values were added or edited.
