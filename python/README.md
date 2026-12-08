# pyrmathhelmholtz

`pyrmathhelmholtz` calculates thermodynamic properties from Helmholtz-energy equations of state.
It is for engineers and scientists who use Python and have the coefficients of a multiparameter equation of state.
The package gives the reduced Helmholtz energy and its derivatives, state properties, flash and saturation calculations.
Each result has the same bits as the result of the Rust core.
Release 0.1 ships no fluid data: you supply the coefficients of the fluid.

## Install

```sh
pip install pyrmathhelmholtz
```

- Python: CPython 3.11 or later (`requires-python = ">=3.11"`, one abi3 wheel for all these versions).
- Wheels: Linux (manylinux, x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (AMD64).
- A wheel has no runtime dependency. It needs only the Python standard library.

Read the [install guide](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/python-notes.md).

The wheel holds a compiled pyo3 module and a C library in `pyrmathhelmholtz/_lib/`.
To load a different build of the C library, set `RICEMATH_HELMHOLTZ_LIB` to the full path of the shared library.

## Example

This example calculates one made-up residual power term at the reduced density `delta = 0.8` and the inverse reduced temperature `tau = 1.2`.
Then it shows the error for a negative reduced density.

```python
import pyrmathhelmholtz as helm

terms = [{"n": 0.5, "d": 1, "t": 1.0, "l": 0, "gamma": 0.0}]
out = helm.power_terms(terms, 0.8, 1.2)
print(f"a={out.a:.6f} a_d={out.a_d:.6f} a_t={out.a_t:.6f}")
try:
    helm.power_terms(terms, -1.0, 1.2)
except helm.InvalidInputError as error:
    print(f"{type(error).__name__}: position={error.position} field={error.name}")
```

```text
a=0.480000 a_d=0.600000 a_t=0.400000
InvalidInputError: position=2 field=delta
```

## What you can calculate

All values are in molar SI units.
Each function also has an `f32` form: add the suffix `_f32` to the name.
A fluid is a mapping with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`.

- Helmholtz-energy terms (the value and its derivatives in delta and tau): `alpha0`, `alphar`, `power_terms`,
  `gauss_terms`, `nonanalytic_terms`, `sinh_cosh_terms`, `double_exp_terms`.
- State properties: `state` (pressure, enthalpy, entropy, heat capacities, speed of sound and more),
  `state_derived` (compressibilities, expansion and Joule-Thomson coefficients), `density_pt` (density from pressure and
  temperature; `Phase.LIQUID`, `Phase.VAPOR` or `Phase.STABLE` selects the root), `spinodal_densities`.
- Flash calculations: `flash_pt`, `flash_ph`, `flash_ps`, `flash_tq`, `flash_pq`, `flash_trho`.
- Saturation: `saturation_t`, `saturation_p`, `saturation_p_from_ancillary`, `vaporization` (enthalpy and entropy of
  vaporization), `saturation_slopes`.
- Ancillary equations: `ancillary_pressure`, `ancillary_liquid_density`, `ancillary_vapor_density`,
  `ancillary_pressure_dt`, `ancillary_liquid_density_dt`, `ancillary_vapor_density_dt`, `ancillary_temperature`.
- Virial and Joule-Thomson values: `virial_b`, `virial_c`, `virial_b_dt`, `boyle_temperature`,
  `joule_thomson_zero_density`, `joule_thomson_inversion_zero_density`.
- Surface tension: `surface_tension`, `surface_tension_dt`.

A result with fields is a frozen dataclass. A scalar result is a Python `float`.

## Errors and number types

An error raises a subclass of `HelmholtzError`:

- `InvalidInputError` (also a `ValueError`): an argument is not valid.
- `NoValueError`: the function has no value at this input.
- `NoConvergenceError`: a solver did not converge.
- `NullPointerError`, `PanicError` and `UnknownError`: errors of the C layer.

Each exception has the fields `status`, `kind`, `kind_name`, `position`, `name` and `reason`.
Some exceptions also have `expected`, `found`, `index`, `expected_value` and `found_value`.
If the C library is missing, `import pyrmathhelmholtz` raises `LibraryNotFoundError` (an `OSError`).

The functions without a suffix calculate in 64-bit floats (`f64`).
The functions with the suffix `_f32` calculate in 32-bit floats.
Arguments are Python numbers; a result is a Python `float` or a dataclass of floats.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/validation-report.json) covers 16 functions.
It has 3,390 f64 rows and 3,295 f32 rows, which include 77 expected errors for each type.
The rows compare the results with a 60-digit mpmath oracle and with numpy/scipy float64 forms of the same mathematics.
All measurements use made-up coefficients, so they show no accuracy for a real fluid.
The [Python document](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/python.md) gives more detail.

## Rust core

The package calls the Rust crate [`ricemath-helmholtz`](https://crates.io/crates/ricemath-helmholtz).
The [source repository](https://github.com/ricemath/ricemath-helmholtz) holds the crate, the C library and this package.

## Licence

`MIT OR Apache-2.0`
