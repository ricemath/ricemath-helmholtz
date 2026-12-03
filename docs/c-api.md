# C library

`capi/` is a thin, stateless layer over the Rust crate: it has no formulas of
its own. Every successful numerical result has the bits of the corresponding
Rust result at the same precision. The layer allocates nothing; it copies terms
into fixed stack buffers of `RM_HELMHOLTZ_MAX_TERMS` (64) entries per array.
Caller arrays are read only and are not retained after the call.

No fluid coefficient set comes with the library. Supply your own coefficients
with appropriate provenance; see [PLAN.md](../PLAN.md). The example uses made-up
test data and makes no claim about a real fluid.

## Build and link

Build the static and shared host libraries from the checkout root:

```sh
cargo build --release -p ricemath-helmholtz-capi
```

Include `ricemath_helmholtz.h` in your C99 program. On Linux, link statically:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_helmholtz_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link to the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_helmholtz_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

For a microcontroller, install the target toolchain and build a `no_std` static library:

```sh
cargo rustc --release -p ricemath-helmholtz-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

That artifact includes a panic handler that loops. Link only one Rust static
library into the firmware. Size the stack for the fixed term buffers as well as
the solver; measure stack use in your release configuration before deployment.

The checked-in header is generated from `capi/src/lib.rs`:

```sh
python3 -I tools/gen_capi.py
```

The gate checks that regeneration produces the same header. Use that header for
field layouts and prototypes rather than writing declarations yourself.
`rm_helmholtz_version()` returns a static NUL-terminated core version string.
Do not free it or the strings returned by `rm_helmholtz_error_kind_name`.

## Names and arguments

`rm_helmholtz_<function>` uses `double` (Rust `f64`); the `_f32` suffix uses
`float` (Rust `f32`), including all coefficient and result structs.
Arguments follow the Rust function order, with each term slice replaced by a
pointer followed by a `size_t` length, then an `out` pointer, then an optional
`rm_helmholtz_error_detail *detail`. All 37 numerical functions return `int32_t`
status codes. The three fixed helpers `error_kind`, `error_kind_name` and
`version` have no detail argument.

## Caller structs

Below, names omit the `rm_helmholtz_` prefix. Each floating-point member uses the
precision of its struct; integer density and damping exponents are `uint32_t`.
Coefficients and reduced variables are dimensionless. These are the rules of
[src/fluid.rs](../src/fluid.rs), checked on every call that uses the data.

| Term struct | Fields and rules |
|---|---|
| `ideal_power` | `n`, `t`: finite, either sign; contributes `n tau^t`. |
| `planck_einstein` | `v`: finite; `theta`: finite and positive. |
| `power_term` | `n`, `t`: finite; `d`: 1 through 64; `l`: 0 through 64. `l = 0` means no damping and `gamma` is unused; otherwise `gamma` must be finite and positive. |
| `gauss_term` | `n`, `t`, `gamma`, `epsilon`: finite; `d`: 1 through 64; `eta`, `beta`: finite and nonnegative. |
| `nonanalytic_term` | All fields finite; `n`: either sign; `a >= 1`; `b > 0`; `0 < beta <= 0.5`; `big_a`, `big_b`, `big_c`, `big_d` positive. |
| `ancillary_term` | `n`: finite; `t`: finite and positive. |

`ideal` holds finite `a1` (entropy reference), `a2` (energy reference) and `c`
(coefficient of `ln(tau)`, with `c + 1 = cp0/R` without other terms).
Its `power`, `power_len` pair describes ideal power terms; `planck`, `planck_len`
describes Planck-Einstein terms. The base is
`ln(delta) + a1 + a2 tau + c ln(tau)`.

`residual` holds `power`, `power_len`; `gauss`, `gauss_len`; and `nonanalytic`,
`nonanalytic_len`. The residual sum is `(power + gauss) + nonanalytic`, in slice
order within each kind. Each array independently has at most 64 entries.
Nested arrays with zero length may be `NULL`; a top-level term-array argument
must be nonnull even at zero length. Nonempty arrays require readable storage.

`fluid` embeds `ideal` and `residual`, plus these eight finite positive constants:

| Field | Meaning and unit |
|---|---|
| `t_red` | Reducing temperature, K; `tau = t_red / T`. |
| `rho_red` | Reducing molar density, mol/m^3; `delta = rho / rho_red`. |
| `r` | Molar gas constant, J/(mol K). |
| `molar_mass` | Molar mass, kg/mol; used for sound speed. |
| `t_crit` | Critical temperature, K. |
| `p_crit` | Critical pressure, Pa. |
| `rho_crit` | Critical molar density, mol/m^3. |
| `rho_max` | Maximum solver search density, mol/m^3; must exceed `rho_crit`. |

These mathematical checks do not establish physical accuracy or the validity
range of a caller model.

## Results, phases and functions

`derivs` holds `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`: reduced Helmholtz
energy and its plain first and second partial derivatives in delta and tau.
All are dimensionless, without multipliers of delta or tau.

`state_values` holds `p` (Pa), `z` (dimensionless), `u`, `h`, `a`, `g` (J/mol),
`s`, `cv`, `cp` (J/(mol K)), `w` (m/s), `dp_drho` (Pa m^3/mol), `dp_dt` (Pa/K)
and `ln_phi` (dimensionless).
`saturation_values` holds `p` (Pa), `rho_l`, `rho_v` (mol/m^3) and `iterations`
(`uint32_t`). `saturation_p_values` replaces `p` with `t` (K).
`flash_values` holds `phase` (`int32_t`), `rho` (mol/m^3) and a full `state`.

Density input codes are `RM_HELMHOLTZ_PHASE_LIQUID = 0` (largest mechanically
stable root), `RM_HELMHOLTZ_PHASE_VAPOR = 1` (smallest stable root), and
`RM_HELMHOLTZ_PHASE_STABLE = 2` (least Gibbs energy, vapor on a tie).
Flash output codes are `RM_HELMHOLTZ_FLASH_LIQUID = 0`,
`RM_HELMHOLTZ_FLASH_VAPOR = 1`, `RM_HELMHOLTZ_FLASH_SUPERCRITICAL = 2`.
Flash gives a single-phase state, with vapor on the saturation line.

This table omits the common name prefix and final `out, detail` arguments.
Temperatures are K, densities mol/m^3, pressures Pa; `delta`, `tau` are dimensionless.

| Rust module | C function | Input arguments | Output and units |
|---|---|---|---|
| ideal | `alpha0` | `ideal, delta, tau` | `derivs`, dimensionless |
| residual | `power_terms` | `terms, terms_len, delta, tau` | `derivs`, dimensionless |
| residual | `gauss_terms` | `terms, terms_len, delta, tau` | `derivs`, dimensionless |
| residual | `nonanalytic_terms` | `terms, terms_len, delta, tau` | `derivs`, dimensionless |
| residual | `alphar` | `residual, delta, tau` | `derivs`, dimensionless |
| state | `state` | `fluid, t, rho` | `state_values`, units above |
| density | `density_pt` | `fluid, p, t, phase` | Scalar density, mol/m^3 |
| saturation | `saturation_t` | `fluid, t, rho_l0, vapor_start` | `saturation_values`: Pa, mol/m^3, count |
| saturation_p | `saturation_p` | `fluid, p, t0, rho_l0, vapor_start` | `saturation_p_values`: K, mol/m^3, count |
| ancillary | `ancillary_pressure` | `terms, terms_len, t_crit, p_crit, t` | Scalar pressure, Pa |
| ancillary | `ancillary_liquid_density` | `terms, terms_len, t_crit, rho_crit, t` | Scalar density, mol/m^3 |
| ancillary | `ancillary_vapor_density` | `terms, terms_len, t_crit, rho_crit, t` | Scalar density, mol/m^3 |
| virial | `virial_b` | `fluid, t` | Scalar B, m^3/mol |
| virial | `virial_c` | `fluid, t` | Scalar C, m^6/mol^2 |
| virial | `boyle_temperature` | `fluid, t_lo, t_hi` | Scalar temperature, K |
| flash | `flash_pt` | `fluid, p, t` | `flash_values`: phase, mol/m^3, state |

`alpha0` requires positive delta and tau; residual functions allow delta zero
and require positive tau. State, density, flash and virial scalar inputs must
be finite and positive. Saturation requires subcritical T or p, and positive
start densities with liquid greater than vapor; `t0` must be below `t_crit`.
Ancillaries require `0 < t <= t_crit`. Boyle bounds require `0 < t_lo < t_hi`
and a sign change in B, or a zero endpoint. Solvers search `(0, rho_max]`.
See [spec/](../spec/) for full domains and numerical failure conditions.


The appended exports also have `_f32` twins, use the same pointer and detail
contract, and retain the existing export order:

| C function | Inputs before `out, detail` | Output |
|---|---|---|
| `surface_tension`, `surface_tension_dt` | `terms, terms_len, t_crit, t` | Scalar N/m, or N/(m K) |
| `ancillary_pressure_dt` | `terms, terms_len, t_crit, p_crit, t` | Scalar Pa/K |
| `ancillary_liquid_density_dt`, `ancillary_vapor_density_dt` | `terms, terms_len, t_crit, rho_crit, t` | Scalar mol/(m^3 K) |
| `sinh_cosh_terms` | `sinh, sinh_len, cosh, cosh_len, tau` | `derivs` |
| `double_exp_terms` | `terms, terms_len, delta, tau` | `derivs` |
| `spinodal_densities` | `fluid, t` | `spinodal`: two density roots in core order |
| `ancillary_temperature` | `terms, terms_len, t_crit, p_crit, t_min, p` | Scalar K |
| `saturation_p_from_ancillary` | `fluid, pressure, pressure_len, liquid, liquid_len, vapor, vapor_len, t_min, p` | `saturation_p_values` |

`double_exp_term` fields are `n, d, t, ld, gd, lt, gt`; `d, ld, lt` are
`uint32_t`, the others use the selected precision. Both damping coefficients
are positive. `spinodal` fields `rho_v, rho_l` retain the core array order.

The state, saturation, flash and virial additions retain this order and have `_f32` twins:

| C function | Inputs before `out, detail` | Output |
|---|---|---|
| `state_derived` | `fluid, t, rho` | `state_derived_values`: kappa_t, alpha_p, mu_jt, kappa_s, gamma, kappa_isentropic |
| `vaporization` | `fluid, t, rho_l0, rho_v0` | `vaporization_values`: sat, dh, ds, dp_dt |
| `saturation_slopes` | `fluid, t, liquid0, vapor0` | `saturation_slopes_values`: vap, drho_l_dt, drho_v_dt, dh_l_dt, dh_v_dt, c_sat_l, c_sat_v |
| `flash_ph`, `flash_ps` | `fluid, p, h` (or `s`), `t_lo, t_hi` | `px_flash`: t, rho, quality (NaN for a single phase) |
| `flash_tq` | `fluid, t, quality, rho_l0, vapor_start` | `quality_flash`: t, p, rho_l, rho_v, rho, u, h, s |
| `flash_pq` | `fluid, p, quality, t0, rho_l0, vapor_start` | `quality_flash` |
| `flash_trho` | `fluid, t, rho, rho_l0, vapor_start` | `density_flash`: phase, quality, state, flash |
| `virial_b_dt` | `fluid, t` | Scalar m^3/(mol K) |
| `joule_thomson_zero_density` | `fluid, t` | Scalar K/Pa |
| `joule_thomson_inversion_zero_density` | `fluid, t_lo, t_hi` | Scalar K |

Nested `sat` and `vap` use the existing saturation and vaporization layouts.
Density flash phase 0 selects `state`; phase 1 selects `quality` and `flash`.
Inactive density-flash fields are zero. All floating fields use the call precision.
State-derived units are Pa^-1, K^-1, K/Pa, Pa^-1, dimensionless, dimensionless,
in field order. Saturation density slopes use mol/(m^3 K); enthalpy and heat
capacity slopes use J/(mol K). Vaporization uses J/mol, J/(mol K), and Pa/K.

## Status codes and pointer rules

Zero means success. An error is `kind + 256 * (k + 1)` when a C argument can
be identified, with `k` its zero-based position in the expanded C signature.
Thus pointer and length each occupy a position. Without a named argument the
code is just the kind, and `code / 256 - 1` is -1. On an error with a position,
that expression recovers `k`. Do not decode a success as an input error.

| Kind | Stable name | Meaning |
|---|---|---|
| 0 | `ok` | Success (`RM_HELMHOLTZ_OK`). |
| 1 | `invalid_input` | Non-finite input, domain violation, bad phase, or term limit. |
| 2 | `no_value` | No finite or admissible result. |
| 3 | `no_convergence` | Solver did not converge. |
| 4 | `null_pointer` | Required pointer is null. |
| 5 | `panic` | Internal Rust panic caught with the default `std` feature. |
| 6 | `unknown_error` | Error variant unknown to this C layer. |

These seven kind numbers and names are stable for bindings in other languages.
`rm_helmholtz_error_kind(code)` extracts `code & 255`;
`rm_helmholtz_error_kind_name(code)` returns the name for that kind, or `unknown`
for an unrecognized low byte. Errors in a fluid, ideal, residual or term field
have the position of the enclosing C argument, including excessive array
lengths. `rho_v0` is the core name for the C argument `vapor_start`.

Only success writes `*out`; errors leave it unchanged. Required pointers must
be nonnull, aligned, initialized and valid for the stated objects and lengths.
Outputs must be writable and disjoint from inputs. Overlap, dangling pointers,
misalignment and invalid lengths of storage are not checked and violate the
calling contract. Checks run in order: required null pointers, building and
checking structs, core evaluation, outputs on success, detail, return.

With `std`, an unwinding core panic becomes kind 5; this is not protection
against invalid C memory or an abort. Without `std`, calls do not catch panics;
the bare-metal panic handler loops. The numerical core returns typed errors
for its documented failure conditions.

The library stores no error state. Concurrent calls may share immutable fluid
and term data, with separate output and detail storage for each call in progress.

## Error details

`rm_helmholtz_error_detail` has one layout for f64 and f32: size 208 bytes,
with these fields and byte offsets:

| Field | C type | Offset |
|---|---|---:|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

`code` repeats the return code. `set` contains presence bits:
`RM_HELMHOLTZ_DETAIL_EXPECTED = 1`, `RM_HELMHOLTZ_DETAIL_FOUND = 2`,
`RM_HELMHOLTZ_DETAIL_INDEX = 4`, `RM_HELMHOLTZ_DETAIL_EXPECTED_VALUE = 8`,
`RM_HELMHOLTZ_DETAIL_FOUND_VALUE = 16`. A numeric field without its bit is zero.
Currently only the term limit sets numeric fields: `expected` is 64 and
`found` is the supplied array length; the corresponding two bits are set.
It does not set a term index or numeric coefficient value.

`field` is the core name, for example `t_red` or `t` of a term; the code
identifies the enclosing C argument. C-layer failures use their fixed field
names. `rho_v0` names `vapor_start`. Text is UTF-8, NUL-terminated; `field`
holds at most 31 bytes. `reason` contains the core reason or a fixed C-layer
explanation, cut at a UTF-8 boundary to at most 127 bytes and always ending in
zero. Reason text crosses the boundary through this caller-owned struct.

Success writes all fields zero, including the text arrays. A null `detail`
is allowed and is never an error. A nonnull pointer must be aligned and
writable for the whole struct, exclusive to this call and overlap no other
argument. Use one struct for each call in progress; no global or thread-local
error record is used.

## Example

The C99 source is [capi/examples/example.c](../capi/examples/example.c).
Fluid 1 has no ideal power terms; the example supplies a dummy array with
length zero. The gate compiles both static and shared versions and compares
both outputs against this captured output:

<!-- expected output of capi/examples/example.c -->
```text
state p=870.334256345211 h=21059.9803454158 s=109.168492436946 cp=32.96513167837 w=212.019113823484
density vapor=68.78966837927
density liquid=9075.34158703136
saturation p=22852.1672067771 rho_l=10343.2762478571 rho_v=13.7585887648487 iterations=7
flash phase=1 rho=117.607518598431
virial_b=-0.000901791299623214
error code=769 kind=1 name=invalid_input position=2 field=rho reason=must be finite and greater than 0
```
