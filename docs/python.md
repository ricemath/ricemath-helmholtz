# Python package

## Install

```sh
pip install pyrmathhelmholtz
```

```python
import pyrmathhelmholtz
```

- Python: CPython 3.11 or later (`requires-python = ">=3.11"`).
- Wheels: Linux (manylinux, x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (AMD64).
- The wheel needs only the Python standard library at run time.

### Build from source

You need cargo and maturin. Run these commands from the repository root:

```sh
cargo build --release --locked -p ricemath-helmholtz-capi
cp target/release/libricemath_helmholtz_capi.so python/pyrmathhelmholtz/_lib/
cd python
maturin build --release --locked --out ../target/wheels
pip install ../target/wheels/pyrmathhelmholtz-*.whl
```

On macOS the C library is `libricemath_helmholtz_capi.dylib`; on Windows it is `ricemath_helmholtz_capi.dll`.

## Wheel contents

The package `python/pyrmathhelmholtz/` is built as platform wheels named `pyrmathhelmholtz` (version 0.1.2,
tag `cp311-abi3-<platform>`). The wheel uses the compiled pyo3 module `pyrmathhelmholtz._native_pyo3`
(abi3, CPython 3.11 or later) and also holds the ctypes layer with the C library.

The wheel holds the pyo3 module `pyrmathhelmholtz/_native_pyo3.abi3.so` (`.pyd` on Windows) and the C
library in `pyrmathhelmholtz/_lib/`. The build backend is maturin (`python/pyproject.toml`: `bindings = "pyo3"`,
`module-name = "pyrmathhelmholtz._native_pyo3"`, feature `abi3-py311`; the crate is `python/pyo3/`). The folder
`python/pyrmathhelmholtz/_lib/` is git-ignored. `tools/gate.sh` does the build steps of the Install section, installs the wheel in a fresh virtual environment and checks that the
package uses `pyrmathhelmholtz._native_pyo3` and replays the fixtures. The workflow `.github/workflows/wheels.yml`
builds the Linux (manylinux, x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (AMD64) wheels with
maturin-action.

## pyo3 module and ctypes layer

`import pyrmathhelmholtz` imports `pyrmathhelmholtz._native_pyo3` when it is present. Each public function comes
from the pyo3 module when the module has it, else from the ctypes layer; today the pyo3 module has the 16
term, ideal, residual and ancillary functions (f64 and `_f32`), and the fluid functions (`state`, the flash
and saturation functions, the virial functions) still go through ctypes. Without the pyo3 module (a
source checkout with `PYTHONPATH=python`), every function goes through ctypes. The public names, the
signatures and the error classes are the same in both cases: the pyo3 module raises the classes of the
package (`InvalidInputError` and the others). Both call the same Rust core, so the results have the same
bits; the fixture replay of `python/tests/test_replay.py` runs through each of them.

Call overhead, ctypes vs pyo3 (best of 5 runs of 20000 calls, CPython 3.14, Linux x86_64, release build):
`alpha0` with one power and one Planck term takes 49.6 us per call through ctypes and 6.5 us through
pyo3; `power_terms` with one term takes 33.1 us and 5.4 us. The ctypes layer spends most of the time
on the conversion of the mappings to C structs; pyo3 reads them directly.

## Why ctypes

The ctypes layer calls the C library of [docs/c-api.md](c-api.md) through `ctypes`. It has no compiled
extension and no second implementation of the maths, so every result has the bits of the Rust core.
It needs only the standard library, and it is the fallback when the pyo3 module is not built.

## Setup

1. Build the C library: `cargo build --release -p ricemath-helmholtz-capi`. This writes
   `target/release/libricemath_helmholtz_capi.so` (`.dylib` on macOS, `ricemath_helmholtz_capi.dll` on Windows).
2. Make the package importable with `PYTHONPATH=python` from the repository root.
3. The package loads `RICEMATH_HELMHOLTZ_LIB` when it is set (and only that path), else
   `pyrmathhelmholtz/_lib/` of an installed wheel, else `target/release/` of the checkout.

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
| `critical_point` | `critical_point_f32` | `rm_helmholtz_critical_point` | `critical_point_values` |
| `saturation_t_from_ancillary` | `saturation_t_from_ancillary_f32` | `rm_helmholtz_saturation_t_from_ancillary` | `saturation_values` |
| `saturation_t_from_spinodal` | `saturation_t_from_spinodal_f32` | `rm_helmholtz_saturation_t_from_spinodal` | `saturation_values` |
| `water_viscosity` | `water_viscosity_f32` | `rm_helmholtz_water_viscosity` | float |
| `water_viscosity_enhanced` | `water_viscosity_enhanced_f32` | `rm_helmholtz_water_viscosity_enhanced` | float |
| `water_conductivity` | `water_conductivity_f32` | `rm_helmholtz_water_conductivity` | float |
| `water_conductivity_enhanced` | `water_conductivity_enhanced_f32` | `rm_helmholtz_water_conductivity_enhanced` | float |
| `melting_pressure` | `melting_pressure_f32` | `rm_helmholtz_melting_pressure` | float |
| `melting_range` | `melting_range_f32` | `rm_helmholtz_melting_range` | `melting_range_values` |
| `sublimation_pressure` | `sublimation_pressure_f32` | `rm_helmholtz_sublimation_pressure` | float |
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
| `reducing_gerg` | `reducing_gerg_f32` | `rm_helmholtz_reducing_gerg` | `ReducingValues` |
| `reducing_lj` | `reducing_lj_f32` | `rm_helmholtz_reducing_lj` | `ReducingValues` |
| `mixture_alpha` | `mixture_alpha_f32` | `rm_helmholtz_mixture_alpha` | `MixtureValues` |
| `mixture_alpha_departure` | `mixture_alpha_departure_f32` | `rm_helmholtz_mixture_alpha_departure` | `MixtureValues` |
| `departure` | `departure_f32` | `rm_helmholtz_departure` | `DepartureValues` |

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

## Uncertain inputs

Use this section when the temperature comes from a measurement with a known standard deviation.
Plain calls do not change. Plain numbers give the same result, type, bits and errors as before.

Eight functions take an uncertain number in place of the temperature `t`: `ancillary_pressure`,
`ancillary_liquid_density`, `ancillary_vapor_density`, their `_dt` forms, `surface_tension` and
`surface_tension_dt`. The `_f32` forms work the same way. The term list and the constants, such as
`t_crit`, stay plain numbers. An uncertain number is any object that has numeric `nominal` and
`std_dev` attributes and the operators `+`, `-` and `*` with plain numbers. The package needs no
other package for it. If the object has a `covariance(other)` method, the package gives the
correlation of the inputs to the C library.

```python
terms = [{"n": -4.0, "t": 1.5}, {"n": 1.25, "t": 2.5}, {"n": 0.75, "t": 1.75}]  # synthetic terms, not a real fluid
t = Measured(200.0, 0.5)  # your own class with nominal and std_dev

p = helm.ancillary_pressure(terms, 250.0, 2.0e6, 200.0)   # plain
q = helm.ancillary_pressure(terms, 250.0, 2.0e6, t)       # uncertain
# q.nominal has the bits of p; q.std_dev is the deviation of the pressure
```

The result is `value + g * (t - t.nominal)`, worked out with the arithmetic of your class, where `g` is
the derivative that the C library gives. So two results of the same `t` stay correlated: the difference
of two identical calls has `std_dev` 0, and the sum of two calls has the standard deviation of the
combined derivative. An input with `std_dev` 0 is exact.

A negative, infinite or NaN `std_dev` raises `InvalidInputError` with the name `std_dev`. A `t` out of
range raises the same error as a plain call. An uncertain number inside a list of samples, or in a
constant such as `t_crit`, raises `TypeError`. A `t` at an input limit or at a corner of the function
still gives the full result and calls `warnings.warn` with a `NearLimitWarning`, a subclass of
`UserWarning`, that names the input. When the C library cannot give a value, the call raises
`NoValueError`.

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
