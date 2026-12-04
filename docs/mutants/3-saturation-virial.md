33 previously missed; 17 killed by this row; 16 equivalent.

Locations below use the production line and column from the supplied mutation list.
Only test modules in production files are changed.

| Location | Mutation | Code fact establishing equivalent returned values |
|---|---|---|
| density.rs:71:29 | `\|\|` to `&&` | Newly admitted nonpositive or NaN densities fail the following `press` evaluation, so the branch still returns `None`. |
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
| virial.rs:246:22 | `\|\|` to `&&` | A rounded endpoint midpoint either returns as an exact root or leaves the bracket unchanged through the 200-step limit, returning the same midpoint. |
| virial.rs:438:22 | `\|\|` to `&&` | A rounded endpoint midpoint either returns as an exact root or leaves the bracket unchanged through the 200-step limit, returning the same midpoint. |

The density input guard and last two mutations can add evaluations; the public return type exposes
neither an evaluation count nor an iteration count, and these entries describe
returned-value equivalence rather than equal execution cost.

Regressions use exact polynomial identities, exact endpoint mathematics, and changes
of reduced coordinates; no fixture values were added or edited.

The exact 33-site run initially caught 13 mutations; the final iteration rechecked
its 20 survivors and caught four, leaving precisely the 16 documented equivalents
(no timeouts); a separate four-site run also caught all four added regressions.
The broad 430-candidate scans were interrupted during validation; these counts
cover the 33 mutations supplied with this task, not every possible mutation.

| Killed locations | Mutation | Regression |
|---|---|---|
| density.rs:75:50, 76:72 | `*` to `/`; `>=` to `<` | `decreasing_noise_step_is_not_premature_convergence` |
| density.rs:142:70 | `*` to `/` | `close_density_roots_keep_the_vapor_bits` |
| density.rs:150:26 | `<` to `<=` | `stable_density_uses_vapor_on_an_exact_gibbs_tie` |
| density.rs:184:48 | `-` to `/` | `spinodal_scan_includes_the_upper_endpoint_from_both_directions` |
| saturation.rs:141:25, 141:43 | `&&` to `\|\|` (each) | `vaporization_rejects_overflow_between_finite_phase_properties` |
| saturation.rs:376:53 | `>` to `>=` | `equal_newton_densities_fail_the_ordering_guard` |
| saturation.rs:376:64 | `>` to `>=` | `zero_newton_vapor_density_fails_before_another_residual_evaluation` |
| saturation.rs:381:27, 382:27 | `/` to `*` (each) | `saturation_relative_steps_do_not_depend_on_density_units` |
| saturation.rs:387:19 | `-` to `+`; `-` to `/` | `saturation_rejects_a_trivial_solution` |
| saturation.rs:387:69 | `*` to `/` | `saturation_relative_steps_do_not_depend_on_density_units` |
| saturation.rs:396:32, 396:53 | `&&` to `\|\|` (each) | `saturation_output_overflow_is_not_a_success` |
| virial.rs:253:39 | `>` to `==` | `positive_lower_boyle_residual_keeps_the_bracket` |
