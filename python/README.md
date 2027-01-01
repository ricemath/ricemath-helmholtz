# pyrmathhelmholtz

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-helmholtz/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-helmholtz/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-helmholtz/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-helmholtz/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-helmholtz/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-helmholtz/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-helmholtz/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-helmholtz/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-helmholtz/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-helmholtz/blob/main/vb/README.md)

This library helps you work out how a liquid or gas behaves.
You supply a model, which is a set of numbers and rules for one substance.
The library includes no data for real substances.
Engineers and scientists can use it to plan or check heating and cooling equipment.
For example, you can find the pressure in a closed tank when you know its temperature and how much gas it holds per unit of space.
You can also find when a liquid will boil.
Use a model whose range covers your conditions.

`pyrmathhelmholtz` is the Python package of this library. You need no knowledge of Rust to use it. The package has no data of real substances: you give the model of your substance as plain Python dicts and lists.

## Install

```sh
pip install pyrmathhelmholtz
```

- Python: CPython 3.11 or later. One wheel works for all these versions.
- Platforms: Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (AMD64).
- The package needs no other Python package.

Import the package in your program like this:

```python
import pyrmathhelmholtz as helm
```

More help with the install:

- [Install guide](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/python-install.md): each step, and what to do when it fails.
- [Wheels](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/python-wheels.md): which platforms have a ready-made package.
- [Python notes](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/python-notes.md): more notes on the package.
- [Python document](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/python.md): how the package loads its compiled library, and how to build it from source.

## Quick start

The first program calculates one made-up term of an energy model at reduced density 0.8 and reduced inverse temperature 1.2.
The word "reduced" means divided by a reference value of the model.

```python
import pyrmathhelmholtz as helm

terms = [{"n": 0.5, "d": 1, "t": 1.0, "l": 0, "gamma": 0.0}]
out = helm.power_terms(terms, 0.8, 1.2)
print(f"a={out.a:.6f} a_d={out.a_d:.6f} a_t={out.a_t:.6f}")
```

```text
a=0.480000 a_d=0.600000 a_t=0.400000
```

The second program gives a negative density. The package raises an error and the program prints where the mistake is.

```python
import pyrmathhelmholtz as helm

terms = [{"n": 0.5, "d": 1, "t": 1.0, "l": 0, "gamma": 0.0}]
try:
    helm.power_terms(terms, -1.0, 1.2)
except helm.InvalidInputError as error:
    print(f"{type(error).__name__}: position={error.position} field={error.name}")
```

```text
InvalidInputError: position=2 field=delta
```

## Packages

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows with CPython 3.11 or later | wheel (abi3) | on PyPI |
| Any other system that has Rust (for example FreeBSD, riscv64 or ppc64le) | source package | `pip install pyrmathhelmholtz` (then build from source if this version is unavailable) |
| Free-threaded Python 3.14t on Linux, macOS and Windows | wheel (cp314t) | `pip install pyrmathhelmholtz`; if this version is unavailable, build from source |

## Functions

Each function name below links to its section.
Every function has a twin with the suffix `_f32`. The twin takes the same arguments and calculates in 32-bit floats.
Limits that say "shared rules" are listed in the [shared input rules](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/functions.md#shared-input-rules).
All values use molar SI units: kelvin (K), pascal (Pa), mole per cubic metre (mol/m³) and joule per mole (J/mol).

| Function | What it does |
| --- | --- |
| [`alpha0`](#alpha0) | Finds the ideal-gas part of a substance model and how it changes. |
| [`alphar`](#alphar) | Finds the energy change caused by interactions between molecules. |
| [`power_terms`](#power_terms) | Finds the contribution of power terms to energy and its rates of change. |
| [`gauss_terms`](#gauss_terms) | Finds the contribution of bell-shaped terms to energy and its rates of change. |
| [`nonanalytic_terms`](#nonanalytic_terms) | Finds the contribution of critical-region terms to energy and its rates of change. |
| [`double_exp_terms`](#double_exp_terms) | Finds the contribution of density- and temperature-damped terms to energy and its rates of change. |
| [`sinh_cosh_terms`](#sinh_cosh_terms) | Finds extra ideal-gas energy terms used by some substance models. |
| [`state`](#state) | Finds pressure and other properties when you know temperature and density. |
| [`state_derived`](#state_derived) | Finds how a substance responds to changes in temperature and pressure. |
| [`density_pt`](#density_pt) | Finds how much substance fits in a unit of space at a known pressure and temperature. |
| [`spinodal_densities`](#spinodal_densities) | Finds the density limits of the region where a uniform fluid loses mechanical stability. |
| [`flash_pt`](#flash_pt) | Finds the stable state when you know pressure and temperature. |
| [`saturation_t`](#saturation_t) | Finds the pressure at which a liquid boils at a given temperature. |
| [`saturation_p`](#saturation_p) | Finds the boiling temperature at a given pressure. |
| [`vaporization`](#vaporization) | Finds the heat needed to turn liquid into vapor at its boiling point. |
| [`saturation_slopes`](#saturation_slopes) | Finds how liquid and vapor properties change as the boiling temperature changes. |
| [`flash_ph`](#flash_ph) | Finds temperature and density from pressure and enthalpy. |
| [`flash_ps`](#flash_ps) | Finds temperature and density from pressure and entropy. |
| [`flash_tq`](#flash_tq) | Finds the properties of a boiling mixture when you know its temperature and vapor amount. |
| [`flash_pq`](#flash_pq) | Finds the properties of a boiling mixture when you know its pressure and vapor amount. |
| [`flash_trho`](#flash_trho) | Finds whether a given amount of fluid in a fixed space splits into liquid and vapor. |
| [`ancillary_pressure`](#ancillary_pressure) | Estimates boiling pressure from your fitted coefficients. |
| [`ancillary_liquid_density`](#ancillary_liquid_density) | Estimates boiling liquid density from your fitted coefficients. |
| [`ancillary_vapor_density`](#ancillary_vapor_density) | Estimates boiling vapor density from your fitted coefficients. |
| [`ancillary_pressure_dt`](#ancillary_pressure_dt) | Finds how a fitted boiling pressure changes with temperature. |
| [`ancillary_liquid_density_dt`](#ancillary_liquid_density_dt) | Finds how a fitted boiling liquid density changes with temperature. |
| [`ancillary_vapor_density_dt`](#ancillary_vapor_density_dt) | Finds how a fitted boiling vapor density changes with temperature. |
| [`surface_tension`](#surface_tension) | Estimates the force along a liquid surface from your fitted data. |
| [`surface_tension_dt`](#surface_tension_dt) | Finds how surface tension changes as temperature rises. |
| [`ancillary_temperature`](#ancillary_temperature) | Finds a boiling temperature from a fitted pressure curve. |
| [`saturation_p_from_ancillary`](#saturation_p_from_ancillary) | Finds a boiling state at a known pressure with fitted curves to supply the starting values. |
| [`critical_point`](#critical_point) | Finds the critical point of a model from a start temperature and density. |
| [`saturation_t_from_spinodal`](#saturation_t_from_spinodal) | Finds the boiling state at a known temperature with no start values. |
| [`saturation_t_from_ancillary`](#saturation_t_from_ancillary) | Finds the boiling state at a known temperature with fitted curves to supply the starting values. |
| [`virial_b`](#virial_b) | Finds the first correction to ideal-gas behavior as density rises. |
| [`virial_c`](#virial_c) | Finds the next correction to ideal-gas behavior at low density. |
| [`virial_b_dt`](#virial_b_dt) | Finds how the first low-density gas correction changes with temperature. |
| [`joule_thomson_zero_density`](#joule_thomson_zero_density) | Finds whether a very dilute gas cools or warms during a pressure drop at fixed enthalpy. |
| [`boyle_temperature`](#boyle_temperature) | Finds a temperature where the first low-density correction to ideal-gas behavior is zero. |
| [`joule_thomson_inversion_zero_density`](#joule_thomson_inversion_zero_density) | Finds where a very dilute gas changes between cooling and warming during a pressure drop. |
| [`water_viscosity`](#water_viscosity) | Finds how strongly ordinary water resists flow, without the extra effect near its critical point. |
| [`water_viscosity_f32`](#water_viscosity_f32) | Finds how strongly ordinary water resists flow, without the extra effect near its critical point. |
| [`water_viscosity_enhanced`](#water_viscosity_enhanced) | Finds how strongly ordinary water resists flow, with the extra effect near its critical point. |
| [`water_viscosity_enhanced_f32`](#water_viscosity_enhanced_f32) | Finds how strongly ordinary water resists flow, with the extra effect near its critical point. |
| [`water_conductivity`](#water_conductivity) | Finds how well ordinary water conducts heat, without the extra effect near its critical point. |
| [`water_conductivity_f32`](#water_conductivity_f32) | Finds how well ordinary water conducts heat, without the extra effect near its critical point. |
| [`water_conductivity_enhanced`](#water_conductivity_enhanced) | Finds how well ordinary water conducts heat, with the extra effect near its critical point. |
| [`water_conductivity_enhanced_f32`](#water_conductivity_enhanced_f32) | Finds how well ordinary water conducts heat, with the extra effect near its critical point. |
| [`melting_pressure`](#melting_pressure) | Finds the pressure at which ordinary water ice melts at a given temperature. |
| [`melting_pressure_f32`](#melting_pressure_f32) | Finds the pressure at which ordinary water ice melts at a given temperature. |
| [`melting_range`](#melting_range) | Gives the lowest and highest temperature for which the melting curve of an ice form is valid. |
| [`melting_range_f32`](#melting_range_f32) | Gives the lowest and highest temperature for which the melting curve of an ice form is valid. |
| [`sublimation_pressure`](#sublimation_pressure) | Finds the pressure at which ordinary water ice Ih turns directly to vapor at a given temperature. |
| [`sublimation_pressure_f32`](#sublimation_pressure_f32) | Finds the pressure at which ordinary water ice Ih turns directly to vapor at a given temperature. |

Not in this language: Ideal::check, Residual::check, Fluid::check, Derivs::zero, Derivs::plus, Derivs::to_array, State::to_array, StateDerived::to_array, Float::from_f64, Float::to_f64, Float::from_u32, Float::abs, Float::sqrt, Float::exp, Float::exp_m1, Float::ln, Float::ln_1p, Float::powf, Float::powi, Float::mul_add, Float::is_finite, ancillary_liquid_density_batch, surface_tension_batch, batch_kernel, gerg_terms

The batch functions are in the Rust library only.

The names above exist in the Rust crate. Python has no use for them: a result is a Python float or a frozen dataclass.

### Data for the examples

The examples below share this data. Run them in order in one Python session, or copy this block first.
The fluid is made up. It is not a real substance.

```python
import pyrmathhelmholtz as helm

# A made-up fluid. It has no data of a real substance.
fluid = {
    "t_red": 400.0,
    "rho_red": 5000.0,
    "r": 8.314462618,
    "molar_mass": 0.05,
    "t_crit": 404.45,
    "p_crit": 5036424.5,
    "rho_crit": 5178.6,
    "rho_max": 30000.0,
    "ideal": {
        "a1": -3.0,
        "a2": 4.5,
        "c": 2.5,
        "power": [{"n": 0.0, "t": 0.0}],
        "planck": [{"v": 1.2, "theta": 1.8}, {"v": 0.6, "theta": 4.7}],
    },
    "residual": {
        "power": [
            {"n": 0.35, "d": 1, "t": 0.25, "l": 0, "gamma": 0.0},
            {"n": -1.73, "d": 1, "t": 1.5, "l": 0, "gamma": 0.0},
            {"n": 0.48, "d": 2, "t": 1.0, "l": 0, "gamma": 0.0},
            {"n": -0.0993, "d": 3, "t": 0.0, "l": 0, "gamma": 0.0},
            {"n": 0.001, "d": 8, "t": 0.0, "l": 0, "gamma": 0.0},
            {"n": -0.04, "d": 2, "t": 2.0, "l": 1, "gamma": 1.0},
            {"n": 0.015, "d": 3, "t": 3.0, "l": 2, "gamma": 1.0},
            {"n": -0.002, "d": 1, "t": 4.0, "l": 3, "gamma": 1.3},
        ],
        "gauss": [],
        "nonanalytic": [],
    },
}
ideal = fluid["ideal"]
res = fluid["residual"]
power = res["power"]
gauss = [{"n": 0.1, "d": 2, "t": 1.0, "eta": 1.0, "beta": 1.0, "gamma": 1.0, "epsilon": 1.0}]
nonanalytic = [
    {
        "n": -0.1,
        "a": 3.5,
        "b": 0.85,
        "beta": 0.3,
        "big_a": 0.32,
        "big_b": 0.2,
        "big_c": 28.0,
        "big_d": 700.0,
    }
]
double_exp = [{"n": 0.1, "d": 1, "t": 1.0, "ld": 2, "gd": 1.0, "lt": 2, "gt": 1.0}]
hyperbolic = [{"v": 1.0, "theta": 2.0}]
fit = [{"n": -7.0, "t": 1.0}, {"n": 1.5, "t": 1.5}]
liquid_fit = [{"n": 1.0, "t": 0.35}, {"n": 0.5, "t": 1.0}]
vapor_fit = [{"n": -4.0, "t": 0.5}]
```

A result with fields is a frozen dataclass. A result with one number is a Python `float`.
The class of a result is not exported by the package. You read its fields by name, for example `out.p`.

### `alpha0`

- **In plain words:** Finds the ideal-gas part of a substance model and how it changes. Use it when you need to combine energy contributions yourself.

- **Call:** `alpha0(ideal: Mapping[str, object], delta: float, tau: float) -> object`

- **Float32 form:** `alpha0_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ideal` | `Mapping[str, object]` | none | Mapping with the ideal-gas coefficients `a1`, `a2`, `c`, `power` and `planck`. | coefficients with the shared ideal rules |
  | `delta` | `float` | none | Reduced density (density divided by `rho_red`). | finite reduced density > 0, without units |
  | `tau` | `float` | none | Reduced inverse temperature (`t_red` divided by temperature). | finite reduced inverse temperature > 0, without units |

- **Result:** A frozen dataclass `derivs` with the fields `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`. A `Derivs` with reduced energy and its five plain partial derivatives, all without units.

- **Errors:** An input breaks its stated rules (`InvalidInputError`), or a value or derivative is not finite (`NoValueError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.alpha0(ideal, 0.8, 1.2)
  print(f"a={out.a:.6g} a_d={out.a_d:.6g} a_t={out.a_t:.6g} a_dd={out.a_dd:.6g}")
  print(f"a_dt={out.a_dt:.6g} a_tt={out.a_tt:.6g}")
  ```

  ```text
  a=2.48348 a_d=1.25 a_t=6.87496 a_dd=-1.5625
  a_dt=0 a_tt=-2.35644
  ```

- **Method:** Adds the logarithm, power and Planck-Einstein contributions with forms that preserve precision for small values.

### `alphar`

- **In plain words:** Finds the energy change caused by interactions between molecules. Use it with the ideal-gas part to build the full model.

- **Call:** `alphar(res: Mapping[str, object], delta: float, tau: float) -> object`

- **Float32 form:** `alphar_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `res` | `Mapping[str, object]` | none | Mapping with the residual term lists `power`, `gauss` and `nonanalytic`. | coefficients with the shared residual rules |
  | `delta` | `float` | none | Reduced density (density divided by `rho_red`). | finite reduced density >= 0, without units |
  | `tau` | `float` | none | Reduced inverse temperature (`t_red` divided by temperature). | finite reduced inverse temperature > 0, without units |

- **Result:** A frozen dataclass `derivs` with the fields `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`. Its fields are described under [`alpha0`](#alpha0). A `Derivs` with reduced energy and its five plain partial derivatives, all without units.

- **Errors:** An input breaks its stated rules (`InvalidInputError`), or a value or derivative is not finite (`NoValueError`). Non-analytic terms also fail where their internal critical factor is zero, including `delta = tau = 1`.
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.alphar(res, 0.8, 1.2)
  print(f"a={out.a:.6g} a_d={out.a_d:.6g} a_t={out.a_t:.6g} a_dd={out.a_dd:.6g}")
  print(f"a_dt={out.a_dt:.6g} a_tt={out.a_tt:.6g}")
  ```

  ```text
  a=-1.21956 a_d=-1.18288 a_t=-1.92169 a_dd=0.700741
  a_dt=-1.99508 a_tt=-0.993777
  ```

- **Method:** Adds the power and Gaussian sums, then adds the non-analytic sum.

### `power_terms`

- **In plain words:** Finds the contribution of power terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** `power_terms(terms: Sequence[Mapping[str, object]], delta: float, tau: float) -> object`

- **Float32 form:** `power_terms_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | `Sequence[Mapping[str, object]]` | none | List of mappings, one for each term. | a list with no units; finite `n, t`, integer `1 <= d <= 64`, integer `0 <= l <= 64`, and finite positive `gamma` if `l > 0` |
  | `delta` | `float` | none | Reduced density (density divided by `rho_red`). | finite reduced density >= 0, without units |
  | `tau` | `float` | none | Reduced inverse temperature (`t_red` divided by temperature). | finite reduced inverse temperature > 0, without units |

- **Result:** A frozen dataclass `derivs` with the fields `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`. Its fields are described under [`alpha0`](#alpha0). A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

- **Errors:** An input breaks its stated rules (`InvalidInputError`), or a value or derivative is not finite (`NoValueError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.power_terms(power, 0.8, 1.2)
  print(f"a={out.a:.6g} a_d={out.a_d:.6g} a_t={out.a_t:.6g} a_dd={out.a_dd:.6g}")
  print(f"a_dt={out.a_dt:.6g} a_tt={out.a_tt:.6g}")
  ```

  ```text
  a=-1.21956 a_d=-1.18288 a_t=-1.92169 a_dd=0.700741
  a_dt=-1.99508 a_tt=-0.993777
  ```

- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `gauss_terms`

- **In plain words:** Finds the contribution of bell-shaped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** `gauss_terms(terms: Sequence[Mapping[str, object]], delta: float, tau: float) -> object`

- **Float32 form:** `gauss_terms_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | `Sequence[Mapping[str, object]]` | none | List of mappings, one for each term. | a list with no units; finite fields, integer `1 <= d <= 64`, and `eta, beta >= 0` |
  | `delta` | `float` | none | Reduced density (density divided by `rho_red`). | finite reduced density >= 0, without units |
  | `tau` | `float` | none | Reduced inverse temperature (`t_red` divided by temperature). | finite reduced inverse temperature > 0, without units |

- **Result:** A frozen dataclass `derivs` with the fields `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`. Its fields are described under [`alpha0`](#alpha0). A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

- **Errors:** An input breaks its stated rules (`InvalidInputError`), or a value or derivative is not finite (`NoValueError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.gauss_terms(gauss, 0.8, 1.2)
  print(f"a={out.a:.6g} a_d={out.a_d:.6g} a_t={out.a_t:.6g} a_dd={out.a_dd:.6g}")
  print(f"a_dt={out.a_dt:.6g} a_tt={out.a_tt:.6g}")
  ```

  ```text
  a=0.0708953 a_d=0.205596 a_t=0.0307213 a_dd=0.232891
  a_dt=0.0890918 a_tt=-0.177711
  ```

- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `nonanalytic_terms`

- **In plain words:** Finds the contribution of critical-region terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** `nonanalytic_terms(terms: Sequence[Mapping[str, object]], delta: float, tau: float) -> object`

- **Float32 form:** `nonanalytic_terms_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | `Sequence[Mapping[str, object]]` | none | List of mappings, one for each term. | a list with no units; finite fields, `a >= 1`, `b > 0`, `0 < beta <= 1/2`, and positive `big_a, big_b, big_c, big_d` |
  | `delta` | `float` | none | Reduced density (density divided by `rho_red`). | finite reduced density >= 0, without units |
  | `tau` | `float` | none | Reduced inverse temperature (`t_red` divided by temperature). | finite reduced inverse temperature > 0, without units |

- **Result:** A frozen dataclass `derivs` with the fields `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`. Its fields are described under [`alpha0`](#alpha0). A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

- **Errors:** An input breaks its stated rules (`InvalidInputError`), or a value or derivative is not finite (`NoValueError`). A zero internal critical factor, including `delta = tau = 1`, gives `NoValueError`.
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.nonanalytic_terms(nonanalytic, 0.8, 1.2)
  print(f"a={out.a:.6g} a_d={out.a_d:.6g} a_t={out.a_t:.6g} a_dd={out.a_dd:.6g}")
  print(f"a_dt={out.a_dt:.6g} a_tt={out.a_tt:.6g}")
  ```

  ```text
  a=-1.15521e-15 a_d=-1.4627e-14 a_t=3.13567e-13 a_dd=-1.15864e-13
  a_dt=3.97153e-12 a_tt=-8.34464e-11
  ```

- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `double_exp_terms`

- **In plain words:** Finds the contribution of density- and temperature-damped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** `double_exp_terms(terms: Sequence[Mapping[str, object]], delta: float, tau: float) -> object`

- **Float32 form:** `double_exp_terms_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | `Sequence[Mapping[str, object]]` | none | List of mappings, one for each term. | a list with no units; finite `n, t`, integers `d, ld` from 1 to 64, positive integer `lt` up to the `u32` limit, and finite positive `gd, gt` |
  | `delta` | `float` | none | Reduced density (density divided by `rho_red`). | finite reduced density >= 0, without units |
  | `tau` | `float` | none | Reduced inverse temperature (`t_red` divided by temperature). | finite reduced inverse temperature > 0, without units |

- **Result:** A frozen dataclass `derivs` with the fields `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`. Its fields are described under [`alpha0`](#alpha0). A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

- **Errors:** An input breaks its stated rules (`InvalidInputError`), or a value or derivative is not finite (`NoValueError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.double_exp_terms(double_exp, 0.8, 1.2)
  print(f"a={out.a:.6g} a_d={out.a_d:.6g} a_t={out.a_t:.6g} a_dd={out.a_dd:.6g}")
  print(f"a_dt={out.a_dt:.6g} a_tt={out.a_tt:.6g}")
  ```

  ```text
  a=0.0119933 a_d=-0.00419766 a_t=-0.0187895 a_dd=-0.041257
  a_dt=0.00657633 a_tt=-0.00287839
  ```

- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `sinh_cosh_terms`

- **In plain words:** Finds extra ideal-gas energy terms used by some substance models. Add the result to the usual ideal-gas part when your model calls for these terms.

- **Call:** `sinh_cosh_terms(sinh: Sequence[Mapping[str, object]], cosh: Sequence[Mapping[str, object]], tau: float) -> object`

- **Float32 form:** `sinh_cosh_terms_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `sinh` | `Sequence[Mapping[str, object]]` | none | List of mappings with `v` and `theta`. | lists of coefficients without units, each with finite `v` and finite positive `theta` |
  | `cosh` | `Sequence[Mapping[str, object]]` | none | List of mappings with `v` and `theta`. | lists of coefficients without units, each with finite `v` and finite positive `theta` |
  | `tau` | `float` | none | Reduced inverse temperature (`t_red` divided by temperature). | finite reduced inverse temperature > 0, without units |

- **Result:** A frozen dataclass `derivs` with the fields `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`. Its fields are described under [`alpha0`](#alpha0). A `Derivs` with reduced energy and its five plain partial derivatives, all without units. Density derivatives are zero; empty lists give zeros.

- **Errors:** An input breaks its stated rules (`InvalidInputError`), or a value or derivative is not finite (`NoValueError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.sinh_cosh_terms(hyperbolic, hyperbolic, 1.2)
  print(f"a={out.a:.6g} a_d={out.a_d:.6g} a_t={out.a_t:.6g} a_dd={out.a_dd:.6g}")
  print(f"a_dt={out.a_dt:.6g} a_tt={out.a_tt:.6g}")
  ```

  ```text
  a=-0.0164599 a_d=0 a_t=0.0658424 a_dd=0
  a_dt=0 a_tt=-0.263405
  ```

- **Method:** Adds hyperbolic sine terms, then negative hyperbolic cosine terms, using decaying exponentials to avoid overflow.

### `state`

- **In plain words:** Finds pressure and other properties when you know temperature and density. For example, use it to check the pressure of gas in a closed tank.

- **Call:** `state(fluid: Mapping[str, object], t: float, rho: float) -> object`

- **Float32 form:** `state_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | `Mapping[str, object]` | none | Mapping with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | `float` | K | Temperature. | finite temperature > 0 K |
  | `rho` | `float` | mol/m³ | Molar density. | finite molar density > 0 mol/m³ (no `rho_max` check here) |

- **Result:** A frozen dataclass `state_values` with the fields `p`, `z`, `u`, `h`, `s`, `a`, `g`, `cv`, `cp`, `w`, `dp_drho`, `dp_dt`, `ln_phi`. A `State`: `p` in Pa; `z` without units; `u, h, a, g` in J/mol; `s, cv, cp` in J/(mol K); `w` in m/s; `dp_drho` in Pa m³/mol; `dp_dt` in Pa/K; `ln_phi` without units.

- **Errors:** A fluid field or input is invalid (`InvalidInputError`); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (`NoValueError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.state(fluid, 202.2, 0.5)
  print(f"p={out.p:.6g} z={out.z:.6g} u={out.u:.6g} h={out.h:.6g}")
  print(f"s={out.s:.6g} a={out.a:.6g} g={out.g:.6g} cv={out.cv:.6g}")
  print(f"cp={out.cp:.6g} w={out.w:.6g} dp_drho={out.dp_drho:.6g} dp_dt={out.dp_dt:.6g}")
  print(f"ln_phi={out.ln_phi:.6g}")
  ```

  ```text
  p=840.22 z=0.999557 u=19378.7 h=21059.2
  s=109.457 a=-2753.5 g=-1073.06 cv=24.6371
  cp=32.9637 w=212.008 dp_drho=1679.7 dp_dt=4.1584
  ln_phi=-0.000442802
  ```

- **Method:** Computes ideal and residual energy derivatives, then applies the thermodynamic property relations.

### `state_derived`

- **In plain words:** Finds how a substance responds to changes in temperature and pressure. Use it to study expansion, compression or cooling during a pressure drop.

- **Call:** `state_derived(fluid: Mapping[str, object], t: float, rho: float) -> object`

- **Float32 form:** `state_derived_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | `Mapping[str, object]` | none | Mapping with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | `float` | K | Temperature. | finite temperature > 0 K |
  | `rho` | `float` | mol/m³ | Molar density. | finite molar density > 0 mol/m³ (no `rho_max` check here) |

- **Result:** A frozen dataclass `state_derived_values` with the fields `kappa_t`, `alpha_p`, `mu_jt`, `kappa_s`, `gamma`, `kappa_isentropic`. A `StateDerived`: `kappa_t, kappa_s` in 1/Pa; `alpha_p` in 1/K; `mu_jt` in K/Pa; `gamma, kappa_isentropic` without units.

- **Errors:** A fluid field or input is invalid (`InvalidInputError`); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (`NoValueError`). A non-finite derived property also gives `NoValueError`.
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.state_derived(fluid, 202.2, 0.5)
  print(
      f"kappa_t={out.kappa_t:.6g} alpha_p={out.alpha_p:.6g} mu_jt={out.mu_jt:.6g} kappa_s={out.kappa_s:.6g}"
  )
  print(f"gamma={out.gamma:.6g} kappa_isentropic={out.kappa_isentropic:.6g}")
  ```

  ```text
  kappa_t=0.00119069 alpha_p=0.00495137 mu_jt=7.0854e-05 kappa_s=0.000889927
  gamma=1.33797 kappa_isentropic=1.33737
  ```

- **Method:** Calls `state`, then calculates the six response properties from its values.

### `density_pt`

- **In plain words:** Finds how much substance fits in a unit of space at a known pressure and temperature. Choose a liquid, vapor or stable state.

- **Call:** `density_pt(fluid: Mapping[str, object], p: float, t: float, phase: int) -> object`

- **Float32 form:** `density_pt_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | `Mapping[str, object]` | none | Mapping with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `p` | `float` | Pa | Pressure. | finite pressure > 0 Pa |
  | `t` | `float` | K | Temperature. | finite temperature > 0 K |
  | `phase` | `int` | none | Root to choose. Use `helm.Phase.LIQUID`, `helm.Phase.VAPOR` or `helm.Phase.STABLE`. | `Liquid`, `Vapor` or `Stable`, without units |

- **Result:** A Python `float`. Molar density in mol/m³ within `(0, rho_max]`; an unavailable requested branch can fall back to the other.

- **Errors:** A fluid field or input is invalid (`InvalidInputError`), or neither branch finds an acceptable root (`NoValueError`); energy evaluation errors also pass through.
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.density_pt(fluid, 156325.0, 283.1, helm.Phase.VAPOR)
  print(f"{out:.6g}")
  ```

  ```text
  68.7941
  ```

- **Method:** Uses Newton steps from the ideal-gas density and the density limit, and compares Gibbs energies for the stable choice.

### `spinodal_densities`

- **In plain words:** Finds the density limits of the region where a uniform fluid loses mechanical stability. Use it to study liquid and vapor separation.

- **Call:** `spinodal_densities(fluid: Mapping[str, object], t: float) -> object`

- **Float32 form:** `spinodal_densities_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | `Mapping[str, object]` | none | Mapping with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | `float` | K | Temperature. | finite temperature > 0 K |

- **Result:** A frozen dataclass `spinodal` with the fields `rho_v`, `rho_l`. Two densities in mol/m³, least then greatest; searches from `rho_max` times 2 to the power -40 up to `rho_max`.

- **Errors:** A fluid field or temperature is invalid (`InvalidInputError`), no pressure-slope root is bracketed (`NoValueError`), or the search does not converge (`NoConvergenceError`); energy errors pass through.
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.
  - `NoConvergenceError` (also an `ArithmeticError`): Give start values that are closer to the answer, or check that the state is inside the model range.

- **Example:**

  ```python
  out = helm.spinodal_densities(fluid, 202.2)
  print(f"rho_v={out.rho_v:.6g} rho_l={out.rho_l:.6g}")
  ```

  ```text
  rho_v=605.837 rho_l=8145.78
  ```

- **Method:** Scans density on a logarithmic grid, then bisects zeros of the pressure slope.

### `flash_pt`

- **In plain words:** Finds the stable state when you know pressure and temperature. Use it when you need properties and a liquid or vapor label together.

- **Call:** `flash_pt(fluid: Mapping[str, object], p: float, t: float) -> object`

- **Float32 form:** `flash_pt_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | `Mapping[str, object]` | none | Mapping with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `p` | `float` | Pa | Pressure. | finite pressure > 0 Pa |
  | `t` | `float` | K | Temperature. | finite temperature > 0 K |

- **Result:** A frozen dataclass `flash_values` with the fields `phase`, `rho`, `state`. A `PtFlash` with density in mol/m³, a phase label and a `State` with the units above; on the saturation line it selects vapor.

- **Errors:** The input, density search or state calculation fails; passes on their `InvalidInputError` and `NoValueError` errors.
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.flash_pt(fluid, 156325.0, 283.1)
  print(f"phase={out.phase} rho={out.rho:.6g} state.p={out.state.p:.6g} state.z={out.state.z:.6g}")
  print(
      f"state.u={out.state.u:.6g} state.h={out.state.h:.6g} state.s={out.state.s:.6g} state.a={out.state.a:.6g}"
  )
  print(
      f"state.g={out.state.g:.6g} state.cv={out.state.cv:.6g} state.cp={out.state.cp:.6g} state.w={out.state.w:.6g}"
  )
  print(
      f"state.dp_drho={out.state.dp_drho:.6g} state.dp_dt={out.state.dp_dt:.6g} state.ln_phi={out.state.ln_phi:.6g}"
  )
  ```

  ```text
  phase=1 rho=68.7941 state.p=156325 state.z=0.965391
  state.u=21336.9 state.h=23609.2 state.s=77.0107 state.a=-464.853
  state.g=1807.51 state.cv=27.3185 state.cp=36.6881 state.w=242.612
  state.dp_drho=2191.43 state.dp_dt=585.876 state.ln_phi=-0.0341098
  ```

- **Method:** Calls the stable density solver and `state`, then labels the phase using the model critical values.

### `saturation_t`

- **In plain words:** Finds the pressure at which a liquid boils at a given temperature. It also tells you the liquid and vapor densities at that point.

- **Call:** `saturation_t(fluid: Mapping[str, object], t: float, rho_l0: float, vapor_start: float) -> object`

- **Float32 form:** `saturation_t_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | `Mapping[str, object]` | none | Mapping with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | `float` | K | Temperature. | finite temperature with `0 < t < fluid.t_crit`, in K |
  | `rho_l0` | `float` | mol/m³ | Start value for the liquid density. | finite liquid start density > 0 mol/m³ |
  | `vapor_start` | `float` | mol/m³ | Start value for the vapor density. | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence |

- **Result:** A frozen dataclass `saturation_values` with the fields `p`, `rho_l`, `rho_v`, `iterations`. A `Saturation` with `p` in Pa, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.

- **Errors:** A field or input is invalid (`InvalidInputError`); a required value is not finite (`NoValueError`); or the solver fails to converge to distinct phases (`NoConvergenceError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.
  - `NoConvergenceError` (also an `ArithmeticError`): Give start values that are closer to the answer, or check that the state is inside the model range.

- **Example:**

  ```python
  out = helm.saturation_t(fluid, 202.2, 10860.0, 12.4)
  print(f"p={out.p:.6g} rho_l={out.rho_l:.6g} rho_v={out.rho_v:.6g} iterations={out.iterations}")
  ```

  ```text
  p=22816.3 rho_l=10343.7 rho_v=13.7386 iterations=6
  ```

- **Method:** Uses Newton steps on liquid and vapor densities to match pressure and Gibbs energy.

### `saturation_p`

- **In plain words:** Finds the boiling temperature at a given pressure. Use it when the system pressure is fixed.

- **Call:** `saturation_p(fluid: Mapping[str, object], p: float, t0: float, rho_l0: float, vapor_start: float) -> object`

- **Float32 form:** `saturation_p_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | `Mapping[str, object]` | none | Mapping with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `p` | `float` | Pa | Pressure. | finite pressure with `0 < p < fluid.p_crit`, in Pa |
  | `t0` | `float` | K | Start temperature for the solver. | finite start temperature with `0 < t0 < fluid.t_crit`, in K |
  | `rho_l0` | `float` | mol/m³ | Start value for the liquid density. | finite liquid start density > 0 mol/m³ |
  | `vapor_start` | `float` | mol/m³ | Start value for the vapor density. | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence |

- **Result:** A frozen dataclass `saturation_p_values` with the fields `t`, `rho_l`, `rho_v`, `iterations`. A `SaturationP` with `t` in K, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.

- **Errors:** A field or input is invalid (`InvalidInputError`); a required value is not finite (`NoValueError`); or the solver fails to converge to distinct phases (`NoConvergenceError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.
  - `NoConvergenceError` (also an `ArithmeticError`): Give start values that are closer to the answer, or check that the state is inside the model range.

- **Example:**

  ```python
  out = helm.saturation_p(fluid, 195007.0, 250.0, 9600.0, 100.0)
  print(f"t={out.t:.6g} rho_l={out.rho_l:.6g} rho_v={out.rho_v:.6g} iterations={out.iterations}")
  ```

  ```text
  t=250 rho_l=9597.59 rho_v=100.004 iterations=4
  ```

- **Method:** Uses Newton steps on temperature and both densities, with step halving to keep valid states.

### `vaporization`

- **In plain words:** Finds the heat needed to turn liquid into vapor at its boiling point. It also finds how boiling pressure changes with temperature.

- **Call:** `vaporization(fluid: Mapping[str, object], t: float, rho_l0: float, rho_v0: float) -> object`

- **Float32 form:** `vaporization_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | `Mapping[str, object]` | none | Mapping with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | `float` | K | Temperature. | finite temperature with `0 < t < fluid.t_crit`, in K |
  | `rho_l0` | `float` | mol/m³ | Start value for the liquid density. | finite liquid start density > 0 mol/m³ |
  | `rho_v0` | `float` | mol/m³ | Start value for the vapor density. | see the other rows |

- **Result:** A frozen dataclass `vaporization_values` with the fields `sat`, `dh`, `ds`, `dp_dt`. A `Vaporization` with saturation values, `dh` in J/mol, `ds` in J/(mol K), and `dp_dt` in Pa/K.

- **Errors:** A field or input is invalid (`InvalidInputError`); a required value is not finite (`NoValueError`); or the solver fails to converge to distinct phases (`NoConvergenceError`). Errors from either endpoint state also pass through.
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.
  - `NoConvergenceError` (also an `ArithmeticError`): Give start values that are closer to the answer, or check that the state is inside the model range.

- **Example:**

  ```python
  out = helm.vaporization(fluid, 202.2, 10860.0, 12.4)
  print(
      f"sat.p={out.sat.p:.6g} sat.rho_l={out.sat.rho_l:.6g} sat.rho_v={out.sat.rho_v:.6g} sat.iterations={out.sat.iterations}"
  )
  print(f"dh={out.dh:.6g} ds={out.ds:.6g} dp_dt={out.dp_dt:.6g}")
  ```

  ```text
  sat.p=22816.3 sat.rho_l=10343.7 sat.rho_v=13.7386 sat.iterations=6
  dh=19756.8 ds=97.709 dp_dt=1344.17
  ```

- **Method:** Solves saturation, evaluates both states, and uses the energy difference and volume difference for the pressure slope.

### `saturation_slopes`

- **In plain words:** Finds how liquid and vapor properties change as the boiling temperature changes. Use it to follow a substance along its boiling curve.

- **Call:** `saturation_slopes(fluid: Mapping[str, object], t: float, liquid0: float, vapor0: float) -> object`

- **Float32 form:** `saturation_slopes_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | `Mapping[str, object]` | none | Mapping with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | `float` | K | Temperature. | finite temperature with `0 < t < fluid.t_crit`, in K |
  | `liquid0` | `float` | mol/m³ | Start value for the liquid density. | finite starts with `0 < vapor0 < liquid0`, in mol/m³; close enough for convergence |
  | `vapor0` | `float` | mol/m³ | Start value for the vapor density. | finite starts with `0 < vapor0 < liquid0`, in mol/m³; close enough for convergence |

- **Result:** A frozen dataclass `saturation_slopes_values` with the fields `vap`, `drho_l_dt`, `drho_v_dt`, `dh_l_dt`, `dh_v_dt`, `c_sat_l`, `c_sat_v`. A `SaturationSlopes` with vaporization values, `drho_l_dt, drho_v_dt` in mol/(m³ K), `dh_l_dt, dh_v_dt, c_sat_l, c_sat_v` in J/(mol K).

- **Errors:** A field or input is invalid (`InvalidInputError`); a required value is not finite (`NoValueError`); or the solver fails to converge to distinct phases (`NoConvergenceError`). Endpoint state failures and non-finite slopes give `NoValueError`.
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.
  - `NoConvergenceError` (also an `ArithmeticError`): Give start values that are closer to the answer, or check that the state is inside the model range.

- **Example:**

  ```python
  out = helm.saturation_slopes(fluid, 202.2, 10860.0, 12.4)
  print(
      f"vap.sat.p={out.vap.sat.p:.6g} vap.sat.rho_l={out.vap.sat.rho_l:.6g} vap.sat.rho_v={out.vap.sat.rho_v:.6g} vap.sat.iterations={out.vap.sat.iterations}"
  )
  print(
      f"vap.dh={out.vap.dh:.6g} vap.ds={out.vap.ds:.6g} vap.dp_dt={out.vap.dp_dt:.6g} drho_l_dt={out.drho_l_dt:.6g}"
  )
  print(
      f"drho_v_dt={out.drho_v_dt:.6g} dh_l_dt={out.dh_l_dt:.6g} dh_v_dt={out.dh_v_dt:.6g} c_sat_l={out.c_sat_l:.6g}"
  )
  print(f"c_sat_v={out.c_sat_v:.6g}")
  ```

  ```text
  vap.sat.p=22816.3 vap.sat.rho_l=10343.7 vap.sat.rho_v=13.7386 vap.sat.iterations=6
  vap.dh=19756.8 vap.ds=97.709 vap.dp_dt=1344.17 drho_l_dt=-16.5125
  drho_v_dt=0.749278 dh_l_dt=107.204 dh_v_dt=30.1686 c_sat_l=107.074
  c_sat_v=-67.6704
  ```

- **Method:** Uses vaporization and state derivatives to calculate rates along the saturation curve.

### `flash_ph`

- **In plain words:** Finds temperature and density from pressure and enthalpy. It can also find how much vapor is present when liquid and vapor coexist.

- **Call:** `flash_ph(fluid: Mapping[str, object], p: float, h: float, t_lo: float, t_hi: float) -> object`

- **Float32 form:** `flash_ph_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | `Mapping[str, object]` | none | Mapping with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `p` | `float` | Pa | Pressure. | finite pressure > 0 Pa |
  | `h` | `float` | J/mol | Molar enthalpy. | finite molar enthalpy in J/mol, either sign |
  | `t_lo` | `float` | K | Lowest temperature to search. | finite bracket temperatures in K with `0 < t_lo < t_hi` |
  | `t_hi` | `float` | K | Highest temperature to search. | finite bracket temperatures in K with `0 < t_lo < t_hi` |

- **Result:** A frozen dataclass `px_flash` with the fields `t`, `rho`, `quality`. A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase.

- **Errors:** An input is invalid (`InvalidInputError`), the bracket does not contain an acceptable target (`NoValueError`), or a called state or solver fails; exhausted iterations give `NoConvergenceError`.
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.
  - `NoConvergenceError` (also an `ArithmeticError`): Give start values that are closer to the answer, or check that the state is inside the model range.

- **Example:**

  ```python
  out = helm.flash_ph(fluid, 156325.0, 9000.0, 150.0, 400.0)
  print(f"t={out.t:.6g} rho={out.rho:.6g} quality={out.quality:.6g}")
  ```

  ```text
  t=243.752 rho=356.029 quality=0.222155
  ```

- **Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

### `flash_ps`

- **In plain words:** Finds temperature and density from pressure and entropy. It can also find how much vapor is present when liquid and vapor coexist.

- **Call:** `flash_ps(fluid: Mapping[str, object], p: float, s: float, t_lo: float, t_hi: float) -> object`

- **Float32 form:** `flash_ps_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | `Mapping[str, object]` | none | Mapping with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `p` | `float` | Pa | Pressure. | finite pressure > 0 Pa |
  | `s` | `float` | J/(mol K) | Molar entropy. | finite molar entropy in J/(mol K), either sign |
  | `t_lo` | `float` | K | Lowest temperature to search. | finite bracket temperatures in K with `0 < t_lo < t_hi` |
  | `t_hi` | `float` | K | Highest temperature to search. | finite bracket temperatures in K with `0 < t_lo < t_hi` |

- **Result:** A frozen dataclass `px_flash` with the fields `t`, `rho`, `quality`. Its fields are described under [`flash_ph`](#flash_ph). A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase.

- **Errors:** An input is invalid (`InvalidInputError`), the bracket does not contain an acceptable target (`NoValueError`), or a called state or solver fails; exhausted iterations give `NoConvergenceError`.
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.
  - `NoConvergenceError` (also an `ArithmeticError`): Give start values that are closer to the answer, or check that the state is inside the model range.

- **Example:**

  ```python
  out = helm.flash_ps(fluid, 156325.0, 60.0, 150.0, 400.0)
  print(f"t={out.t:.6g} rho={out.rho:.6g} quality={out.quality:.6g}")
  ```

  ```text
  t=243.752 rho=97.493 quality=0.833744
  ```

- **Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

### `flash_tq`

- **In plain words:** Finds the properties of a boiling mixture when you know its temperature and vapor amount. Use it for a specified liquid and vapor share.

- **Call:** `flash_tq(fluid: Mapping[str, object], t: float, quality: float, rho_l0: float, vapor_start: float) -> object`

- **Float32 form:** `flash_tq_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | `Mapping[str, object]` | none | Mapping with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | `float` | K | Temperature. | finite temperature with `0 < t < fluid.t_crit`, in K |
  | `quality` | `float` | none | Vapor fraction of the mixture, from 0 to 1. | finite vapor mole fraction from 0 to 1, without units |
  | `rho_l0` | `float` | mol/m³ | Start value for the liquid density. | finite liquid start density > 0 mol/m³ |
  | `vapor_start` | `float` | mol/m³ | Start value for the vapor density. | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence |

- **Result:** A frozen dataclass `quality_flash` with the fields `t`, `p`, `rho_l`, `rho_v`, `rho`, `u`, `h`, `s`. A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).

- **Errors:** A field or input is invalid (`InvalidInputError`); a required value is not finite (`NoValueError`); or the solver fails to converge to distinct phases (`NoConvergenceError`). Endpoint state errors also pass through.
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.
  - `NoConvergenceError` (also an `ArithmeticError`): Give start values that are closer to the answer, or check that the state is inside the model range.

- **Example:**

  ```python
  out = helm.flash_tq(fluid, 202.2, 0.5, 10860.0, 12.4)
  print(f"t={out.t:.6g} p={out.p:.6g} rho_l={out.rho_l:.6g} rho_v={out.rho_v:.6g}")
  print(f"rho={out.rho:.6g} u={out.u:.6g} h={out.h:.6g} s={out.s:.6g}")
  ```

  ```text
  t=202.2 p=22816.3 rho_l=10343.7 rho_v=13.7386
  rho=27.4408 u=10297.4 h=11128.9 s=32.992
  ```

- **Method:** Solves saturation at temperature, then combines the two states by their mole fractions.

### `flash_pq`

- **In plain words:** Finds the properties of a boiling mixture when you know its pressure and vapor amount. Use it when the mixture pressure is fixed.

- **Call:** `flash_pq(fluid: Mapping[str, object], p: float, quality: float, t0: float, rho_l0: float, vapor_start: float) -> object`

- **Float32 form:** `flash_pq_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | `Mapping[str, object]` | none | Mapping with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `p` | `float` | Pa | Pressure. | finite pressure with `0 < p < fluid.p_crit`, in Pa |
  | `quality` | `float` | none | Vapor fraction of the mixture, from 0 to 1. | finite vapor mole fraction from 0 to 1, without units |
  | `t0` | `float` | K | Start temperature for the solver. | finite start temperature with `0 < t0 < fluid.t_crit`, in K |
  | `rho_l0` | `float` | mol/m³ | Start value for the liquid density. | finite liquid start density > 0 mol/m³ |
  | `vapor_start` | `float` | mol/m³ | Start value for the vapor density. | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence |

- **Result:** A frozen dataclass `quality_flash` with the fields `t`, `p`, `rho_l`, `rho_v`, `rho`, `u`, `h`, `s`. Its fields are described under [`flash_tq`](#flash_tq). A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).

- **Errors:** A field or input is invalid (`InvalidInputError`); a required value is not finite (`NoValueError`); or the solver fails to converge to distinct phases (`NoConvergenceError`). Endpoint state errors also pass through.
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.
  - `NoConvergenceError` (also an `ArithmeticError`): Give start values that are closer to the answer, or check that the state is inside the model range.

- **Example:**

  ```python
  out = helm.flash_pq(fluid, 195007.0, 0.5, 250.0, 9600.0, 100.0)
  print(f"t={out.t:.6g} p={out.p:.6g} rho_l={out.rho_l:.6g} rho_v={out.rho_v:.6g}")
  print(f"rho={out.rho:.6g} u={out.u:.6g} h={out.h:.6g} s={out.s:.6g}")
  ```

  ```text
  t=250 p=195007 rho_l=9597.59 rho_v=100.004
  rho=197.946 u=13065.8 h=14050.9 s=37.3353
  ```

- **Method:** Solves saturation at pressure, then combines the two states by their mole fractions.

### `flash_trho`

- **In plain words:** Finds whether a given amount of fluid in a fixed space splits into liquid and vapor. It returns mixture properties when a split occurs.

- **Call:** `flash_trho(fluid: Mapping[str, object], t: float, rho: float, rho_l0: float, vapor_start: float) -> object`

- **Float32 form:** `flash_trho_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | `Mapping[str, object]` | none | Mapping with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | `float` | K | Temperature. | finite temperature > 0 K |
  | `rho` | `float` | mol/m³ | Molar density. | finite bulk molar density > 0 mol/m³ |
  | `rho_l0` | `float` | mol/m³ | Start value for the liquid density. | finite liquid start density > 0 mol/m³ |
  | `vapor_start` | `float` | mol/m³ | Start value for the vapor density. | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. The start checks apply even at or above the critical temperature |

- **Result:** A frozen dataclass `density_flash` with the fields `phase`, `quality`, `state`, `flash`. A `DensityFlash::Single` with a `State`, or `TwoPhase` with a quality strictly between 0 and 1 and a `QualityFlash`; units are those of `state` and `flash_tq`.

- **Errors:** A field or input is invalid (`InvalidInputError`); a required value is not finite (`NoValueError`); or the solver fails to converge to distinct phases (`NoConvergenceError`). State and quality calculations can also fail.
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.
  - `NoConvergenceError` (also an `ArithmeticError`): Give start values that are closer to the answer, or check that the state is inside the model range.

- **Example:**

  ```python
  out = helm.flash_trho(fluid, 202.2, 5000.0, 10860.0, 12.4)
  print(
      f"phase={out.phase} quality={out.quality:.6g} state.p={out.state.p:.6g} state.z={out.state.z:.6g}"
  )
  print(
      f"state.u={out.state.u:.6g} state.h={out.state.h:.6g} state.s={out.state.s:.6g} state.a={out.state.a:.6g}"
  )
  print(
      f"state.g={out.state.g:.6g} state.cv={out.state.cv:.6g} state.cp={out.state.cp:.6g} state.w={out.state.w:.6g}"
  )
  print(
      f"state.dp_drho={out.state.dp_drho:.6g} state.dp_dt={out.state.dp_dt:.6g} state.ln_phi={out.state.ln_phi:.6g} flash.t={out.flash.t:.6g}"
  )
  print(
      f"flash.p={out.flash.p:.6g} flash.rho_l={out.flash.rho_l:.6g} flash.rho_v={out.flash.rho_v:.6g} flash.rho={out.flash.rho:.6g}"
  )
  print(f"flash.u={out.flash.u:.6g} flash.h={out.flash.h:.6g} flash.s={out.flash.s:.6g}")
  ```

  ```text
  phase=1 quality=0.0014214 state.p=0 state.z=0
  state.u=0 state.h=0 state.s=0 state.a=0
  state.g=0 state.cv=0 state.cp=0 state.w=0
  state.dp_drho=0 state.dp_dt=0 state.ln_phi=0 flash.t=202.2
  flash.p=22816.3 flash.rho_l=10343.7 flash.rho_v=13.7386 flash.rho=5000
  flash.u=1274.01 flash.h=1278.58 flash.s=-15.7237
  ```

- **Method:** Below the critical temperature, solves saturation and compares the bulk density with its endpoints; otherwise evaluates a uniform state.

### `ancillary_pressure`

- **In plain words:** Estimates boiling pressure from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

- **Call:** `ancillary_pressure(terms: Sequence[Mapping[str, object]], t_crit: float, p_crit: float, t: float) -> object`

- **Float32 form:** `ancillary_pressure_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | `Sequence[Mapping[str, object]]` | none | List of mappings, one for each term. | ancillary terms under the shared rules |
  | `t_crit` | `float` | K | Critical temperature. | finite critical temperature > 0 K |
  | `p_crit` | `float` | Pa | Critical pressure. | finite critical pressure > 0 Pa |
  | `t` | `float` | K | Temperature. | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** A Python `float`. Pressure in Pa. This is a fitted estimate, not a phase-balance solve.

- **Errors:** A coefficient or input is invalid (`InvalidInputError`), or the result is not finite (`NoValueError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.ancillary_pressure(fit, 404.45, 5036424.5, 300.0)
  print(f"{out:.6g}")
  ```

  ```text
  574032
  ```

- **Method:** Scales the exponential of a power sum by critical pressure.

### `ancillary_liquid_density`

- **In plain words:** Estimates boiling liquid density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

- **Call:** `ancillary_liquid_density(terms: Sequence[Mapping[str, object]], t_crit: float, rho_crit: float, t: float) -> object`

- **Float32 form:** `ancillary_liquid_density_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | `Sequence[Mapping[str, object]]` | none | List of mappings, one for each term. | ancillary terms under the shared rules |
  | `t_crit` | `float` | K | Critical temperature. | finite critical temperature > 0 K |
  | `rho_crit` | `float` | mol/m³ | Critical density. | finite critical density > 0 mol/m³ |
  | `t` | `float` | K | Temperature. | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** A Python `float`. Liquid molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.

- **Errors:** A coefficient or input is invalid (`InvalidInputError`), or the result is not finite (`NoValueError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.ancillary_liquid_density(fit, 404.45, 5178.6, 300.0)
  print(f"{out:.6g}")
  ```

  ```text
  -3163.63
  ```

- **Method:** Scales one plus a power sum by critical density.

### `ancillary_vapor_density`

- **In plain words:** Estimates boiling vapor density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

- **Call:** `ancillary_vapor_density(terms: Sequence[Mapping[str, object]], t_crit: float, rho_crit: float, t: float) -> object`

- **Float32 form:** `ancillary_vapor_density_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | `Sequence[Mapping[str, object]]` | none | List of mappings, one for each term. | ancillary terms under the shared rules |
  | `t_crit` | `float` | K | Critical temperature. | finite critical temperature > 0 K |
  | `rho_crit` | `float` | mol/m³ | Critical density. | finite critical density > 0 mol/m³ |
  | `t` | `float` | K | Temperature. | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** A Python `float`. Vapor molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.

- **Errors:** A coefficient or input is invalid (`InvalidInputError`), or the result is not finite (`NoValueError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.ancillary_vapor_density(fit, 404.45, 5178.6, 300.0)
  print(f"{out:.6g}")
  ```

  ```text
  1034.2
  ```

- **Method:** Scales the exponential of a power sum by critical density.

### `ancillary_pressure_dt`

- **In plain words:** Finds how a fitted boiling pressure changes with temperature. Use it when you need the slope of your fit.

- **Call:** `ancillary_pressure_dt(terms: Sequence[Mapping[str, object]], t_crit: float, p_crit: float, t: float) -> object`

- **Float32 form:** `ancillary_pressure_dt_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | `Sequence[Mapping[str, object]]` | none | List of mappings, one for each term. | ancillary terms under the shared rules |
  | `t_crit` | `float` | K | Critical temperature. | finite critical temperature > 0 K |
  | `p_crit` | `float` | Pa | Critical pressure. | finite critical value > 0 Pa |
  | `t` | `float` | K | Temperature. | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** A Python `float`. Temperature slope in Pa/K.

- **Errors:** A coefficient or input is invalid (`InvalidInputError`), or the result is not finite (`NoValueError`). At the critical temperature, an exponent below one can make the slope non-finite.
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.ancillary_pressure_dt(fit, 404.45, 5036424.5, 300.0)
  print(f"{out:.6g}")
  ```

  ```text
  15361.8
  ```

- **Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### `ancillary_liquid_density_dt`

- **In plain words:** Finds how a fitted boiling liquid density changes with temperature. Use it when you need the slope of your fit.

- **Call:** `ancillary_liquid_density_dt(terms: Sequence[Mapping[str, object]], t_crit: float, rho_crit: float, t: float) -> object`

- **Float32 form:** `ancillary_liquid_density_dt_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | `Sequence[Mapping[str, object]]` | none | List of mappings, one for each term. | ancillary terms under the shared rules |
  | `t_crit` | `float` | K | Critical temperature. | finite critical temperature > 0 K |
  | `rho_crit` | `float` | mol/m³ | Critical density. | finite critical value > 0 mol/m³ |
  | `t` | `float` | K | Temperature. | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** A Python `float`. Temperature slope in mol/(m³ K).

- **Errors:** A coefficient or input is invalid (`InvalidInputError`), or the result is not finite (`NoValueError`). At the critical temperature, an exponent below one can make the slope non-finite.
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.ancillary_liquid_density_dt(fit, 404.45, 5178.6, 300.0)
  print(f"{out:.6g}")
  ```

  ```text
  74.988
  ```

- **Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### `ancillary_vapor_density_dt`

- **In plain words:** Finds how a fitted boiling vapor density changes with temperature. Use it when you need the slope of your fit.

- **Call:** `ancillary_vapor_density_dt(terms: Sequence[Mapping[str, object]], t_crit: float, rho_crit: float, t: float) -> object`

- **Float32 form:** `ancillary_vapor_density_dt_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | `Sequence[Mapping[str, object]]` | none | List of mappings, one for each term. | ancillary terms under the shared rules |
  | `t_crit` | `float` | K | Critical temperature. | finite critical temperature > 0 K |
  | `rho_crit` | `float` | mol/m³ | Critical density. | finite critical value > 0 mol/m³ |
  | `t` | `float` | K | Temperature. | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** A Python `float`. Temperature slope in mol/(m³ K).

- **Errors:** A coefficient or input is invalid (`InvalidInputError`), or the result is not finite (`NoValueError`). At the critical temperature, an exponent below one can make the slope non-finite.
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.ancillary_vapor_density_dt(fit, 404.45, 5178.6, 300.0)
  print(f"{out:.6g}")
  ```

  ```text
  14.9756
  ```

- **Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### `surface_tension`

- **In plain words:** Estimates the force along a liquid surface from your fitted data. Use it when you need the surface tension at a given temperature.

- **Call:** `surface_tension(terms: Sequence[Mapping[str, object]], t_crit: float, t: float) -> object`

- **Float32 form:** `surface_tension_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | `Sequence[Mapping[str, object]]` | none | List of mappings, one for each term. | ancillary terms under the shared rules; Here `n` is in N/m |
  | `t_crit` | `float` | K | Critical temperature. | finite critical temperature > 0 K |
  | `t` | `float` | K | Temperature. | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** A Python `float`. Surface tension in N/m; zero at the critical temperature.

- **Errors:** A coefficient or input is invalid (`InvalidInputError`), or the result is not finite (`NoValueError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.surface_tension(fit, 404.45, 300.0)
  print(f"{out:.6g}")
  ```

  ```text
  -1.6109
  ```

- **Method:** Adds powers of the reduced distance below the critical temperature in list order.

### `surface_tension_dt`

- **In plain words:** Finds how surface tension changes as temperature rises. Use it to find the slope of your surface-tension fit.

- **Call:** `surface_tension_dt(terms: Sequence[Mapping[str, object]], t_crit: float, t: float) -> object`

- **Float32 form:** `surface_tension_dt_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | `Sequence[Mapping[str, object]]` | none | List of mappings, one for each term. | ancillary terms under the shared rules; Here `n` is in N/m |
  | `t_crit` | `float` | K | Critical temperature. | finite critical temperature > 0 K |
  | `t` | `float` | K | Temperature. | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** A Python `float`. Surface-tension slope in N/(m K).

- **Errors:** A coefficient or input is invalid (`InvalidInputError`), or the result is not finite (`NoValueError`). At the critical temperature, an exponent below one can make the slope non-finite.
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.surface_tension_dt(fit, 404.45, 300.0)
  print(f"{out:.6g}")
  ```

  ```text
  0.0144804
  ```

- **Method:** Differentiates the power sum with respect to temperature.

### `ancillary_temperature`

- **In plain words:** Finds a boiling temperature from a fitted pressure curve. Use it to get a starting temperature for a more detailed solve.

- **Call:** `ancillary_temperature(terms: Sequence[Mapping[str, object]], t_crit: float, p_crit: float, t_min: float, p: float) -> object`

- **Float32 form:** `ancillary_temperature_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | `Sequence[Mapping[str, object]]` | none | List of mappings, one for each term. | ancillary terms under the shared rules |
  | `t_crit` | `float` | K | Critical temperature. | finite critical temperature > 0 K |
  | `p_crit` | `float` | Pa | Critical pressure. | finite critical pressure > 0 Pa |
  | `t_min` | `float` | K | Lowest temperature of the search. | finite lower bracket temperature with `0 < t_min < t_crit`, in K |
  | `p` | `float` | Pa | Pressure. | finite target pressure with `0 < p < p_crit`, in Pa. The pressure fit must increase across the interval |

- **Result:** A Python `float`. Estimated temperature in K within `[t_min, t_crit]`.

- **Errors:** An input or fit term is invalid (`InvalidInputError`), target pressure is below the fitted lower endpoint or an evaluation is non-finite (`NoValueError`), or 200 steps do not converge (`NoConvergenceError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.
  - `NoConvergenceError` (also an `ArithmeticError`): Give start values that are closer to the answer, or check that the state is inside the model range.

- **Example:**

  ```python
  out = helm.ancillary_temperature(fit, 404.45, 5036424.5, 200.0, 1000000.0)
  print(f"{out:.6g}")
  ```

  ```text
  322.097
  ```

- **Method:** Bisects temperature using the logarithm of fitted pressure divided by target pressure.

### `saturation_p_from_ancillary`

- **In plain words:** Finds a boiling state at a known pressure with fitted curves to supply the starting values. Use it when you do not have starting densities.

- **Call:** `saturation_p_from_ancillary(fluid: Mapping[str, object], pressure: Sequence[Mapping[str, object]], liquid: Sequence[Mapping[str, object]], vapor: Sequence[Mapping[str, object]], t_min: float, p: float) -> object`

- **Float32 form:** `saturation_p_from_ancillary_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | `Mapping[str, object]` | none | Mapping with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `pressure` | `Sequence[Mapping[str, object]]` | none | List of mappings with `n` and `t` (a fit of the boiling pressure). | ancillary term lists for pressure, liquid density and vapor density under the shared rules |
  | `liquid` | `Sequence[Mapping[str, object]]` | none | List of mappings with `n` and `t` (a fit of the liquid density). | ancillary term lists for pressure, liquid density and vapor density under the shared rules |
  | `vapor` | `Sequence[Mapping[str, object]]` | none | List of mappings with `n` and `t` (a fit of the vapor density). | ancillary term lists for pressure, liquid density and vapor density under the shared rules |
  | `t_min` | `float` | K | Lowest temperature of the search. | finite lower bracket temperature with `0 < t_min < fluid.t_crit`, in K |
  | `p` | `float` | Pa | Pressure. | finite target pressure with `0 < p < fluid.p_crit`, in Pa. The pressure fit must increase and cover the target; density fits must give ordered positive starts |

- **Result:** A frozen dataclass `saturation_p_values` with the fields `t`, `rho_l`, `rho_v`, `iterations`. Its fields are described under [`saturation_p`](#saturation_p). A `SaturationP` with temperature in K, both densities in mol/m³ and an iteration count.

- **Errors:** Fit inversion, either density fit, the fluid check or saturation solving fails; propagates `InvalidInputError`, `NoValueError` and `NoConvergenceError`.
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.
  - `NoConvergenceError` (also an `ArithmeticError`): Give start values that are closer to the answer, or check that the state is inside the model range.

- **Example:**

  ```python
  out = helm.saturation_p_from_ancillary(fluid, fit, liquid_fit, vapor_fit, 200.0, 1000000.0)
  print(f"t={out.t:.6g} rho_l={out.rho_l:.6g} rho_v={out.rho_v:.6g} iterations={out.iterations}")
  ```

  ```text
  t=311.082 rho_l=8657.82 rho_v=481.735 iterations=6
  ```

- **Method:** Inverts the pressure fit, evaluates both density fits, then calls `saturation_p` with these starts.

### `critical_point`

- **In plain words:** Finds the critical point, where liquid and vapor become the same. Use it to find or check the critical values of your model.

- **Call:** `critical_point(fluid: Mapping[str, object], t0: float, rho0: float) -> object`

- **Float32 form:** `critical_point_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:** `fluid` is the shared fluid mapping; `t0` is the start temperature in K; `rho0` is the start density in mol/m³ (for example the reducing values).

- **Result:** A frozen dataclass `critical_point_values` with the fields `t` (K), `rho` (mol/m³), `p` (Pa) and `iterations`.

- **Errors:** Propagates `InvalidInputError`, `NoValueError` and `NoConvergenceError`. A model can have more than one solution; the start decides which one is found.

- **Example:**

  ```python
  out = helm.critical_point(fluid, 400.0, 5000.0)
  print(f"t={out.t:.6g} rho={out.rho:.6g} p={out.p:.6g} iterations={out.iterations}")
  ```

  ```text
  t=404.453 rho=5178.6 p=5.03642e+06 iterations=7
  ```

- **Method:** Solves for the state where the first and second derivatives of pressure with respect to density are both zero, with a Newton iteration from your start.

### `saturation_t_from_spinodal`

- **In plain words:** Finds the liquid and vapor that coexist at a temperature without any start from you. Use it when you have no fitted curves.

- **Call:** `saturation_t_from_spinodal(fluid: Mapping[str, object], t: float) -> object`

- **Float32 form:** `saturation_t_from_spinodal_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:** `fluid` is the shared fluid mapping; `t` is the temperature in K, below the critical temperature.

- **Result:** A frozen dataclass `saturation_values` with the fields `p`, `rho_l`, `rho_v`, `iterations`, as for [`saturation_t`](#saturation_t).

- **Errors:** Propagates `InvalidInputError`, `NoValueError` and `NoConvergenceError`.

- **Example:**

  ```python
  out = helm.saturation_t_from_spinodal(fluid, 300.0)
  print(f"p={out.p:.6g} rho_l={out.rho_l:.6g} rho_v={out.rho_v:.6g} iterations={out.iterations}")
  ```

  ```text
  p=784101 rho_l=8836.45 rho_v=377.167 iterations=2
  ```

- **Method:** Finds the spinodal densities, takes starts from them, then solves for equal pressure and equal Gibbs energy.

### `saturation_t_from_ancillary`

- **In plain words:** Finds the liquid and vapor that coexist at a temperature, with starts from your fitted curves. Use it when you have density fits.

- **Call:** `saturation_t_from_ancillary(fluid: Mapping[str, object], liquid: Sequence[Mapping[str, object]], vapor: Sequence[Mapping[str, object]], t: float) -> object`

- **Float32 form:** `saturation_t_from_ancillary_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:** `fluid` is the shared fluid mapping; `liquid` and `vapor` are lists of mappings with `n` and `t` (fits of the liquid and vapor density); `t` is the temperature in K.

- **Result:** A frozen dataclass `saturation_values`, as for [`saturation_t_from_spinodal`](#saturation_t_from_spinodal).

- **Errors:** Propagates `InvalidInputError`, `NoValueError` and `NoConvergenceError`.

- **Example:**

  ```python
  out = helm.saturation_t_from_ancillary(fluid, liquid_fit, vapor_fit, 300.0)
  print(f"p={out.p:.6g} rho_l={out.rho_l:.6g} rho_v={out.rho_v:.6g} iterations={out.iterations}")
  ```

  ```text
  p=784101 rho_l=8836.45 rho_v=377.167 iterations=9
  ```

- **Method:** Evaluates both density fits at the temperature and solves for equal pressure and equal Gibbs energy from these starts.

### `virial_b`

- **In plain words:** Finds the first correction to ideal-gas behavior as density rises. Use it for a gas at low density.

- **Call:** `virial_b(fluid: Mapping[str, object], t: float) -> object`

- **Float32 form:** `virial_b_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | `Mapping[str, object]` | none | Mapping with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | `float` | K | Temperature. | finite temperature > 0 K |

- **Result:** A Python `float`. Second virial coefficient in m³/mol; either sign is allowed.

- **Errors:** A fluid field or temperature is invalid (`InvalidInputError`), or a required value is not finite (`NoValueError`); energy errors pass through.
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.virial_b(fluid, 200.0)
  print(f"{out:.6g}")
  ```

  ```text
  -0.000901791
  ```

- **Method:** Evaluates the first residual density derivative at zero density and divides by the reference density.

### `virial_c`

- **In plain words:** Finds the next correction to ideal-gas behavior at low density. Use it when the first correction alone is not enough.

- **Call:** `virial_c(fluid: Mapping[str, object], t: float) -> object`

- **Float32 form:** `virial_c_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | `Mapping[str, object]` | none | Mapping with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | `float` | K | Temperature. | finite temperature > 0 K |

- **Result:** A Python `float`. Third virial coefficient in m⁶/mol²; either sign is allowed.

- **Errors:** A fluid field or temperature is invalid (`InvalidInputError`), or a required value is not finite (`NoValueError`); energy errors pass through.
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.virial_c(fluid, 200.0)
  print(f"{out:.6g}")
  ```

  ```text
  6.4e-08
  ```

- **Method:** Evaluates the second residual density derivative at zero density and divides by the squared reference density.

### `virial_b_dt`

- **In plain words:** Finds how the first low-density gas correction changes with temperature. Use it to study temperature effects in a dilute gas.

- **Call:** `virial_b_dt(fluid: Mapping[str, object], t: float) -> object`

- **Float32 form:** `virial_b_dt_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | `Mapping[str, object]` | none | Mapping with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | `float` | K | Temperature. | finite temperature > 0 K |

- **Result:** A Python `float`. Temperature derivative of the second virial coefficient in m³/(mol K).

- **Errors:** A fluid field or temperature is invalid (`InvalidInputError`), or a required value is not finite (`NoValueError`); energy errors pass through.
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.virial_b_dt(fluid, 200.0)
  print(f"{out:.6g}")
  ```

  ```text
  7.36371e-06
  ```

- **Method:** Uses the mixed residual derivative at zero density and changes from reduced to physical temperature.

### `joule_thomson_zero_density`

- **In plain words:** Finds whether a very dilute gas cools or warms during a pressure drop at fixed enthalpy. Use it for the limit as gas density approaches zero.

- **Call:** `joule_thomson_zero_density(fluid: Mapping[str, object], t: float) -> object`

- **Float32 form:** `joule_thomson_zero_density_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | `Mapping[str, object]` | none | Mapping with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | `float` | K | Temperature. | finite temperature > 0 K |

- **Result:** A Python `float`. Limiting Joule-Thomson coefficient in K/Pa.

- **Errors:** A fluid field or temperature is invalid (`InvalidInputError`), or a required value is not finite (`NoValueError`); energy errors pass through.
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.joule_thomson_zero_density(fluid, 300.0)
  print(f"{out:.6g}")
  ```

  ```text
  3.47697e-05
  ```

- **Method:** Combines the second virial coefficient and its temperature derivative with the ideal-gas heat capacity.

### `boyle_temperature`

- **In plain words:** Finds a temperature where the first low-density correction to ideal-gas behavior is zero. Use it to locate a Boyle temperature within your chosen limits.

- **Call:** `boyle_temperature(fluid: Mapping[str, object], t_lo: float, t_hi: float) -> object`

- **Float32 form:** `boyle_temperature_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | `Mapping[str, object]` | none | Mapping with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t_lo` | `float` | K | Lowest temperature to search. | finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint |
  | `t_hi` | `float` | K | Highest temperature to search. | finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint |

- **Result:** A Python `float`. A root temperature in K within the bracket; the interval can contain more than one root.

- **Errors:** A field or endpoint is invalid (`InvalidInputError`), the endpoint signs agree without a zero, or a required value is not finite (`NoValueError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.boyle_temperature(fluid, 500.0, 3000.0)
  print(f"{out:.6g}")
  ```

  ```text
  1436.35
  ```

- **Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.

### `joule_thomson_inversion_zero_density`

- **In plain words:** Finds where a very dilute gas changes between cooling and warming during a pressure drop. Use it to locate this change within a temperature interval.

- **Call:** `joule_thomson_inversion_zero_density(fluid: Mapping[str, object], t_lo: float, t_hi: float) -> object`

- **Float32 form:** `joule_thomson_inversion_zero_density_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | `Mapping[str, object]` | none | Mapping with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t_lo` | `float` | K | Lowest temperature to search. | finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint |
  | `t_hi` | `float` | K | Highest temperature to search. | finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint |

- **Result:** A Python `float`. A root temperature in K within the bracket; the interval can contain more than one root.

- **Errors:** A field or endpoint is invalid (`InvalidInputError`), the endpoint signs agree without a zero, or a required value is not finite (`NoValueError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.joule_thomson_inversion_zero_density(fluid, 1000.0, 6000.0)
  print(f"{out:.6g}")
  ```

  ```text
  2500.78
  ```

- **Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.

### `reducing_gerg`

- **In plain words:** Finds the scaling temperature and density of a mixture with the GERG-2008 rules. Use it before you work out the energy of a mixture.

- **Call:** `reducing_gerg(x: Sequence[float], pure: Sequence[Mapping[str, object]], pairs: Sequence[Mapping[str, object]]) -> object`

- **Float32 form:** `reducing_gerg_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `Sequence[float]` | mol/mol | Mole fractions of the components. | 1 to 8 finite non-negative numbers summing to 1 |
  | `pure` | `Sequence[Mapping[str, object]]` | K, mol/m^3 | Pure-component critical points (`t_c`, `rho_c`). | same length as `x`, finite and positive |
  | `pairs` | `Sequence[Mapping[str, object]]` | none | Binary GERG pair parameters (`beta_t`, `gamma_t`, `beta_v`, `gamma_v`) for `i < j`. | length `n * (n - 1) / 2`, finite and positive |

- **Result:** A frozen dataclass with `t_r` (K), `rho_r` (mol/m^3), `dt_dx` (tuple of floats in K) and `drho_dx` (tuple of floats in mol/m^3).

- **Errors:** Raises `InvalidInputError` for invalid lengths, fractions or parameters, and `NoValueError` if a reducing value is not finite and positive.

- **Example:**

  ```python
  mix_x = [0.25, 0.75]
  mix_pure = [{"t_c": 200.0, "rho_c": 8000.0}, {"t_c": 300.0, "rho_c": 5000.0}]
  mix_gerg = [{"beta_t": 1.25, "gamma_t": 0.875, "beta_v": 0.75, "gamma_v": 1.125}]
  out = helm.reducing_gerg(mix_x, mix_pure, mix_gerg)
  print(f"{out.t_r:.6g} {out.rho_r:.6g}")
  ```

  ```text
  269.331 5649.61
  ```

- **Method:** Evaluates the Kunz and Wagner GERG-2008 reducing sums and their exact analytical partial derivatives with respect to mole fractions.

### `reducing_lj`

- **In plain words:** Finds the scaling temperature and density of a mixture with the Lemmon-Jacobsen rules. Use it when your pair parameters are of this kind.

- **Call:** `reducing_lj(x: Sequence[float], pure: Sequence[Mapping[str, object]], pairs: Sequence[Mapping[str, object]]) -> object`

- **Float32 form:** `reducing_lj_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `Sequence[float]` | mol/mol | Mole fractions of the components. | 1 to 8 finite non-negative numbers summing to 1 |
  | `pure` | `Sequence[Mapping[str, object]]` | K, mol/m^3 | Pure-component critical points (`t_c`, `rho_c`). | same length as `x`, finite and positive |
  | `pairs` | `Sequence[Mapping[str, object]]` | K, m^3/mol | Binary excess parameters (`zeta_t`, `zeta_v`) for `i < j`. | length `n * (n - 1) / 2`, finite of any sign |

- **Result:** A frozen dataclass with `t_r` (K), `rho_r` (mol/m^3), `dt_dx` (tuple of floats in K) and `drho_dx` (tuple of floats in mol/m^3).

- **Errors:** Raises `InvalidInputError` for invalid lengths, fractions or parameters, and `NoValueError` if a reducing value is not finite and positive.

- **Example:**

  ```python
  mix_lj = [{"zeta_t": -12.5, "zeta_v": 2**-16}]
  out = helm.reducing_lj(mix_x, mix_pure, mix_lj)
  print(f"{out.t_r:.6g} {out.rho_r:.6g}")
  ```

  ```text
  272.656 5431.51
  ```

- **Method:** Evaluates the Lemmon-Jacobsen reducing sums and their exact analytical partial derivatives with respect to mole fractions.

### `mixture_alpha`

- **In plain words:** Finds the reduced energy of a mixture and its rates of change, without a departure term. Use it when you have an equation for each component.

- **Call:** `mixture_alpha(x: Sequence[float], components: Sequence[Mapping[str, object]], reducing: Mapping[str, object], delta: float, tau: float) -> object`

- **Float32 form:** `mixture_alpha_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `Sequence[float]` | mol/mol | Mole fractions of the components. | 1 to 8 finite non-negative numbers summing to 1 |
  | `components` | `Sequence[Mapping[str, object]]` | none | Component mappings with `critical`, `ideal` and `residual`. | same length as `x`; valid pure-component models |
  | `reducing` | `Mapping[str, object]` | K, mol/m^3 | Mixture reducing state (`t_r`, `rho_r`). | finite and positive |
  | `delta` | `float` | none | Reduced density `rho / rho_r`. | finite and greater than 0 |
  | `tau` | `float` | none | Inverse reduced temperature `T_r / T`. | finite and greater than 0 |

- **Result:** A frozen dataclass with `ideal` and `residual` derivative records (`a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`), plus `ideal_dx` and `residual_dx` tuples.

- **Errors:** Raises `InvalidInputError` for invalid lengths, fractions, models or state inputs, and `NoValueError` if any derivative is not finite.

- **Example:**

  ```python
  mix_components = [
      {
          "critical": mix_pure[0],
          "ideal": {
              "a1": 0.5,
              "a2": -0.25,
              "c": 2.5,
              "power": [{"n": 0.75, "t": -0.5}],
              "planck": [{"v": 1.5, "theta": 2.0}],
          },
          "residual": {"power": [{"n": 0.5, "d": 1, "t": 0.5, "l": 0, "gamma": 0.0}]},
      },
      {
          "critical": mix_pure[1],
          "ideal": {
              "a1": -1.0,
              "a2": 0.5,
              "c": 3.0,
              "power": [{"n": -0.25, "t": 1.5}],
              "planck": [{"v": 0.5, "theta": 1.0}],
          },
          "residual": {"power": [{"n": -0.75, "d": 1, "t": 0.5, "l": 0, "gamma": 0.0}]},
      },
  ]
  mix_red = {"t_r": 320.0, "rho_r": 5120.0}
  out = helm.mixture_alpha(mix_x, mix_components, mix_red, 0.5, 1.25)
  print(f"{out.ideal.a:.6g} {out.residual.a:.6g}")
  ```

  ```text
  -1.63404 -0.24457
  ```

- **Method:** Sums the mole-fraction-weighted ideal-gas and residual Helmholtz energies of the components with the ideal-mixing term `x_i ln(x_i)` and exact scaling derivatives.

### `mixture_alpha_departure`

- **In plain words:** Finds the reduced energy of a mixture and its rates of change, with a departure term. Use it when your mixture model has departure terms.

- **Call:** `mixture_alpha_departure(x: Sequence[float], components: Sequence[Mapping[str, object]], reducing: Mapping[str, object], delta: float, tau: float, pairs: Sequence[Mapping[str, object]]) -> object`

- **Float32 form:** `mixture_alpha_departure_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `Sequence[float]` | mol/mol | Mole fractions of the components. | 1 to 8 finite non-negative numbers summing to 1 |
  | `components` | `Sequence[Mapping[str, object]]` | none | Component mappings with `critical`, `ideal` and `residual`. | same length as `x`; valid pure-component models |
  | `reducing` | `Mapping[str, object]` | K, mol/m^3 | Mixture reducing state (`t_r`, `rho_r`). | finite and positive |
  | `delta` | `float` | none | Reduced density `rho / rho_r`. | finite and greater than 0 |
  | `tau` | `float` | none | Inverse reduced temperature `T_r / T`. | finite and greater than 0 |
  | `pairs` | `Sequence[Mapping[str, object]]` | none | Binary departure mappings (`f`, optional `power` and `gerg` term sequences) for `i < j`. | length `n * (n - 1) / 2`, finite `f` and valid terms |

- **Result:** A frozen dataclass with `ideal` and `residual` derivative records (`a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`), plus `ideal_dx` and `residual_dx` tuples.

- **Errors:** Raises `InvalidInputError` for invalid lengths, fractions, models, departure pairs or state inputs, and `NoValueError` if any derivative is not finite.

- **Example:**

  ```python
  mix_dep = [
      {
          "f": 0.5,
          "power": [{"n": 0.5, "d": 1, "t": 0.5, "l": 0, "gamma": 0.0}],
          "gerg": [
              {"n": 0.375, "d": 2, "t": 1.25, "eta": 1.0, "epsilon": 0.5, "beta": 0.75, "gamma": 0.5}
          ],
      }
  ]
  out = helm.mixture_alpha_departure(mix_x, mix_components, mix_red, 0.5, 1.25, mix_dep)
  print(f"{out.ideal.a:.6g} {out.residual.a:.6g}")
  ```

  ```text
  -1.63404 -0.206749
  ```

- **Method:** Evaluates `mixture_alpha` and adds the binary departure function derivatives and composition derivatives to the residual part.

### `departure`

- **In plain words:** Finds the extra energy that comes from the way pairs of components interact in a mixture. Use it when your mixture model has departure terms.

- **Call:** `departure(x: Sequence[float], pairs: Sequence[Mapping[str, object]], delta: float, tau: float) -> object`

- **Float32 form:** `departure_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `Sequence[float]` | mol/mol | Mole fractions of the components. | 1 to 8 finite non-negative numbers summing to 1 |
  | `pairs` | `Sequence[Mapping[str, object]]` | none | Binary departure mappings (`f`, optional `power` and `gerg` term sequences) for `i < j`. | length `n * (n - 1) / 2`, finite `f` and valid terms |
  | `delta` | `float` | none | Reduced density `rho / rho_r`. | finite and greater than 0 |
  | `tau` | `float` | none | Inverse reduced temperature `T_r / T`. | finite and greater than 0 |

- **Result:** A frozen dataclass with `derivs` (`a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`) and `dx` (tuple of composition derivatives).

- **Errors:** Raises `InvalidInputError` for invalid lengths, fractions, departure terms or state inputs, and `NoValueError` if any derivative is not finite.

- **Example:**

  ```python
  out = helm.departure(mix_x, mix_dep, 0.5, 1.25)
  print(f"{out.derivs.a:.6g} {out.derivs.a_d:.6g}")
  ```

  ```text
  0.0378205 0.0901619
  ```

- **Method:** Sums the weighted power and GERG exponential-Gaussian departure terms over all unordered pairs `i < j`, skipping evaluation when `f == 0`.


### `water_viscosity`

- **In plain words:** Finds how strongly ordinary water resists flow, without the extra effect near its critical point.

- **Call:** `water_viscosity(t: float, rho: float) -> float`

- **Float32 form:** `water_viscosity_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `t` | `float` | K | Temperature. | finite, > 0 K |
  | `rho` | `float` | kg/m³ | Density. | finite, >= 0 kg/m³ |

- **Result:** A `float`: the viscosity in Pa s.

- **Errors:** An input is invalid (`InvalidInputError`); A value is not finite or the result is not usable (`NoValueError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.water_viscosity(298.15, 998.0)
  print(f"viscosity={out:.6g}")
  ```

  ```text
  viscosity=0.000889735
  ```

- **Method:** IAPWS R12-08 base correlation.

### `water_viscosity_f32`

- **In plain words:** Finds how strongly ordinary water resists flow, without the extra effect near its critical point.

- **Call:** `water_viscosity_f32(t: float, rho: float) -> float`

- **Float32 form:** This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `t` | `float` | K | Temperature. | finite, > 0 K |
  | `rho` | `float` | kg/m³ | Density. | finite, >= 0 kg/m³ |

- **Result:** A `float`: the viscosity in Pa s.

- **Errors:** An input is invalid (`InvalidInputError`); A value is not finite or the result is not usable (`NoValueError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.water_viscosity_f32(298.15, 998.0)
  print(f"viscosity={out:.6g}")
  ```

  ```text
  viscosity=0.000889734
  ```

- **Method:** IAPWS R12-08 base correlation.

### `water_viscosity_enhanced`

- **In plain words:** Finds how strongly ordinary water resists flow, with the extra effect near its critical point.

- **Call:** `water_viscosity_enhanced(t: float, rho: float, drho_dp: float, drho_dp_ref: float) -> float`

- **Float32 form:** `water_viscosity_enhanced_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `t` | `float` | K | Temperature. | finite, > 0 K |
  | `rho` | `float` | kg/m³ | Density. | finite, >= 0 kg/m³ |
  | `drho_dp` | `float` | kg/(m³ Pa) | Slope of density with pressure at `t`. | finite, >= 0 |
  | `drho_dp_ref` | `float` | kg/(m³ Pa) | The same slope at 970.644 K and the same density. | finite, >= 0 |

- **Result:** A `float`: the viscosity in Pa s.

- **Errors:** An input is invalid (`InvalidInputError`); A value is not finite or the result is not usable (`NoValueError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.water_viscosity_enhanced(298.15, 998.0, 0.0, 0.0)
  print(f"viscosity={out:.6g}")
  ```

  ```text
  viscosity=0.000889735
  ```

- **Method:** IAPWS R12-08 scientific critical enhancement.

### `water_viscosity_enhanced_f32`

- **In plain words:** Finds how strongly ordinary water resists flow, with the extra effect near its critical point.

- **Call:** `water_viscosity_enhanced_f32(t: float, rho: float, drho_dp: float, drho_dp_ref: float) -> float`

- **Float32 form:** This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `t` | `float` | K | Temperature. | finite, > 0 K |
  | `rho` | `float` | kg/m³ | Density. | finite, >= 0 kg/m³ |
  | `drho_dp` | `float` | kg/(m³ Pa) | Slope of density with pressure at `t`. | finite, >= 0 |
  | `drho_dp_ref` | `float` | kg/(m³ Pa) | The same slope at 970.644 K and the same density. | finite, >= 0 |

- **Result:** A `float`: the viscosity in Pa s.

- **Errors:** An input is invalid (`InvalidInputError`); A value is not finite or the result is not usable (`NoValueError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.water_viscosity_enhanced_f32(298.15, 998.0, 0.0, 0.0)
  print(f"viscosity={out:.6g}")
  ```

  ```text
  viscosity=0.000889734
  ```

- **Method:** IAPWS R12-08 scientific critical enhancement.

### `water_conductivity`

- **In plain words:** Finds how well ordinary water conducts heat, without the extra effect near its critical point.

- **Call:** `water_conductivity(t: float, rho: float) -> float`

- **Float32 form:** `water_conductivity_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `t` | `float` | K | Temperature. | finite, > 0 K |
  | `rho` | `float` | kg/m³ | Density. | finite, >= 0 kg/m³ |

- **Result:** A `float`: the conductivity in W/(m K).

- **Errors:** An input is invalid (`InvalidInputError`); A value is not finite or the result is not usable (`NoValueError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.water_conductivity(298.15, 998.0)
  print(f"conductivity={out:.6g}")
  ```

  ```text
  conductivity=0.607713
  ```

- **Method:** IAPWS R15-11 base correlation.

### `water_conductivity_f32`

- **In plain words:** Finds how well ordinary water conducts heat, without the extra effect near its critical point.

- **Call:** `water_conductivity_f32(t: float, rho: float) -> float`

- **Float32 form:** This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `t` | `float` | K | Temperature. | finite, > 0 K |
  | `rho` | `float` | kg/m³ | Density. | finite, >= 0 kg/m³ |

- **Result:** A `float`: the conductivity in W/(m K).

- **Errors:** An input is invalid (`InvalidInputError`); A value is not finite or the result is not usable (`NoValueError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.water_conductivity_f32(298.15, 998.0)
  print(f"conductivity={out:.6g}")
  ```

  ```text
  conductivity=0.607711
  ```

- **Method:** IAPWS R15-11 base correlation.

### `water_conductivity_enhanced`

- **In plain words:** Finds how well ordinary water conducts heat, with the extra effect near its critical point.

- **Call:** `water_conductivity_enhanced(t: float, rho: float, critical: Mapping[str, float]) -> float`

- **Float32 form:** `water_conductivity_enhanced_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `t` | `float` | K | Temperature. | finite, > 0 K |
  | `rho` | `float` | kg/m³ | Density. | finite, >= 0 kg/m³ |
  | `critical` | `Mapping[str, float]` | mixed | Hashref with `cp`, `cv` (J/(kg K)), `viscosity` (Pa s), `drho_dp` and `drho_dp_ref` (kg/(m³ Pa)). | `cp >= cv > 0`, `viscosity > 0`, both slopes >= 0, all finite |

- **Result:** A `float`: the conductivity in W/(m K).

- **Errors:** An input is invalid (`InvalidInputError`); A value is not finite or the result is not usable (`NoValueError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  critical = {"cp": 10000.0, "cv": 3000.0, "viscosity": 4e-5, "drho_dp": 0.0, "drho_dp_ref": 1e-6}
  out = helm.water_conductivity_enhanced(647.35, 322.0, critical)
  print(f"conductivity={out:.6g}")
  ```

  ```text
  conductivity=0.256242
  ```

- **Method:** IAPWS R15-11 scientific critical enhancement.

### `water_conductivity_enhanced_f32`

- **In plain words:** Finds how well ordinary water conducts heat, with the extra effect near its critical point.

- **Call:** `water_conductivity_enhanced_f32(t: float, rho: float, critical: Mapping[str, float]) -> float`

- **Float32 form:** This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `t` | `float` | K | Temperature. | finite, > 0 K |
  | `rho` | `float` | kg/m³ | Density. | finite, >= 0 kg/m³ |
  | `critical` | `Mapping[str, float]` | mixed | Hashref with `cp`, `cv` (J/(kg K)), `viscosity` (Pa s), `drho_dp` and `drho_dp_ref` (kg/(m³ Pa)). | `cp >= cv > 0`, `viscosity > 0`, both slopes >= 0, all finite |

- **Result:** A `float`: the conductivity in W/(m K).

- **Errors:** An input is invalid (`InvalidInputError`); A value is not finite or the result is not usable (`NoValueError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  critical = {"cp": 10000.0, "cv": 3000.0, "viscosity": 4e-5, "drho_dp": 0.0, "drho_dp_ref": 1e-6}
  out = helm.water_conductivity_enhanced_f32(647.35, 322.0, critical)
  print(f"conductivity={out:.6g}")
  ```

  ```text
  conductivity=0.256242
  ```

- **Method:** IAPWS R15-11 scientific critical enhancement.

### `melting_pressure`

- **In plain words:** Finds the pressure at which ordinary water ice melts at a given temperature.

- **Call:** `melting_pressure(ice: int, t: float) -> float`

- **Float32 form:** `melting_pressure_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ice` | `int` | none | Ice form: 0 for Ih, 1 for III, 2 for V, 3 for VI, 4 for VII. | an integer from 0 to 4 |
  | `t` | `float` | K | Temperature. | finite, inside the range that `melting_range` gives for the ice form |

- **Result:** A `float`: the melting pressure in Pa.

- **Errors:** An input is invalid (`InvalidInputError`); A value is not finite or the result is not usable (`NoValueError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.melting_pressure(0, 260.0)
  print(f"pressure={out:.6g}")
  ```

  ```text
  pressure=1.38268e+08
  ```

- **Method:** IAPWS R14-08(2011) melting-pressure equations.

### `melting_pressure_f32`

- **In plain words:** Finds the pressure at which ordinary water ice melts at a given temperature.

- **Call:** `melting_pressure_f32(ice: int, t: float) -> float`

- **Float32 form:** This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ice` | `int` | none | Ice form: 0 for Ih, 1 for III, 2 for V, 3 for VI, 4 for VII. | an integer from 0 to 4 |
  | `t` | `float` | K | Temperature. | finite, inside the range that `melting_range` gives for the ice form |

- **Result:** A `float`: the melting pressure in Pa.

- **Errors:** An input is invalid (`InvalidInputError`); A value is not finite or the result is not usable (`NoValueError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.melting_pressure_f32(0, 260.0)
  print(f"pressure={out:.6g}")
  ```

  ```text
  pressure=1.38268e+08
  ```

- **Method:** IAPWS R14-08(2011) melting-pressure equations.

### `melting_range`

- **In plain words:** Gives the lowest and highest temperature for which the melting curve of an ice form is valid.

- **Call:** `melting_range(ice: int) -> object`

- **Float32 form:** `melting_range_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ice` | `int` | none | Ice form: 0 for Ih, 1 for III, 2 for V, 3 for VI, 4 for VII. | an integer from 0 to 4 |

- **Result:** An object with the fields `lo` and `hi`: the lowest and highest temperature in K.

- **Errors:** An input is invalid (`InvalidInputError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.

- **Example:**

  ```python
  out = helm.melting_range(0)
  print(f"lo={out.lo:.6g} hi={out.hi:.6g}")
  ```

  ```text
  lo=251.165 hi=273.16
  ```

- **Method:** Temperature limits from IAPWS R14-08(2011), Section 3.

### `melting_range_f32`

- **In plain words:** Gives the lowest and highest temperature for which the melting curve of an ice form is valid.

- **Call:** `melting_range_f32(ice: int) -> object`

- **Float32 form:** This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ice` | `int` | none | Ice form: 0 for Ih, 1 for III, 2 for V, 3 for VI, 4 for VII. | an integer from 0 to 4 |

- **Result:** An object with the fields `lo` and `hi`: the lowest and highest temperature in K.

- **Errors:** An input is invalid (`InvalidInputError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.

- **Example:**

  ```python
  out = helm.melting_range_f32(0)
  print(f"lo={out.lo:.6g} hi={out.hi:.6g}")
  ```

  ```text
  lo=251.165 hi=273.16
  ```

- **Method:** Temperature limits from IAPWS R14-08(2011), Section 3.

### `sublimation_pressure`

- **In plain words:** Finds the pressure at which ordinary water ice Ih turns directly to vapor at a given temperature.

- **Call:** `sublimation_pressure(t: float) -> float`

- **Float32 form:** `sublimation_pressure_f32` takes the same arguments and calculates in 32-bit floats.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `t` | `float` | K | Temperature. | finite, from 50 K to 273.16 K |

- **Result:** A `float`: the sublimation pressure in Pa.

- **Errors:** An input is invalid (`InvalidInputError`); A value is not finite or the result is not usable (`NoValueError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.sublimation_pressure(250.0)
  print(f"pressure={out:.6g}")
  ```

  ```text
  pressure=76.0127
  ```

- **Method:** IAPWS R14-08(2011) Eq. 6.

### `sublimation_pressure_f32`

- **In plain words:** Finds the pressure at which ordinary water ice Ih turns directly to vapor at a given temperature.

- **Call:** `sublimation_pressure_f32(t: float) -> float`

- **Float32 form:** This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `t` | `float` | K | Temperature. | finite, from 50 K to 273.16 K |

- **Result:** A `float`: the sublimation pressure in Pa.

- **Errors:** An input is invalid (`InvalidInputError`); A value is not finite or the result is not usable (`NoValueError`).
  - `InvalidInputError` (also a `ValueError`): Change the input that `error.name` names so that it meets the limits above.
  - `NoValueError` (also an `ArithmeticError`): Use inputs where the model gives a finite result, for example a different temperature or density.

- **Example:**

  ```python
  out = helm.sublimation_pressure_f32(250.0)
  print(f"pressure={out:.6g}")
  ```

  ```text
  pressure=76.0125
  ```

- **Method:** IAPWS R14-08(2011) Eq. 6.

## Errors

An error raises a subclass of `HelmholtzError` (a subclass of `Exception`):

| Class | Also a | Meaning |
| --- | --- | --- |
| `InvalidInputError` | `ValueError` | An argument breaks a limit. |
| `NoValueError` | `ArithmeticError` | The model has no finite result for this input. |
| `NoConvergenceError` | `ArithmeticError` | A solver did not find a result. |
| `NullPointerError` | `ValueError` | A required value is missing (a fault of the C layer). |
| `PanicError` | `ArithmeticError` | The library stopped on an internal fault. |
| `UnknownError` | none | The library gave an error kind that this package does not know. |

Each exception has the attributes `status`, `kind`, `kind_name`, `position`, `name` and `reason`.
`position` is the zero-based place of the wrong argument, or `None`. `name` is the field that is wrong.
Some exceptions also have `expected`, `found`, `index`, `expected_value` and `found_value`.
If the compiled library is missing, `import pyrmathhelmholtz` raises `LibraryNotFoundError` (an `OSError`).

```python
import pyrmathhelmholtz as helm

terms = [{"n": 0.5, "d": 1, "t": 1.0, "l": 0, "gamma": 0.0}]
try:
    helm.power_terms(terms, -1.0, 1.2)
except helm.InvalidInputError as error:
    print("status:", error.status)
    print("kind:", error.kind, error.kind_name)
    print("position:", error.position)
    print("name:", error.name)
    print("reason:", error.reason)
except helm.HelmholtzError as error:
    print("other error:", error.kind_name)
```

```text
status: 769
kind: 1 invalid_input
position: 2
name: delta
reason: must be finite and at least 0
```

## Number types

The same function name chooses a form from its scalar real arguments. Python `float`
arguments use the original 64-bit calculation. Integers and `fractions.Fraction` inputs
use the C ratio form when all scalar real arguments are exact. If a float is beside an
exact input, the call uses 64-bit floats after checking every integer component.
An integer component that a float cannot hold exactly, including `2**53 + 1`, raises
`ValueError` or `OverflowError`. C ratio components must also fit signed 64-bit integers.
A fraction with denominator zero raises `ZeroDivisionError` when constructed.
Boolean real inputs raise `TypeError`.

```python
print(f"float: {helm.sublimation_pressure(260.0):.3f}")
print(f"integer: {helm.sublimation_pressure(260):.3f}")
from fractions import Fraction

print(f"ratio: {helm.sublimation_pressure(Fraction(260, 1)):.3f}")
print(f"f32: {helm.sublimation_pressure_f32(260.0):.3f}")
```

```text
float: 195.802
integer: 195.802
ratio: 195.802
f32: 195.801
```

When every scalar real argument is `numpy.float32`, the same name selects the 32-bit
calculation. For example, after `import numpy as np`,
`helm.sublimation_pressure(np.float32(260))` returns `195.80105590820312`.
The package never imports NumPy; it recognizes it only after the caller imports it.
The existing `_f32` names remain available and refuse finite scalar values above the
32-bit range with `OverflowError`.

The current index has rounded ratio results only: results remain Python floats or frozen
dataclasses of floats, including when inputs are fractions. It has no exact-result form;
an exact-result form would return `fractions.Fraction`. Counts and phases remain integers.
Model mappings, coefficient lists and composition arrays retain their existing layouts;
ratio dispatch changes only scalar real inputs, and the C library allocates no storage.

The indexed `ancillary_liquid_density_batch` and `surface_tension_batch` functions have no
Python forms: the binding has no caller-owned batch output buffer; call the scalar function
for each input. The indexed `gerg_terms` has no standalone Python form because the C binding
carries these terms through `departure` and its pair records. Composition-based `reducing_gerg`,
`reducing_lj`, `mixture_alpha`, `mixture_alpha_departure` and `departure` keep their existing
plain and `_f32` forms: the index has no ratio or integer layout for composition arrays.
Uncertainty operations retain their existing measured forms and covariance layout.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/validation-report.json) lists what was compared.
It covers 53 functions. For each function and number type, it gives the number of rows, the expected errors and the largest error.
Each row compares the library with a 60-digit calculation (the mpmath library) or with numpy and scipy in 64-bit floats.
Each largest error is a multiple of the rounding step of the number type, scaled by the size of the value, and stays inside its bound.
It came from `nonanalytic_terms` in 64-bit floats. The largest 32-bit error was 31.44, from `state`.
All rows use made-up model coefficients. They show no accuracy for a real substance.
The [install guide](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/python-install.md) gives more detail.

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
import pyrmathhelmholtz as helm


class Measured:  # your own class with nominal and std_dev
    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev

    def __add__(self, other):
        other = other if isinstance(other, Measured) else Measured(other, 0.0)
        return Measured(self.nominal + other.nominal, self.std_dev + other.std_dev)

    __radd__ = __add__

    def __sub__(self, other):
        return Measured(self.nominal - getattr(other, "nominal", other), self.std_dev)

    def __mul__(self, other):
        return Measured(self.nominal * other, self.std_dev * abs(other))

    __rmul__ = __mul__


terms = [
    {"n": -4.0, "t": 1.5},
    {"n": 1.25, "t": 2.5},
    {"n": 0.75, "t": 1.75},
]  # synthetic terms, not a real fluid
t = Measured(200.0, 0.5)

p = helm.ancillary_pressure(terms, 250.0, 2.0e6, 200.0)  # plain
q = helm.ancillary_pressure(terms, 250.0, 2.0e6, t)  # uncertain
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

## Numbers with an uncertainty

To give a measured number a standard deviation, read the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/guide/numbers-with-an-uncertainty.md). It shows the plain call and the uncertain call side by side. The plain call does not change.

## Release notes

### 0.1.2 — Python 2026-12-14

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### 0.1.1 — Python 2026-12-11

- You can install `pyrmathhelmholtz` from PyPI. It is the first release of the Python package.
- It offers every function of this page in 64-bit and 32-bit floats.
- Each result has the same bits as the result of the Rust core.

### 0.1.0 — Rust only, 2026-12-08

- The Rust crate gave these calculations first. The Python package has them since 0.1.1.
- Calculate pressure, energy, entropy, heat capacities and sound speed from temperature and density.
- Find liquid or vapor density from pressure and temperature, and the stable state with `flash_pt`.
- Find boiling pressure at a given temperature, and boiling temperature at a given pressure.
- Estimate boiling pressure and densities from your own fitted data.
- Calculate low-density gas corrections and the Boyle temperature.
- Supply your own fluid model. The package includes no data for real substances.

Read the [full change log](https://github.com/ricemath/ricemath-helmholtz/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-helmholtz/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
