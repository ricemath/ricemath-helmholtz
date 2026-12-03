# Python package

## Status

The package `python/ricemath_helmholtz/` is not published: there is no wheel, no PyPI upload and no
version promise. Use it from a checkout of this repository. It needs Python 3.10 or later and only the
standard library.

## Why ctypes

The package calls the C library of [docs/c-api.md](c-api.md) through `ctypes`. It has no compiled
extension and no second implementation of the maths, so every result has the bits of the Rust core.
The standard library is enough, and the package needs no build tool and no third-party package.

## Setup

1. Build the C library: `cargo build --release -p ricemath-helmholtz-capi`. This writes
   `target/release/libricemath_helmholtz_capi.so` (`.dylib` on macOS, `ricemath_helmholtz_capi.dll` on Windows).
2. Make the package importable with `PYTHONPATH=python` from the repository root.
3. The package loads the library from `target/release/`. To load another build, set
   `RICEMATH_HELMHOLTZ_LIB` to the full path of the shared library.

A missing library raises `LibraryNotFoundError` (an `OSError`) when the package is imported.

## API

Every function is in f64 and in f32 (the name with the suffix `_f32`), in molar SI units as in the C library.
A fluid is a mapping with the fields of the C struct `fluid` (`t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`,
`p_crit`, `rho_crit`, `rho_max`, `ideal`, `residual`); terms are sequences of mappings with the fields of
the C term structs. The arguments are in the order of the C function, without the output and detail pointers.
`Phase` (`LIQUID`, `VAPOR`, `STABLE`) selects the density root of `density_pt`.

| Function | f32 name | C function | Result |
|---|---|---|---|
| `alpha0` | `alpha0_f32` | `rm_helmholtz_alpha0` | `derivs` |
| `alphar` | `alphar_f32` | `rm_helmholtz_alphar` | `derivs` |
| `power_terms` | `power_terms_f32` | `rm_helmholtz_power_terms` | `derivs` |
| `gauss_terms` | `gauss_terms_f32` | `rm_helmholtz_gauss_terms` | `derivs` |
| `nonanalytic_terms` | `nonanalytic_terms_f32` | `rm_helmholtz_nonanalytic_terms` | `derivs` |
| `ancillary_pressure` | `ancillary_pressure_f32` | `rm_helmholtz_ancillary_pressure` | float |
| `ancillary_liquid_density` | `ancillary_liquid_density_f32` | `rm_helmholtz_ancillary_liquid_density` | float |
| `ancillary_vapor_density` | `ancillary_vapor_density_f32` | `rm_helmholtz_ancillary_vapor_density` | float |
| `state` | `state_f32` | `rm_helmholtz_state` | `state_values` |
| `density_pt` | `density_pt_f32` | `rm_helmholtz_density_pt` | float |
| `flash_pt` | `flash_pt_f32` | `rm_helmholtz_flash_pt` | `flash_values` |
| `saturation_t` | `saturation_t_f32` | `rm_helmholtz_saturation_t` | `saturation_values` |
| `saturation_p` | `saturation_p_f32` | `rm_helmholtz_saturation_p` | `saturation_p_values` |
| `virial_b` | `virial_b_f32` | `rm_helmholtz_virial_b` | float |
| `virial_c` | `virial_c_f32` | `rm_helmholtz_virial_c` | float |
| `boyle_temperature` | `boyle_temperature_f32` | `rm_helmholtz_boyle_temperature` | float |
| `surface_tension` | `surface_tension_f32` | `rm_helmholtz_surface_tension` | float |
| `surface_tension_dt` | `surface_tension_dt_f32` | `rm_helmholtz_surface_tension_dt` | float |
| `ancillary_pressure_dt` | `ancillary_pressure_dt_f32` | `rm_helmholtz_ancillary_pressure_dt` | float |
| `ancillary_liquid_density_dt` | `ancillary_liquid_density_dt_f32` | `rm_helmholtz_ancillary_liquid_density_dt` | float |
| `ancillary_vapor_density_dt` | `ancillary_vapor_density_dt_f32` | `rm_helmholtz_ancillary_vapor_density_dt` | float |
| `ancillary_temperature` | `ancillary_temperature_f32` | `rm_helmholtz_ancillary_temperature` | float |
| `sinh_cosh_terms` | `sinh_cosh_terms_f32` | `rm_helmholtz_sinh_cosh_terms` | `derivs` |
| `double_exp_terms` | `double_exp_terms_f32` | `rm_helmholtz_double_exp_terms` | `derivs` |
| `spinodal_densities` | `spinodal_densities_f32` | `rm_helmholtz_spinodal_densities` | `spinodal` |
| `saturation_p_from_ancillary` | `saturation_p_from_ancillary_f32` | `rm_helmholtz_saturation_p_from_ancillary` | `saturation_p_values` |
| `state_derived` | `state_derived_f32` | `rm_helmholtz_state_derived` | `state_derived_values` |
| `vaporization` | `vaporization_f32` | `rm_helmholtz_vaporization` | `vaporization_values` |
| `saturation_slopes` | `saturation_slopes_f32` | `rm_helmholtz_saturation_slopes` | `saturation_slopes_values` |
| `flash_ph` | `flash_ph_f32` | `rm_helmholtz_flash_ph` | `px_flash` |
| `flash_ps` | `flash_ps_f32` | `rm_helmholtz_flash_ps` | `px_flash` |
| `flash_tq` | `flash_tq_f32` | `rm_helmholtz_flash_tq` | `quality_flash` |
| `flash_pq` | `flash_pq_f32` | `rm_helmholtz_flash_pq` | `quality_flash` |
| `flash_trho` | `flash_trho_f32` | `rm_helmholtz_flash_trho` | `density_flash` |
| `virial_b_dt` | `virial_b_dt_f32` | `rm_helmholtz_virial_b_dt` | float |
| `joule_thomson_zero_density` | `joule_thomson_zero_density_f32` | `rm_helmholtz_joule_thomson_zero_density` | float |
| `joule_thomson_inversion_zero_density` | `joule_thomson_inversion_zero_density_f32` | `rm_helmholtz_joule_thomson_inversion_zero_density` | float |

A result that is a C struct is a frozen dataclass with the C field names; nested structs are nested
dataclasses. A scalar result is a Python `float`.

### Errors

A nonzero C status raises an exception. The classes are `HelmholtzError` (the base class),
`InvalidInputError` (also a `ValueError`), `NoValueError`, `NoConvergenceError`, `NullPointerError`,
`PanicError` and `UnknownError`. Each exception has these fields, copied from the C detail of that call:

| Field | Meaning |
|---|---|
| `status` | The C status code. |
| `kind`, `kind_name` | The low byte of the status and its name (`invalid_input`, `no_value`, `no_convergence`). |
| `position` | The zero-based argument position, or `None` when the status has none. |
| `name`, `reason` | The field name and the reason text of the C detail. |
| `expected`, `found`, `index`, `expected_value`, `found_value` | Present only when the C detail marks them. |

## Threads

The C library has no state and no global buffer. Each Python call makes its own detail struct and output
struct, and `ctypes` releases the interpreter lock during the foreign call. Calls from several threads may
therefore overlap and need no lock. `python/tests/test_threads.py` runs every fixture call 4 times on a
pool of 8 threads and compares each outcome with the serial one.

## Equal bits

`python/tests/test_replay.py` replays every row of the Rust fixture stream through the package. Every
float has the same 64 bits as the Rust core, and every error has the same status, kind, position and field
name. The stream is made by `cargo run -p ricemath-helmholtz-wasm --example fixture_results`; the gate sets
`RICEMATH_HELMHOLTZ_RESULTS` to it and runs `python3 -m pytest python/tests`.

## Example

`python/examples/example.py` imports only the package and `sys`. It makes the same calls as
`capi/examples/example.c` on the same made-up fluid and prints the same lines. `python/tests/test_example.py`
runs it and compares its output with the block below, and the block with the C example block of
[docs/c-api.md](c-api.md).

<!-- expected output of python/examples/example.py -->
```text
state p=870.334256345211 h=21059.9803454158 s=109.168492436946 cp=32.96513167837 w=212.019113823484
density vapor=68.78966837927
density liquid=9075.34158703136
saturation p=22852.1672067771 rho_l=10343.2762478571 rho_v=13.7585887648487 iterations=7
flash phase=1 rho=117.607518598431
virial_b=-0.000901791299623214
error code=769 kind=1 name=invalid_input position=2 field=rho reason=must be finite and greater than 0
```
