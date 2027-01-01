# C library

See the [C API guide](../docs/c-api.md) for installation and the function reference.

## Number types

The plain functions use `double`. Add `_f32` for `float` inputs, coefficient
records and results. Add `_ratio` to pass each scalar real input as
`rm_ratio { int64_t num; int64_t den; }`. Add `_i64` for `int64_t` scalar inputs.
An `int32_t` fits in `_i64` without loss. C silently converts an `int64_t` to
`double`, including above 2^53; `_i64` checks that conversion and reports an error
if it loses an integer. `_ratio` also refuses an integer ratio that `double`
cannot represent, even if the numerator and denominator have a common factor.
A zero denominator is an error. Negative denominators are accepted.
The `_f32` functions compute in 32 bits. The error detail record stays the same.
Density and damping exponents remain `uint32_t`; status codes remain `int32_t`.

The [shared number-form list](../docs/number-forms.tsv) marks all current ratio results
as rounded: these forms return the plain `double` result or output record.
They round each noninteger input ratio once to `double`. The current list has
no exact-result formula. No exact-result export is declared. Coefficient arrays
and input records keep their existing `double` layouts for `_ratio` and `_i64`;
the library uses caller storage and fixed stack buffers. Output and detail
ownership, error codes and units follow the plain call. On an error, output
stays unchanged. A value above the finite `float` range cannot be passed as a
finite `_f32` input: infinity is rejected by the input checks.

For example, the three calls below compute sublimation pressure at 260 K.
All three return code 0. The executable example is
[`number_types.c`](examples/number_types.c).

```c
float single = 0;
double ratio = 0, integer = 0;
rm_ratio temperature = {260, 1};
rm_helmholtz_sublimation_pressure_f32(260.0f, &single, NULL);
rm_helmholtz_sublimation_pressure_ratio(temperature, &ratio, NULL);
rm_helmholtz_sublimation_pressure_i64(INT64_C(260), &integer, NULL);
```

Printed with six significant digits, the outputs are:

```text
f32: 195.801 Pa
ratio: 195.802 Pa
i64: 195.802 Pa
```

No ratio or integer form exists for `melting_range`, which has no real input,
or for `reducing_gerg`, `reducing_lj`, `mixture_alpha`, `departure` and
`mixture_alpha_departure`, whose array and nested output forms are excluded
by the shared list. `ancillary_liquid_density_batch` and `surface_tension_batch`
have no C binding: their per-element result arrays have no current C layout.
`gerg_terms` has no direct C binding; the existing mixture departure interface
carries GERG terms. `check_correlation` and `propagate` have no standalone C
binding: the uncertainty interface supplies propagation through its existing
functions. `batch_kernel` and `force_scalar_kernel` are Rust dispatch helpers,
with no real inputs and no C entry point. These absent bindings have no C
number forms. A dash in the shared list never adds a C export.
