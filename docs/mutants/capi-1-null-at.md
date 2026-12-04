Mutants not caught before this row: 11; killed by this row: 11; listed as equivalent: 0.

Every mutant is killed by a test in the `mutant_tests` module of `capi/src/lib.rs` (the helpers are private) and by `capi/tests/mutants_1_null_at.rs`.

| Location | Mutation | Test |
|---|---|---|
| `Fault::at` col 57 | `&` to `^` or `\|` | `at_keeps_kind_when_index_overflows` |
| `density_flash_of` | delete `Single` arm | `density_flash_single_arm` |
| `density_flash_of` | delete `TwoPhase` arm | `density_flash_two_phase_arm` |
| `check_fields` | body `Ok(())`, delete `InvalidInput` arm | `check_fields_reports_invalid_input_only` |
| `IsNull for *const T` | `null` to `true` or `false` | `is_null_per_type` |
| `IsNull for f64`, `f32`, `usize` | `null` to `true` | `is_null_per_type` |

## TIMEOUT: `copy_text` `-=` to `/=`

In the real code `len` falls by 1 until `is_char_boundary` holds, and index 0 is always a boundary, so the loop stops. With `/= 1`, `len` does not change, so for a cut inside a multi-byte character the loop never stops. No limit stops it: this is a hang of the changed code, not a fault of the real code. `copy_text_cuts_at_char_boundary_and_keeps_nul` passes on the real code and does not finish on the changed one. No code change is made in this row.
