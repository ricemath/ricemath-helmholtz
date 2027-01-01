# @ricemath/helmholtz, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-helmholtz/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-helmholtz/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-helmholtz/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-helmholtz/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-helmholtz/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-helmholtz/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-helmholtz/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-helmholtz/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-helmholtz/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-helmholtz/blob/main/vb/README.md)

This library helps you work out how a liquid or gas behaves.
You supply a model, which is a set of numbers and rules for one substance.
The library includes no data for real substances.
Engineers and scientists can use it to plan or check heating and cooling equipment.
For example, you can find the pressure in a closed tank when you know its temperature and how much gas it holds per unit of space.
You can also find when a liquid will boil.
Use a model whose range covers your conditions.

The package calculates thermodynamic properties of one pure substance from multiparameter Helmholtz equations of state.
It runs in Node and in web browsers, as a WebAssembly module with a small JavaScript wrapper.
It has TypeScript type declarations.

## Install

```sh
npm install @ricemath/helmholtz
```

- Supported versions: Node 22 or later, and any current web browser that runs WebAssembly.
- Supported platforms: any platform where Node 22 or a browser runs. The package has no native code.
- The package is an ES module only. Use `import`, not `require`.
- The import line is `import { load, HelmholtzError } from '@ricemath/helmholtz';`.

## Quick start

This program runs in Node. It loads the module and finds the pressure and the heat capacity of a gas.
The coefficients are made up, so the numbers describe no real fluid.

```js
import { load } from '@ricemath/helmholtz';

const m = await load();
// Made-up coefficients, not a real fluid.
const fluid = [400, 5000, 8.314462661743164, 0.05, 404.4533, 5036424.5, 5178.604, 30000, -3, 4.5, 2.5, 0, 2, 1.2, 1.8, 0.6, 4.7, 8, 0, 0, 0.35, 1, 0.25, 0, 0, -1.73, 1, 1.5, 0, 0, 0.48, 2, 1.0, 0, 0, -0.0993, 3, 0, 0, 0, 0.001, 8, 0, 0, 0, -0.04, 2, 2, 1, 1, 0.015, 3, 3, 2, 1, -0.002, 1, 4, 3, 1.3];
const point = m.f64.state(fluid, 202.22665405273438, 0.5178604125976562);
console.log(`p=${point.p.toPrecision(8)} Pa, cp=${point.cp.toPrecision(8)} J/(mol K)`);
```

```text
p=870.33426 Pa, cp=32.965131 J/(mol K)
```

This program shows an error. A bad input throws `HelmholtzError`.

```js
import { load, HelmholtzError } from '@ricemath/helmholtz';

const m = await load();
try {
  m.f64.powerTerms(-1, 1, []);
} catch (error) {
  if (!(error instanceof HelmholtzError)) throw error;
  console.log(error.status, error.code, error.input);
  console.log(error.reason);
}
```

```text
257 invalid_input delta
must be finite and at least 0
```

In a browser, call `load()` with no argument. It finds `helmholtz.wasm` in the same folder as `helmholtz.js`.
When a bundler moves the file, fetch the bytes yourself. Then pass the bytes to `load(bytes)`.
You can also pass a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/helmholtz';

const bytes = await (await fetch(wasmUrl)).arrayBuffer(); // wasmUrl: where your bundler put helmholtz.wasm
const m = await load(bytes);
```

## Functions

The `load()` call returns `f64` and `f32` objects with the same functions.
The `f64` object computes in 64-bit floats. The `f32` object rounds inside the module.
Each function takes numbers and flat number lists (`Slots`) in the slot order of the next part.
Use one instance for each thread. Call it one call at a time.

| Function | What it does |
|---|---|
| [`alpha0`](#alpha0), [`alphar`](#alphar) | Ideal-gas and residual Helmholtz terms with their derivatives. |
| [`powerTerms`](#powerterms), [`gaussTerms`](#gaussterms), [`nonanalyticTerms`](#nonanalyticterms), [`sinhCoshTerms`](#sinhcoshterms), [`doubleExpTerms`](#doubleexpterms) | Single term families with derivatives. |
| [`state`](#state), [`stateDerived`](#statederived) | Properties at a given temperature and density. |
| [`densityPt`](#densitypt), [`flashPt`](#flashpt), [`flashPh`](#flashph), [`flashPs`](#flashps), [`flashTq`](#flashtq), [`flashPq`](#flashpq), [`flashTrho`](#flashtrho) | Density and flash calculations. |
| [`saturationT`](#saturationt), [`criticalPoint`](#criticalpoint), [`saturationTFromAncillary`](#saturationtfromancillary), [`saturationTFromSpinodal`](#saturationtfromspinodal), [`saturationP`](#saturationp), [`saturationPFromAncillary`](#saturationpfromancillary), [`saturationSlopes`](#saturationslopes), [`vaporization`](#vaporization) | Saturation states and their slopes. |
| [`ancillaryPressure`](#ancillarypressure), [`ancillaryLiquidDensity`](#ancillaryliquiddensity), [`ancillaryVaporDensity`](#ancillaryvapordensity), [`ancillaryTemperature`](#ancillarytemperature), [`ancillaryPressureDt`](#ancillarypressuredt), [`ancillaryLiquidDensityDt`](#ancillaryliquiddensitydt), [`ancillaryVaporDensityDt`](#ancillaryvapordensitydt) | Ancillary equations and their temperature derivatives. |
| [`virialB`](#virialb), [`virialC`](#virialc), [`virialBDt`](#virialbdt), [`boyleTemperature`](#boyletemperature) | Virial coefficients and the Boyle temperature. |
| [`surfaceTension`](#surfacetension), [`surfaceTensionDt`](#surfacetensiondt) | Surface tension and its slope. |
| [`spinodalDensities`](#spinodaldensities) | Spinodal densities at a temperature. |
| [`jouleThomsonZeroDensity`](#joulethomsonzerodensity), [`jouleThomsonInversionZeroDensity`](#joulethomsoninversionzerodensity) | Joule-Thomson values in the zero-density limit. |
| `call(name, args)` | Raw call by function name. It returns a list of numbers. See Technical notes. |

### Slot layouts

Each argument of type `Slots` is one flat list of numbers. Each record uses the slot order below.
A term list that has no terms is `[]`. The fluid record also holds its own counts.

| Record | Slot order |
|---|---|
| `Ancillary` | `n, t` |
| `IdealPower` | `n, t` |
| `Planck` | `v, theta` (also used for sinh and cosh terms) |
| `Power` | `n, d, t, l, gamma` |
| `Gauss` | `n, d, t, eta, beta, gamma, epsilon` |
| `Nonanalytic` | `n, a, b, beta, big_a, big_b, big_c, big_d` |
| `DoubleExp` | `n, d, t, ld, gd, lt, gt` |
| `Ideal` | `a1, a2, c, power_count, planck_count`, then the power records, then the Planck records |
| `Residual` | `power_count, gauss_count, nonanalytic_count`, then the Power, Gauss and Nonanalytic records |
| `Fluid` | `t_red, rho_red, r, molar_mass, t_crit, p_crit, rho_crit, rho_max`, then Ideal, then Residual |

A phase code is 0 for liquid, 1 for vapor and 2 for stable (the phase with the least Gibbs energy).
`flashPt` gives phase 0 (liquid), 1 (vapor) or 2 (supercritical).
Result objects use the Rust field names. `Derivs` holds `a, a_d, a_t, a_dd, a_dt, a_tt`.
`flashTrho` returns `{ tag: 0, state }` for one phase, or `{ tag: 1, quality, flash }` for two phases.
`quality` is `NaN` for a single phase. JSON shows `NaN` as `null`.

Every example below follows this set-up code. The made-up coefficients describe no real fluid.
The `show` function prints a result as JSON with 8 significant digits.

```js
import { load, HelmholtzError } from '@ricemath/helmholtz';

const m = await load();
// Made-up coefficients, not a real fluid.
const ideal = [-3, 4.5, 2.5, 0, 2, 1.2, 1.8, 0.6, 4.7];
const residual = [8, 0, 0, 0.35, 1, 0.25, 0, 0, -1.73, 1, 1.5, 0, 0, 0.48, 2, 1.0, 0, 0, -0.0993, 3, 0, 0, 0, 0.001, 8, 0, 0, 0, -0.04, 2, 2, 1, 1, 0.015, 3, 3, 2, 1, -0.002, 1, 4, 3, 1.3];
const fluid = [400, 5000, 8.314462661743164, 0.05, 404.4533, 5036424.5, 5178.604, 30000, ...ideal, ...residual];
const pressureTerms = [-7, 1, -1.5, 1.5];
const liquidTerms = [1.8, 0.35];
const vaporTerms = [-2.5, 0.4];
const show = (value) => console.log(JSON.stringify(value, (key, x) =>
  (typeof x === 'number' ? Number(x.toPrecision(8)) : x)));
```

Not in this language: `Ideal::check`, `Residual::check`, `Fluid::check`, `Derivs::zero`, `Derivs::plus`, `Derivs::to_array`, `State::to_array`, `StateDerived::to_array`, `Float::from_f64`, `Float::to_f64`, `Float::from_u32`, `Float::abs`, `Float::sqrt`, `Float::exp`, `Float::exp_m1`, `Float::ln`, `Float::ln_1p`, `Float::powf`, `Float::powi`, `Float::mul_add`, `Float::is_finite`, `ancillary_liquid_density_batch`, `surface_tension_batch`, `batch_kernel`, `critical_point`, `saturation_t_from_ancillary`, `saturation_t_from_spinodal`, `gerg_terms`, `reducing_gerg`, `reducing_lj`, `mixture_alpha`, `departure`, `mixture_alpha_departure`

The batch functions are in the Rust library only.

### `alpha0`

- **In plain words:** Finds the ideal-gas part of a substance model and how it changes. Use it when you need to combine energy contributions yourself.

- **Call:** `m.f64.alpha0(ideal, delta, tau)` returns `Derivs`. Use `m.f32.alpha0` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ideal` | Slots (flat list of numbers) | none | Ideal-gas coefficients | coefficients with the shared ideal rules |
| `delta` | number | none | Reduced density | finite reduced density > 0, without units |
| `tau` | number | none | Reduced inverse temperature | finite reduced inverse temperature > 0, without units |

- **Result:** `Derivs`. A `Derivs` with reduced energy and its five plain partial derivatives, all without units.

- **Errors:** The function throws `HelmholtzError`. An input breaks its stated rules (``invalid_input``), or a value or derivative is not finite (``no_value``). For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.alpha0(ideal, 1, 1));
```

```text
{"a":1.2777,"a_d":1,"a_t":7.4536367,"a_dd":-1,"a_dt":0,"a_tt":-3.5452036}
```

- **Method:** Adds the logarithm, power and Planck-Einstein contributions with forms that preserve precision for small values.

### `alphar`

- **In plain words:** Finds the energy change caused by interactions between molecules. Use it with the ideal-gas part to build the full model.

- **Call:** `m.f64.alphar(res, delta, tau)` returns `Derivs`. Use `m.f32.alphar` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `res` | Slots (flat list of numbers) | none | Residual coefficients | coefficients with the shared residual rules |
| `delta` | number | none | Reduced density | finite reduced density >= 0, without units |
| `tau` | number | none | Reduced inverse temperature | finite reduced inverse temperature > 0, without units |

- **Result:** `Derivs`. A `Derivs` with reduced energy and its five plain partial derivatives, all without units.

- **Errors:** The function throws `HelmholtzError`. An input breaks its stated rules (``invalid_input``), or a value or derivative is not finite (``no_value``). Non-analytic terms also fail where their internal critical factor is zero, including `delta = tau = 1`. For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.alphar(residual, 1, 1));
```

```text
{"a":-1.008042,"a_d":-0.7175163,"a_t":-2.042556,"a_dd":0.41305499,"a_dt":-1.554053,"a_tt":-1.365987}
```

- **Method:** Adds the power and Gaussian sums, then adds the non-analytic sum.

### `powerTerms`

- **In plain words:** Finds the contribution of power terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** `m.f64.powerTerms(delta, tau, terms)` returns `Derivs`. Use `m.f32.powerTerms` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `delta` | number | none | Reduced density | finite reduced density >= 0, without units |
| `tau` | number | none | Reduced inverse temperature | finite reduced inverse temperature > 0, without units |
| `terms` | Slots (flat list of numbers) | none | Term list | a list with no units; finite `n, t`, integer `1 <= d <= 64`, integer `0 <= l <= 64`, and finite positive `gamma` if `l > 0` |

- **Result:** `Derivs`. A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

- **Errors:** The function throws `HelmholtzError`. An input breaks its stated rules (``invalid_input``), or a value or derivative is not finite (``no_value``). For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.powerTerms(0.5, 1, [0.35, 1, 0.25, 0, 0, -0.04, 2, 2, 1, 1]));
```

```text
{"a":0.16893469,"a_d":0.33180408,"a_t":0.031619387,"a_dd":-0.0060653066,"a_dt":0.05110816,"a_tt":-0.044943113}
```

- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `gaussTerms`

- **In plain words:** Finds the contribution of bell-shaped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** `m.f64.gaussTerms(delta, tau, terms)` returns `Derivs`. Use `m.f32.gaussTerms` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `delta` | number | none | Reduced density | finite reduced density >= 0, without units |
| `tau` | number | none | Reduced inverse temperature | finite reduced inverse temperature > 0, without units |
| `terms` | Slots (flat list of numbers) | none | Term list | a list with no units; finite fields, integer `1 <= d <= 64`, and `eta, beta >= 0` |

- **Result:** `Derivs`. A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

- **Errors:** The function throws `HelmholtzError`. An input breaks its stated rules (``invalid_input``), or a value or derivative is not finite (``no_value``). For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.gaussTerms(0.5, 1, [0.1, 1, 1, 1, 1, 1, 1]));
```

```text
{"a":0.038940039,"a_d":0.11682012,"a_t":0.038940039,"a_dd":0.11682012,"a_dt":0.11682012,"a_tt":-0.077880078}
```

- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `nonanalyticTerms`

- **In plain words:** Finds the contribution of critical-region terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** `m.f64.nonanalyticTerms(delta, tau, terms)` returns `Derivs`. Use `m.f32.nonanalyticTerms` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `delta` | number | none | Reduced density | finite reduced density >= 0, without units |
| `tau` | number | none | Reduced inverse temperature | finite reduced inverse temperature > 0, without units |
| `terms` | Slots (flat list of numbers) | none | Term list | a list with no units; finite fields, `a >= 1`, `b > 0`, `0 < beta <= 1/2`, and positive `big_a, big_b, big_c, big_d` |

- **Result:** `Derivs`. A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

- **Errors:** The function throws `HelmholtzError`. An input breaks its stated rules (``invalid_input``), or a value or derivative is not finite (``no_value``). A zero internal critical factor, including `delta = tau = 1`, gives ``no_value``. For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.nonanalyticTerms(0.9, 1.1, [0.1, 3.5, 0.875, 0.3, 0.7, 0.3, 10, 275]));
```

```text
{"a":0.000092051525,"a_d":0.00030386898,"a_t":-0.003446686,"a_dd":-0.0013608677,"a_dt":-0.011553032,"a_tt":0.062211891}
```

- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `ancillaryPressure`

- **In plain words:** Estimates boiling pressure from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

- **Call:** `m.f64.ancillaryPressure(t_crit, p_crit, t, terms)` returns `number`. Use `m.f32.ancillaryPressure` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_crit` | number | K | Critical temperature | finite critical temperature > 0 K |
| `p_crit` | number | Pa | Critical pressure | finite critical pressure > 0 Pa |
| `t` | number | K | Temperature | finite temperature with `0 < t <= t_crit`, in K |
| `terms` | Slots (flat list of numbers) | none | Term list | ancillary terms under the shared rules |

- **Result:** `number`. Pressure in Pa. This is a fitted estimate, not a phase-balance solve.

- **Errors:** The function throws `HelmholtzError`. A coefficient or input is invalid (``invalid_input``), or the result is not finite (``no_value``). For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.ancillaryPressure(404.4533, 5036424.5, 300, pressureTerms));
```

```text
337578.11
```

- **Method:** Scales the exponential of a power sum by critical pressure.

### `ancillaryLiquidDensity`

- **In plain words:** Estimates boiling liquid density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

- **Call:** `m.f64.ancillaryLiquidDensity(t_crit, rho_crit, t, terms)` returns `number`. Use `m.f32.ancillaryLiquidDensity` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_crit` | number | K | Critical temperature | finite critical temperature > 0 K |
| `rho_crit` | number | mol/m³ | Critical molar density | finite critical density > 0 mol/m³ |
| `t` | number | K | Temperature | finite temperature with `0 < t <= t_crit`, in K |
| `terms` | Slots (flat list of numbers) | none | Term list | ancillary terms under the shared rules |

- **Result:** `number`. Liquid molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.

- **Errors:** The function throws `HelmholtzError`. A coefficient or input is invalid (``invalid_input``), or the result is not finite (``no_value``). For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.ancillaryLiquidDensity(404.4533, 5178.604, 300, liquidTerms));
```

```text
10982.292
```

- **Method:** Scales one plus a power sum by critical density.

### `ancillaryVaporDensity`

- **In plain words:** Estimates boiling vapor density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

- **Call:** `m.f64.ancillaryVaporDensity(t_crit, rho_crit, t, terms)` returns `number`. Use `m.f32.ancillaryVaporDensity` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_crit` | number | K | Critical temperature | finite critical temperature > 0 K |
| `rho_crit` | number | mol/m³ | Critical molar density | finite critical density > 0 mol/m³ |
| `t` | number | K | Temperature | finite temperature with `0 < t <= t_crit`, in K |
| `terms` | Slots (flat list of numbers) | none | Term list | ancillary terms under the shared rules |

- **Result:** `number`. Vapor molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.

- **Errors:** The function throws `HelmholtzError`. A coefficient or input is invalid (``invalid_input``), or the result is not finite (``no_value``). For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.ancillaryVaporDensity(404.4533, 5178.604, 300, vaporTerms));
```

```text
1209.099
```

- **Method:** Scales the exponential of a power sum by critical density.

### `state`

- **In plain words:** Finds pressure and other properties when you know temperature and density. For example, use it to check the pressure of gas in a closed tank.

- **Call:** `m.f64.state(fluid, t, rho)` returns `State`. Use `m.f32.state` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | Slots (flat list of numbers) | none | The fluid model | a model under the shared fluid rules |
| `t` | number | K | Temperature | finite temperature > 0 K |
| `rho` | number | mol/m³ | Molar density | finite molar density > 0 mol/m³ (no `rho_max` check here) |

- **Result:** `State`. A `State`: `p` in Pa; `z` without units; `u, h, a, g` in J/mol; `s, cv, cp` in J/(mol K); `w` in m/s; `dp_drho` in Pa m³/mol; `dp_dt` in Pa/K; `ln_phi` without units.

- **Errors:** The function throws `HelmholtzError`. A fluid field or input is invalid (``invalid_input``); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (``no_value``). For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.state(fluid, 202.22665405273438, 0.5178604125976562));
```

```text
{"p":870.33426,"z":0.99954139,"u":19379.345,"h":21059.98,"s":109.16849,"a":-2697.4334,"g":-1016.7986,"cv":24.638192,"cp":32.965131,"w":212.01912,"dp_drho":1679.8638,"dp_dt":4.306984,"ln_phi":-0.0004585167}
```

- **Method:** Computes ideal and residual energy derivatives, then applies the thermodynamic property relations.

### `densityPt`

- **In plain words:** Finds how much substance fits in a unit of space at a known pressure and temperature. Choose a liquid, vapor or stable state.

- **Call:** `m.f64.densityPt(fluid, p, t, phase)` returns `number`. Use `m.f32.densityPt` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | Slots (flat list of numbers) | none | The fluid model | a model under the shared fluid rules |
| `p` | number | Pa | Pressure | finite pressure > 0 Pa |
| `t` | number | K | Temperature | finite temperature > 0 K |
| `phase` | number | none | Phase code | Phase code: 0 liquid, 1 vapor, 2 stable |

- **Result:** `number`. Molar density in mol/m³ within `(0, rho_max]`; an unavailable requested branch can fall back to the other.

- **Errors:** The function throws `HelmholtzError`. A fluid field or input is invalid (``invalid_input``), or neither branch finds an acceptable root (``no_value``); energy evaluation errors also pass through. For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.densityPt(fluid, 156325.375, 283.1173095703125, 1));
```

```text
68.789668
```

- **Method:** Uses Newton steps from the ideal-gas density and the density limit, and compares Gibbs energies for the stable choice.

### `flashPt`

- **In plain words:** Finds the stable state when you know pressure and temperature. Use it when you need properties and a liquid or vapor label together.

- **Call:** `m.f64.flashPt(fluid, p, t)` returns `PtFlash`. Use `m.f32.flashPt` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | Slots (flat list of numbers) | none | The fluid model | a model under the shared fluid rules |
| `p` | number | Pa | Pressure | finite pressure > 0 Pa |
| `t` | number | K | Temperature | finite temperature > 0 K |

- **Result:** `PtFlash`. A `PtFlash` with density in mol/m³, a phase label and a `State` with the units above; on the saturation line it selects vapor.

- **Errors:** The function throws `HelmholtzError`. The input, density search or state calculation fails; passes on their ``invalid_input`` and ``no_value`` errors. For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.flashPt(fluid, 260542.28125, 283.1173095703125));
```

```text
{"phase":1,"rho":117.60752,"state":{"p":260542.28,"z":0.94111461,"u":21239.116,"h":23454.469,"s":72.410582,"a":738.42639,"g":2953.7803,"cv":27.509828,"cp":37.725764,"w":238.75057,"dp_drho":2078.302,"dp_dt":1018.4631,"ln_phi":-0.057412024}}
```

- **Method:** Calls the stable density solver and `state`, then labels the phase using the model critical values.

### `saturationT`

- **In plain words:** Finds the pressure at which a liquid boils at a given temperature. It also tells you the liquid and vapor densities at that point.

- **Call:** `m.f64.saturationT(fluid, t, rho_l0, vapor_start)` returns `Saturation`. Use `m.f32.saturationT` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | Slots (flat list of numbers) | none | The fluid model | a model under the shared fluid rules |
| `t` | number | K | Temperature | finite temperature with `0 < t < fluid.t_crit`, in K |
| `rho_l0` | number | mol/m³ | Starting liquid density | finite liquid start density > 0 mol/m³ |
| `vapor_start` | number | mol/m³ | Starting vapor density | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence |

- **Result:** `Saturation`. A `Saturation` with `p` in Pa, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.

- **Errors:** The function throws `HelmholtzError`. A field or input is invalid (``invalid_input``); a required value is not finite (``no_value``); or the solver fails to converge to distinct phases (``no_convergence``). For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. For `no_convergence`, give better starting values or limits that enclose the solution. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.saturationT(fluid, 202.22665405273438, 10859.751953125, 12.384559631347656));
```

```text
{"p":22852.171,"rho_l":10343.276,"rho_v":13.758591,"iterations":7}
```

- **Method:** Uses Newton steps on liquid and vapor densities to match pressure and Gibbs energy.

### `criticalPoint`

- **In plain words:** Finds the critical point, where liquid and vapor become the same. Use it to find or check the critical values of your model.

- **Call:** `m.f64.criticalPoint(fluid, t0, rho0)` returns `CriticalPoint`. Use `m.f32.criticalPoint` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | Slots (flat list of numbers) | none | The fluid model | a model under the shared fluid rules |
| `t0` | number | K | Start temperature | finite and > 0 |
| `rho0` | number | mol/m³ | Start density | finite, > 0 and at most `rho_max` |

- **Result:** `CriticalPoint`. The critical temperature `t` in K, density `rho` in mol/m³, pressure `p` in Pa and the step count.

- **Errors:** The function throws `HelmholtzError`. An input or fit term is invalid (``invalid_input``), a required value is not finite or has no solution range (``no_value``), or a solve does not converge (``no_convergence``). The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.criticalPoint(fluid, 400, 5000));
```

```text
{"t":404.45328,"rho":5178.6039,"p":5036423.8,"iterations":7}
```

- **Method:** Uses Newton steps until the first and second density slopes of the pressure are zero.

### `saturationTFromAncillary`

- **In plain words:** Finds the liquid and vapor that coexist at a temperature, with starts from your fitted curves. Use it when you have density fits.

- **Call:** `m.f64.saturationTFromAncillary(fluid, t, liquid, vapor)` returns `Saturation`. Use `m.f32.saturationTFromAncillary` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | Slots (flat list of numbers) | none | The fluid model | a model under the shared fluid rules |
| `t` | number | K | Temperature | finite, `0 < t < fluid.t_crit` |
| `liquid` | Slots (flat list of numbers) | mol/m³ | Liquid density fit terms | pairs `n, t` under the ancillary rules |
| `vapor` | Slots (flat list of numbers) | mol/m³ | Vapor density fit terms | pairs `n, t` under the ancillary rules |

- **Result:** `Saturation`. Saturation pressure `p` in Pa, densities `rho_l, rho_v` in mol/m³ and the step count.

- **Errors:** The function throws `HelmholtzError`. An input or fit term is invalid (``invalid_input``), a required value is not finite or has no solution range (``no_value``), or a solve does not converge (``no_convergence``). The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.saturationTFromAncillary(fluid, 242.67198181152344, [1.2, 0.35], [-6, 0.4]));
```

```text
{"p":150249.89,"rho_l":9708.2251,"rho_v":78.47931,"iterations":5}
```

- **Method:** Evaluates both density fits, then runs the saturation solve at the temperature.

### `saturationTFromSpinodal`

- **In plain words:** Finds the liquid and vapor that coexist at a temperature without any start from you. Use it when you have no fitted curves.

- **Call:** `m.f64.saturationTFromSpinodal(fluid, t)` returns `Saturation`. Use `m.f32.saturationTFromSpinodal` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | Slots (flat list of numbers) | none | The fluid model | a model under the shared fluid rules |
| `t` | number | K | Temperature | finite, `0 < t < fluid.t_crit` |

- **Result:** `Saturation`. Saturation pressure `p` in Pa, densities `rho_l, rho_v` in mol/m³ and the step count.

- **Errors:** The function throws `HelmholtzError`. An input or fit term is invalid (``invalid_input``), a required value is not finite or has no solution range (``no_value``), or a solve does not converge (``no_convergence``). The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.saturationTFromSpinodal(fluid, 242.67198181152344));
```

```text
{"p":150249.89,"rho_l":9708.2251,"rho_v":78.47931,"iterations":3}
```

- **Method:** Bisects the pressure between the stability limits until both phases have equal Gibbs energy, then polishes the result.

### `saturationP`

- **In plain words:** Finds the boiling temperature at a given pressure. Use it when the system pressure is fixed.

- **Call:** `m.f64.saturationP(fluid, p, t0, rho_l0, vapor_start)` returns `SaturationP`. Use `m.f32.saturationP` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | Slots (flat list of numbers) | none | The fluid model | a model under the shared fluid rules |
| `p` | number | Pa | Pressure | finite pressure with `0 < p < fluid.p_crit`, in Pa |
| `t0` | number | K | Starting temperature | finite start temperature with `0 < t0 < fluid.t_crit`, in K |
| `rho_l0` | number | mol/m³ | Starting liquid density | finite liquid start density > 0 mol/m³ |
| `vapor_start` | number | mol/m³ | Starting vapor density | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence |

- **Result:** `SaturationP`. A `SaturationP` with `t` in K, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.

- **Errors:** The function throws `HelmholtzError`. A field or input is invalid (``invalid_input``); a required value is not finite (``no_value``); or the solver fails to converge to distinct phases (``no_convergence``). For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. For `no_convergence`, give better starting values or limits that enclose the solution. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.saturationP(fluid, 22852.1672067771, 202, 10859.751953125, 12.384559631347656));
```

```text
{"t":202.22665,"rho_l":10343.276,"rho_v":13.758589,"iterations":6}
```

- **Method:** Uses Newton steps on temperature and both densities, with step halving to keep valid states.

### `virialB`

- **In plain words:** Finds the first correction to ideal-gas behavior as density rises. Use it for a gas at low density.

- **Call:** `m.f64.virialB(fluid, t)` returns `number`. Use `m.f32.virialB` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | Slots (flat list of numbers) | none | The fluid model | a model under the shared fluid rules |
| `t` | number | K | Temperature | finite temperature > 0 K |

- **Result:** `number`. Second virial coefficient in m³/mol; either sign is allowed.

- **Errors:** The function throws `HelmholtzError`. A fluid field or temperature is invalid (``invalid_input``), or a required value is not finite (``no_value``); energy errors pass through. For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.virialB(fluid, 200));
```

```text
-0.00090179129
```

- **Method:** Evaluates the first residual density derivative at zero density and divides by the reference density.

### `virialC`

- **In plain words:** Finds the next correction to ideal-gas behavior at low density. Use it when the first correction alone is not enough.

- **Call:** `m.f64.virialC(fluid, t)` returns `number`. Use `m.f32.virialC` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | Slots (flat list of numbers) | none | The fluid model | a model under the shared fluid rules |
| `t` | number | K | Temperature | finite temperature > 0 K |

- **Result:** `number`. Third virial coefficient in m⁶/mol²; either sign is allowed.

- **Errors:** The function throws `HelmholtzError`. A fluid field or temperature is invalid (``invalid_input``), or a required value is not finite (``no_value``); energy errors pass through. For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.virialC(fluid, 200));
```

```text
6.4e-8
```

- **Method:** Evaluates the second residual density derivative at zero density and divides by the squared reference density.

### `boyleTemperature`

- **In plain words:** Finds a temperature where the first low-density correction to ideal-gas behavior is zero. Use it to locate a Boyle temperature within your chosen limits.

- **Call:** `m.f64.boyleTemperature(fluid, t_lo, t_hi)` returns `number`. Use `m.f32.boyleTemperature` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | Slots (flat list of numbers) | none | The fluid model | a model under the shared fluid rules |
| `t_lo` | number | K | Lower temperature limit | finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint |
| `t_hi` | number | K | Upper temperature limit | finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint |

- **Result:** `number`. A root temperature in K within the bracket; the interval can contain more than one root.

- **Errors:** The function throws `HelmholtzError`. A field or endpoint is invalid (``invalid_input``), the endpoint signs agree without a zero, or a required value is not finite (``no_value``). For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.boyleTemperature(fluid, 200, 2000));
```

```text
1436.3454
```

- **Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.

### `surfaceTension`

- **In plain words:** Estimates the force along a liquid surface from your fitted data. Use it when you need the surface tension at a given temperature.

- **Call:** `m.f64.surfaceTension(t_crit, t, terms)` returns `number`. Use `m.f32.surfaceTension` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_crit` | number | K | Critical temperature | finite critical temperature > 0 K |
| `t` | number | K | Temperature | finite temperature with `0 < t <= t_crit`, in K |
| `terms` | Slots (flat list of numbers) | none | Term list | ancillary terms under the shared rules; Here `n` is in N/m |

- **Result:** `number`. Surface tension in N/m; zero at the critical temperature.

- **Errors:** The function throws `HelmholtzError`. A coefficient or input is invalid (``invalid_input``), or the result is not finite (``no_value``). For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.surfaceTension(404.4533, 300, [0.05, 1.2]));
```

```text
0.0098499617
```

- **Method:** Adds powers of the reduced distance below the critical temperature in list order.

### `surfaceTensionDt`

- **In plain words:** Finds how surface tension changes as temperature rises. Use it to find the slope of your surface-tension fit.

- **Call:** `m.f64.surfaceTensionDt(t_crit, t, terms)` returns `number`. Use `m.f32.surfaceTensionDt` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_crit` | number | K | Critical temperature | finite critical temperature > 0 K |
| `t` | number | K | Temperature | finite temperature with `0 < t <= t_crit`, in K |
| `terms` | Slots (flat list of numbers) | none | Term list | ancillary terms under the shared rules; Here `n` is in N/m |

- **Result:** `number`. Surface-tension slope in N/(m K).

- **Errors:** The function throws `HelmholtzError`. A coefficient or input is invalid (``invalid_input``), or the result is not finite (``no_value``). At the critical temperature, an exponent below one can make the slope non-finite. For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.surfaceTensionDt(404.4533, 300, [0.05, 1.2]));
```

```text
-0.00011316018
```

- **Method:** Differentiates the power sum with respect to temperature.

### `ancillaryPressureDt`

- **In plain words:** Finds how a fitted boiling pressure changes with temperature. Use it when you need the slope of your fit.

- **Call:** `m.f64.ancillaryPressureDt(t_crit, p_crit, t, terms)` returns `number`. Use `m.f32.ancillaryPressureDt` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_crit` | number | K | Critical temperature | finite critical temperature > 0 K |
| `p_crit` | number | Pa | Critical pressure | finite critical value > 0 Pa |
| `t` | number | K | Temperature | finite temperature with `0 < t <= t_crit`, in K |
| `terms` | Slots (flat list of numbers) | none | Term list | ancillary terms under the shared rules |

- **Result:** `number`. Temperature slope in Pa/K.

- **Errors:** The function throws `HelmholtzError`. A coefficient or input is invalid (``invalid_input``), or the result is not finite (``no_value``). At the critical temperature, an exponent below one can make the slope non-finite. For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.ancillaryPressureDt(404.4533, 5036424.5, 300, pressureTerms));
```

```text
12204.669
```

- **Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### `ancillaryLiquidDensityDt`

- **In plain words:** Finds how a fitted boiling liquid density changes with temperature. Use it when you need the slope of your fit.

- **Call:** `m.f64.ancillaryLiquidDensityDt(t_crit, rho_crit, t, terms)` returns `number`. Use `m.f32.ancillaryLiquidDensityDt` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_crit` | number | K | Critical temperature | finite critical temperature > 0 K |
| `rho_crit` | number | mol/m³ | Critical molar density | finite critical value > 0 mol/m³ |
| `t` | number | K | Temperature | finite temperature with `0 < t <= t_crit`, in K |
| `terms` | Slots (flat list of numbers) | none | Term list | ancillary terms under the shared rules |

- **Result:** `number`. Temperature slope in mol/(m³ K).

- **Errors:** The function throws `HelmholtzError`. A coefficient or input is invalid (``invalid_input``), or the result is not finite (``no_value``). At the critical temperature, an exponent below one can make the slope non-finite. For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.ancillaryLiquidDensityDt(404.4533, 5178.604, 300, liquidTerms));
```

```text
-19.446879
```

- **Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### `ancillaryVaporDensityDt`

- **In plain words:** Finds how a fitted boiling vapor density changes with temperature. Use it when you need the slope of your fit.

- **Call:** `m.f64.ancillaryVaporDensityDt(t_crit, rho_crit, t, terms)` returns `number`. Use `m.f32.ancillaryVaporDensityDt` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_crit` | number | K | Critical temperature | finite critical temperature > 0 K |
| `rho_crit` | number | mol/m³ | Critical molar density | finite critical value > 0 mol/m³ |
| `t` | number | K | Temperature | finite temperature with `0 < t <= t_crit`, in K |
| `terms` | Slots (flat list of numbers) | none | Term list | ancillary terms under the shared rules |

- **Result:** `number`. Temperature slope in mol/(m³ K).

- **Errors:** The function throws `HelmholtzError`. A coefficient or input is invalid (``invalid_input``), or the result is not finite (``no_value``). At the critical temperature, an exponent below one can make the slope non-finite. For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.ancillaryVaporDensityDt(404.4533, 5178.604, 300, vaporTerms));
```

```text
6.735366
```

- **Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### `sinhCoshTerms`

- **In plain words:** Finds extra ideal-gas energy terms used by some substance models. Add the result to the usual ideal-gas part when your model calls for these terms.

- **Call:** `m.f64.sinhCoshTerms(tau, sinh, cosh)` returns `Derivs`. Use `m.f32.sinhCoshTerms` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | number | none | Reduced inverse temperature | finite reduced inverse temperature > 0, without units |
| `sinh` | Slots (flat list of numbers) | none | Sinh terms | lists of coefficients without units, each with finite `v` and finite positive `theta` |
| `cosh` | Slots (flat list of numbers) | none | Cosh terms | lists of coefficients without units, each with finite `v` and finite positive `theta` |

- **Result:** `Derivs`. A `Derivs` with reduced energy and its five plain partial derivatives, all without units. Density derivatives are zero; empty lists give zeros.

- **Errors:** The function throws `HelmholtzError`. An input breaks its stated rules (``invalid_input``), or a value or derivative is not finite (``no_value``). For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.sinhCoshTerms(1.2, [1.1, 2.5], [0.7, 3]));
```

```text
{"a":0.4994887,"a_d":0,"a_t":0.66680034,"a_dd":0,"a_dt":0,"a_tt":-0.087290779}
```

- **Method:** Adds hyperbolic sine terms, then negative hyperbolic cosine terms, using decaying exponentials to avoid overflow.

### `doubleExpTerms`

- **In plain words:** Finds the contribution of density- and temperature-damped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** `m.f64.doubleExpTerms(delta, tau, terms)` returns `Derivs`. Use `m.f32.doubleExpTerms` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `delta` | number | none | Reduced density | finite reduced density >= 0, without units |
| `tau` | number | none | Reduced inverse temperature | finite reduced inverse temperature > 0, without units |
| `terms` | Slots (flat list of numbers) | none | Term list | a list with no units; finite `n, t`, integers `d, ld` from 1 to 64, positive integer `lt` up to the `u32` limit, and finite positive `gd, gt` |

- **Result:** `Derivs`. A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

- **Errors:** The function throws `HelmholtzError`. An input breaks its stated rules (``invalid_input``), or a value or derivative is not finite (``no_value``). For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.doubleExpTerms(0.5, 1, [0.1, 1, 1, 1, 1, 1, 1]));
```

```text
{"a":0.011156508,"a_d":0.011156508,"a_t":0,"a_dd":-0.033469524,"a_dt":0,"a_tt":-0.011156508}
```

- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `spinodalDensities`

- **In plain words:** Finds the density limits of the region where a uniform fluid loses mechanical stability. Use it to study liquid and vapor separation.

- **Call:** `m.f64.spinodalDensities(fluid, t)` returns `SpinodalDensities`. Use `m.f32.spinodalDensities` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | Slots (flat list of numbers) | none | The fluid model | a model under the shared fluid rules |
| `t` | number | K | Temperature | finite temperature > 0 K |

- **Result:** `SpinodalDensities`. Two densities in mol/m³, least then greatest; searches from `rho_max` times 2 to the power -40 up to `rho_max`.

- **Errors:** The function throws `HelmholtzError`. A fluid field or temperature is invalid (``invalid_input``), no pressure-slope root is bracketed (``no_value``), or the search does not converge (``no_convergence``); energy errors pass through. For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. For `no_convergence`, give better starting values or limits that enclose the solution. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.spinodalDensities(fluid, 300));
```

```text
{"low":1364.5081,"high":7164.2241}
```

- **Method:** Scans density on a logarithmic grid, then bisects zeros of the pressure slope.

### `ancillaryTemperature`

- **In plain words:** Finds a boiling temperature from a fitted pressure curve. Use it to get a starting temperature for a more detailed solve.

- **Call:** `m.f64.ancillaryTemperature(t_crit, p_crit, t_min, p, terms)` returns `number`. Use `m.f32.ancillaryTemperature` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_crit` | number | K | Critical temperature | finite critical temperature > 0 K |
| `p_crit` | number | Pa | Critical pressure | finite critical pressure > 0 Pa |
| `t_min` | number | K | Lowest temperature of the fit | finite lower bracket temperature with `0 < t_min < t_crit`, in K |
| `p` | number | Pa | Pressure | finite target pressure with `0 < p < p_crit`, in Pa. The pressure fit must increase across the interval |
| `terms` | Slots (flat list of numbers) | none | Term list | ancillary terms under the shared rules |

- **Result:** `number`. Estimated temperature in K within `[t_min, t_crit]`.

- **Errors:** The function throws `HelmholtzError`. An input or fit term is invalid (``invalid_input``), target pressure is below the fitted lower endpoint or an evaluation is non-finite (``no_value``), or 200 steps do not converge (``no_convergence``). For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. For `no_convergence`, give better starting values or limits that enclose the solution. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.ancillaryTemperature(404.4533, 5036424.5, 150, 1000000, pressureTerms));
```

```text
333.71786
```

- **Method:** Bisects temperature using the logarithm of fitted pressure divided by target pressure.

### `saturationPFromAncillary`

- **In plain words:** Finds a boiling state at a known pressure with fitted curves to supply the starting values. Use it when you do not have starting densities.

- **Call:** `m.f64.saturationPFromAncillary(fluid, t_min, p, pressure, liquid, vapor)` returns `SaturationP`. Use `m.f32.saturationPFromAncillary` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | Slots (flat list of numbers) | none | The fluid model | a model under the shared fluid rules |
| `t_min` | number | K | Lowest temperature of the fit | finite lower bracket temperature with `0 < t_min < fluid.t_crit`, in K |
| `p` | number | Pa | Pressure | finite target pressure with `0 < p < fluid.p_crit`, in Pa. The pressure fit must increase and cover the target; density fits must give ordered positive starts |
| `pressure` | Slots (flat list of numbers) | none | Pressure terms | ancillary term lists for pressure, liquid density and vapor density under the shared rules |
| `liquid` | Slots (flat list of numbers) | none | Liquid terms | ancillary term lists for pressure, liquid density and vapor density under the shared rules |
| `vapor` | Slots (flat list of numbers) | none | Vapor terms | ancillary term lists for pressure, liquid density and vapor density under the shared rules |

- **Result:** `SaturationP`. A `SaturationP` with temperature in K, both densities in mol/m³ and an iteration count.

- **Errors:** The function throws `HelmholtzError`. Fit inversion, either density fit, the fluid check or saturation solving fails; propagates ``invalid_input``, ``no_value`` and ``no_convergence``. For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. For `no_convergence`, give better starting values or limits that enclose the solution. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.saturationPFromAncillary(fluid, 150, 100000, pressureTerms, liquidTerms, vaporTerms));
```

```text
{"t":232.2228,"rho_l":9867.5034,"rho_v":53.827057,"iterations":8}
```

- **Method:** Inverts the pressure fit, evaluates both density fits, then calls `saturation_p` with these starts.

### `stateDerived`

- **In plain words:** Finds how a substance responds to changes in temperature and pressure. Use it to study expansion, compression or cooling during a pressure drop.

- **Call:** `m.f64.stateDerived(fluid, t, rho)` returns `StateDerived`. Use `m.f32.stateDerived` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | Slots (flat list of numbers) | none | The fluid model | a model under the shared fluid rules |
| `t` | number | K | Temperature | finite temperature > 0 K |
| `rho` | number | mol/m³ | Molar density | finite molar density > 0 mol/m³ (no `rho_max` check here) |

- **Result:** `StateDerived`. A `StateDerived`: `kappa_t, kappa_s` in 1/Pa; `alpha_p` in 1/K; `mu_jt` in K/Pa; `gamma, kappa_isentropic` without units.

- **Errors:** The function throws `HelmholtzError`. A fluid field or input is invalid (``invalid_input``); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (``no_value``). A non-finite derived property also gives ``no_value``. For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.stateDerived(fluid, 202.22665405273438, 0.5178604125976562));
```

```text
{"kappa_t":0.0011495112,"alpha_p":0.0049509265,"mu_jt":0.000070838137,"kappa_s":0.00085914654,"gamma":1.3379688,"kappa_isentropic":1.3373549}
```

- **Method:** Calls `state`, then calculates the six response properties from its values.

### `vaporization`

- **In plain words:** Finds the heat needed to turn liquid into vapor at its boiling point. It also finds how boiling pressure changes with temperature.

- **Call:** `m.f64.vaporization(fluid, t, rho_l0, rho_v0)` returns `Vaporization`. Use `m.f32.vaporization` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | Slots (flat list of numbers) | none | The fluid model | a model under the shared fluid rules |
| `t` | number | K | Temperature | finite temperature with `0 < t < fluid.t_crit`, in K |
| `rho_l0` | number | mol/m³ | Starting liquid density | finite liquid start density > 0 mol/m³ |
| `rho_v0` | number | mol/m³ | Starting vapor density | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence |

- **Result:** `Vaporization`. A `Vaporization` with saturation values, `dh` in J/mol, `ds` in J/(mol K), and `dp_dt` in Pa/K.

- **Errors:** The function throws `HelmholtzError`. A field or input is invalid (``invalid_input``); a required value is not finite (``no_value``); or the solver fails to converge to distinct phases (``no_convergence``). Errors from either endpoint state also pass through. For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. For `no_convergence`, give better starting values or limits that enclose the solution. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.vaporization(fluid, 202.22665405273438, 10859.751953125, 12.384559631347656));
```

```text
{"sat":{"p":22852.171,"rho_l":10343.276,"rho_v":13.758591,"iterations":7},"dh":19754.716,"ds":97.686013,"dp_dt":1345.8121}
```

- **Method:** Solves saturation, evaluates both states, and uses the energy difference and volume difference for the pressure slope.

### `saturationSlopes`

- **In plain words:** Finds how liquid and vapor properties change as the boiling temperature changes. Use it to follow a substance along its boiling curve.

- **Call:** `m.f64.saturationSlopes(fluid, t, liquid0, vapor0)` returns `SaturationSlopes`. Use `m.f32.saturationSlopes` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | Slots (flat list of numbers) | none | The fluid model | a model under the shared fluid rules |
| `t` | number | K | Temperature | finite temperature with `0 < t < fluid.t_crit`, in K |
| `liquid0` | number | mol/m³ | Starting liquid density | finite starts with `0 < vapor0 < liquid0`, in mol/m³; close enough for convergence |
| `vapor0` | number | mol/m³ | Starting vapor density | finite starts with `0 < vapor0 < liquid0`, in mol/m³; close enough for convergence |

- **Result:** `SaturationSlopes`. A `SaturationSlopes` with vaporization values, `drho_l_dt, drho_v_dt` in mol/(m³ K), `dh_l_dt, dh_v_dt, c_sat_l, c_sat_v` in J/(mol K).

- **Errors:** The function throws `HelmholtzError`. A field or input is invalid (``invalid_input``); a required value is not finite (``no_value``); or the solver fails to converge to distinct phases (``no_convergence``). Endpoint state failures and non-finite slopes give ``no_value``. For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. For `no_convergence`, give better starting values or limits that enclose the solution. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.saturationSlopes(fluid, 202.22665405273438, 10859.751953125, 12.384559631347656));
```

```text
{"vap":{"sat":{"p":22852.171,"rho_l":10343.276,"rho_v":13.758591,"iterations":7},"dh":19754.716,"ds":97.686013,"dp_dt":1345.8121},"drho_l_dt":-16.511103,"drho_v_dt":0.75009998,"dh_l_dt":107.18677,"dh_v_dt":30.16673,"c_sat_l":107.05665,"c_sat_v":-67.649398}
```

- **Method:** Uses vaporization and state derivatives to calculate rates along the saturation curve.

### `flashPh`

- **In plain words:** Finds temperature and density from pressure and enthalpy. It can also find how much vapor is present when liquid and vapor coexist.

- **Call:** `m.f64.flashPh(fluid, p, h, t_lo, t_hi)` returns `PxFlash`. Use `m.f32.flashPh` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | Slots (flat list of numbers) | none | The fluid model | a model under the shared fluid rules |
| `p` | number | Pa | Pressure | finite pressure > 0 Pa |
| `h` | number | J/mol | Molar enthalpy | finite molar enthalpy in J/mol, either sign |
| `t_lo` | number | K | Lower temperature limit | finite bracket temperatures in K with `0 < t_lo < t_hi` |
| `t_hi` | number | K | Upper temperature limit | finite bracket temperatures in K with `0 < t_lo < t_hi` |

- **Result:** `PxFlash`. A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase.

- **Errors:** The function throws `HelmholtzError`. An input is invalid (``invalid_input``), the bracket does not contain an acceptable target (``no_value``), or a called state or solver fails; exhausted iterations give ``no_convergence``. For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. For `no_convergence`, give better starting values or limits that enclose the solution. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.flashPh(fluid, 870.334256345211, 21059.9803454158, 150, 400));
```

```text
{"t":202.22665,"rho":0.51786041,"quality":null}
```

- **Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

### `flashPs`

- **In plain words:** Finds temperature and density from pressure and entropy. It can also find how much vapor is present when liquid and vapor coexist.

- **Call:** `m.f64.flashPs(fluid, p, s, t_lo, t_hi)` returns `PxFlash`. Use `m.f32.flashPs` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | Slots (flat list of numbers) | none | The fluid model | a model under the shared fluid rules |
| `p` | number | Pa | Pressure | finite pressure > 0 Pa |
| `s` | number | J/(mol K) | Molar entropy | finite molar entropy in J/(mol K), either sign |
| `t_lo` | number | K | Lower temperature limit | finite bracket temperatures in K with `0 < t_lo < t_hi` |
| `t_hi` | number | K | Upper temperature limit | finite bracket temperatures in K with `0 < t_lo < t_hi` |

- **Result:** `PxFlash`. A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase.

- **Errors:** The function throws `HelmholtzError`. An input is invalid (``invalid_input``), the bracket does not contain an acceptable target (``no_value``), or a called state or solver fails; exhausted iterations give ``no_convergence``. For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. For `no_convergence`, give better starting values or limits that enclose the solution. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.flashPs(fluid, 870.334256345211, 109.168492436946, 150, 400));
```

```text
{"t":202.22666,"rho":0.51786041,"quality":null}
```

- **Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

### `flashTq`

- **In plain words:** Finds the properties of a boiling mixture when you know its temperature and vapor amount. Use it for a specified liquid and vapor share.

- **Call:** `m.f64.flashTq(fluid, t, quality, rho_l0, vapor_start)` returns `QualityFlash`. Use `m.f32.flashTq` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | Slots (flat list of numbers) | none | The fluid model | a model under the shared fluid rules |
| `t` | number | K | Temperature | finite temperature with `0 < t < fluid.t_crit`, in K |
| `quality` | number | none | Vapor fraction | finite vapor mole fraction from 0 to 1, without units |
| `rho_l0` | number | mol/m³ | Starting liquid density | finite liquid start density > 0 mol/m³ |
| `vapor_start` | number | mol/m³ | Starting vapor density | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence |

- **Result:** `QualityFlash`. A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).

- **Errors:** The function throws `HelmholtzError`. A field or input is invalid (``invalid_input``); a required value is not finite (``no_value``); or the solver fails to converge to distinct phases (``no_convergence``). Endpoint state errors also pass through. For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. For `no_convergence`, give better starting values or limits that enclose the solution. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.flashTq(fluid, 202.22665405273438, 0.5, 10859.751953125, 12.384559631347656));
```

```text
{"t":202.22665,"p":22852.171,"rho_l":10343.276,"rho_v":13.758591,"rho":27.480628,"u":10299.134,"h":11130.708,"s":32.994567}
```

- **Method:** Solves saturation at temperature, then combines the two states by their mole fractions.

### `flashPq`

- **In plain words:** Finds the properties of a boiling mixture when you know its pressure and vapor amount. Use it when the mixture pressure is fixed.

- **Call:** `m.f64.flashPq(fluid, p, quality, t0, rho_l0, vapor_start)` returns `QualityFlash`. Use `m.f32.flashPq` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | Slots (flat list of numbers) | none | The fluid model | a model under the shared fluid rules |
| `p` | number | Pa | Pressure | finite pressure with `0 < p < fluid.p_crit`, in Pa |
| `quality` | number | none | Vapor fraction | finite vapor mole fraction from 0 to 1, without units |
| `t0` | number | K | Starting temperature | finite start temperature with `0 < t0 < fluid.t_crit`, in K |
| `rho_l0` | number | mol/m³ | Starting liquid density | finite liquid start density > 0 mol/m³ |
| `vapor_start` | number | mol/m³ | Starting vapor density | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence |

- **Result:** `QualityFlash`. A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).

- **Errors:** The function throws `HelmholtzError`. A field or input is invalid (``invalid_input``); a required value is not finite (``no_value``); or the solver fails to converge to distinct phases (``no_convergence``). Endpoint state errors also pass through. For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. For `no_convergence`, give better starting values or limits that enclose the solution. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.flashPq(fluid, 22852.1672067771, 0.5, 202, 10859.751953125, 12.384559631347656));
```

```text
{"t":202.22665,"p":22852.167,"rho_l":10343.276,"rho_v":13.758589,"rho":27.480623,"u":10299.134,"h":11130.708,"s":32.994567}
```

- **Method:** Solves saturation at pressure, then combines the two states by their mole fractions.

### `flashTrho`

- **In plain words:** Finds whether a given amount of fluid in a fixed space splits into liquid and vapor. It returns mixture properties when a split occurs.

- **Call:** `m.f64.flashTrho(fluid, t, rho, rho_l0, vapor_start)` returns `DensityFlash`. Use `m.f32.flashTrho` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | Slots (flat list of numbers) | none | The fluid model | a model under the shared fluid rules |
| `t` | number | K | Temperature | finite temperature > 0 K |
| `rho` | number | mol/m³ | Molar density | finite bulk molar density > 0 mol/m³ |
| `rho_l0` | number | mol/m³ | Starting liquid density | finite liquid start density > 0 mol/m³ |
| `vapor_start` | number | mol/m³ | Starting vapor density | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. The start checks apply even at or above the critical temperature |

- **Result:** `DensityFlash`. A `DensityFlash::Single` with a `State`, or `TwoPhase` with a quality strictly between 0 and 1 and a `QualityFlash`; units are those of `state` and `flash_tq`.

- **Errors:** The function throws `HelmholtzError`. A field or input is invalid (``invalid_input``); a required value is not finite (``no_value``); or the solver fails to converge to distinct phases (``no_convergence``). State and quality calculations can also fail. For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. For `no_convergence`, give better starting values or limits that enclose the solution. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.flashTrho(fluid, 202.22665405273438, 5000, 10859.751953125, 12.384559631347656));
```

```text
{"tag":1,"quality":0.001423415,"flash":{"t":202.22665,"p":22852.171,"rho_l":10343.276,"rho_v":13.758591,"rho":5000,"u":1276.8991,"h":1281.4695,"s":-15.709392}}
```

- **Method:** Below the critical temperature, solves saturation and compares the bulk density with its endpoints; otherwise evaluates a uniform state.

### `virialBDt`

- **In plain words:** Finds how the first low-density gas correction changes with temperature. Use it to study temperature effects in a dilute gas.

- **Call:** `m.f64.virialBDt(fluid, t)` returns `number`. Use `m.f32.virialBDt` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | Slots (flat list of numbers) | none | The fluid model | a model under the shared fluid rules |
| `t` | number | K | Temperature | finite temperature > 0 K |

- **Result:** `number`. Temperature derivative of the second virial coefficient in m³/(mol K).

- **Errors:** The function throws `HelmholtzError`. A fluid field or temperature is invalid (``invalid_input``), or a required value is not finite (``no_value``); energy errors pass through. For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.virialBDt(fluid, 200));
```

```text
0.0000073637128
```

- **Method:** Uses the mixed residual derivative at zero density and changes from reduced to physical temperature.

### `jouleThomsonZeroDensity`

- **In plain words:** Finds whether a very dilute gas cools or warms during a pressure drop at fixed enthalpy. Use it for the limit as gas density approaches zero.

- **Call:** `m.f64.jouleThomsonZeroDensity(fluid, t)` returns `number`. Use `m.f32.jouleThomsonZeroDensity` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | Slots (flat list of numbers) | none | The fluid model | a model under the shared fluid rules |
| `t` | number | K | Temperature | finite temperature > 0 K |

- **Result:** `number`. Limiting Joule-Thomson coefficient in K/Pa.

- **Errors:** The function throws `HelmholtzError`. A fluid field or temperature is invalid (``invalid_input``), or a required value is not finite (``no_value``); energy errors pass through. For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.jouleThomsonZeroDensity(fluid, 200));
```

```text
0.000072236825
```

- **Method:** Combines the second virial coefficient and its temperature derivative with the ideal-gas heat capacity.

### `jouleThomsonInversionZeroDensity`

- **In plain words:** Finds where a very dilute gas changes between cooling and warming during a pressure drop. Use it to locate this change within a temperature interval.

- **Call:** `m.f64.jouleThomsonInversionZeroDensity(fluid, t_lo, t_hi)` returns `number`. Use `m.f32.jouleThomsonInversionZeroDensity` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | Slots (flat list of numbers) | none | The fluid model | a model under the shared fluid rules |
| `t_lo` | number | K | Lower temperature limit | finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint |
| `t_hi` | number | K | Upper temperature limit | finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint |

- **Result:** `number`. A root temperature in K within the bracket; the interval can contain more than one root.

- **Errors:** The function throws `HelmholtzError`. A field or endpoint is invalid (``invalid_input``), the endpoint signs agree without a zero, or a required value is not finite (``no_value``). For `invalid_input`, correct the input that the error names, so that it follows the limits in the table. For `no_value`, change the inputs to a state where the model gives a finite value. The members `status`, `code`, `input` and `reason` name the fault.

- **Example:**

```js
show(m.f64.jouleThomsonInversionZeroDensity(fluid, 300, 3000));
```

```text
2500.7752
```

- **Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.

### `reducingGerg`

- **In plain words:** Finds the scaling temperature and density of a mixture with the GERG-2008 rules. Use it before you work out the energy of a mixture.

- **Call:** `m.f64.reducingGerg(x, pure, pairs)` returns `Reducing`. Use `m.f32.reducingGerg` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | Slots | none | Mole fractions | each at least 0; the sum is 1 |
| `pure` | Slots | K, mol/m³ | `t_c, rho_c` of each component | finite, greater than 0 |
| `pairs` | Slots | none | `beta_t, gamma_t, beta_v, gamma_v` of each pair | greater than 0; n (n - 1) / 2 pairs |

- **Result:** `Reducing`. `t_r` in K, `rho_r` in mol/m³, and their composition derivatives `dt_dx` and `drho_dx`.

- **Errors:** The function throws `HelmholtzError`. An input is invalid (``invalid_input``) or a result is not finite (``no_value``). The member `input` names the fault.

- **Example:**

```js
import { load } from '@ricemath/helmholtz';
const m = await load();
const show = v => console.log(JSON.stringify(v, (_, n) => typeof n === 'number' ? Number(n.toPrecision(8)) : n));
const x = [0.25, 0.75];
const pure = [200, 8000, 300, 5000];
show(m.f64.reducingGerg(x, pure, [1.25, 0.875, 0.75, 1.125]));
```

```text
{"t_r":269.33097,"rho_r":5649.6085,"dt_dx":[419.74598,578.30059],"drho_dx":[-9899.3846,-11765.828]}
```

- **Method:** Combines the critical values of the components with the pair parameters. The formulas are written from memory of the literature and are not checked against the papers. The data in the example is made up; the library includes no mixture parameters.

### `reducingLj`

- **In plain words:** Finds the scaling temperature and density of a mixture with the Lemmon-Jacobsen rules. Use it when your pair parameters are of this kind.

- **Call:** `m.f64.reducingLj(x, pure, pairs)` returns `Reducing`. Use `m.f32.reducingLj` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | Slots | none | Mole fractions | each at least 0; the sum is 1 |
| `pure` | Slots | K, mol/m³ | `t_c, rho_c` of each component | finite, greater than 0 |
| `pairs` | Slots | K, m³/mol | `zeta_t, zeta_v` of each pair | finite; n (n - 1) / 2 pairs |

- **Result:** `Reducing`, as for `reducingGerg`.

- **Errors:** The function throws `HelmholtzError`. An input is invalid (``invalid_input``) or a result is not finite (``no_value``). The member `input` names the fault.

- **Example:**

```js
import { load } from '@ricemath/helmholtz';
const m = await load();
const show = v => console.log(JSON.stringify(v, (_, n) => typeof n === 'number' ? Number(n.toPrecision(8)) : n));
const x = [0.25, 0.75];
const pure = [200, 8000, 300, 5000];
show(m.f64.reducingLj(x, pure, [-12.5, 0.000015]));
```

```text
{"t_r":272.65625,"rho_r":5432.9372,"dt_dx":[190.625,296.875],"drho_dx":[-4021.6649,-6014.0493]}
```

- **Method:** Adds a binary term to the linear mixing of the critical temperature and volume. The formulas are written from memory of the literature and are not checked against the papers. The data in the example is made up; the library includes no mixture parameters.

### `mixtureAlpha`

- **In plain words:** Finds the reduced energy of a mixture and its rates of change, without a departure term. Use it when you have an equation for each component.

- **Call:** `m.f64.mixtureAlpha(x, components, t_r, rho_r, delta, tau)` returns `MixtureAlpha`. Use `m.f32.mixtureAlpha` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | Slots | none | Mole fractions | each at least 0; the sum is 1 |
| `components` | list of Slots | none | For each component: `t_c, rho_c`, then the ideal part, then the residual part, as in the fluid model | one entry for each fraction |
| `t_r`, `rho_r` | number | K, mol/m³ | Reducing values, for example from `reducingGerg` | finite, greater than 0 |
| `delta`, `tau` | number | none | Reduced density and inverse reduced temperature | finite, greater than 0 |

- **Result:** `MixtureAlpha`. `ideal` and `residual` hold the value and derivatives; `ideal_dx` and `residual_dx` hold the composition derivatives.

- **Errors:** The function throws `HelmholtzError`. An input is invalid (``invalid_input``) or a result is not finite (``no_value``). The member `input` names the fault.

- **Example:**

```js
import { load } from '@ricemath/helmholtz';
const m = await load();
const show = v => console.log(JSON.stringify(v, (_, n) => typeof n === 'number' ? Number(n.toPrecision(8)) : n));
const component = (t_c, rho_c) => [t_c, rho_c, 1, -2, 2.5, 0, 0, 1, 0, 0, -0.5, 1, 1.25, 0, 0];
const components = [component(200, 8000), component(300, 5000)];
show(m.f64.mixtureAlpha([0.25, 0.75], components, 275, 5500, 0.5, 1.25));
```

```text
{"ideal":{"a":-2.2557014,"a_d":2,"a_t":5.5511151e-17,"a_dd":-4,"a_dt":0,"a_tt":-1.6},"residual":{"a":-0.33042852,"a_d":-0.66085704,"a_t":-0.33042852,"a_dd":0,"a_dt":-0.66085704,"a_tt":-0.066085704},"ideal_dx":[-2.5105923,-0.83740448],"residual_dx":[-0.33042852,-0.33042852]}
```

- **Method:** Sums the pure-component energies and the ideal mixing term. The data in the example is made up; the library includes no mixture parameters.

### `departure`

- **In plain words:** Finds the extra energy that comes from the way pairs of components interact in a mixture. Use it when your mixture model has departure terms.

- **Call:** `m.f64.departure(x, pairs, delta, tau)` returns `Departure`. Use `m.f32.departure` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | Slots | none | Mole fractions | each at least 0; the sum is 1 |
| `pairs` | list of Slots | none | For each pair: `f`, the number of power terms, the number of GERG terms, the power terms (`n, d, t, l, gamma`), the GERG terms (`n, d, t, eta, epsilon, beta, gamma`) | n (n - 1) / 2 entries, in the order (0,1), (0,2), (1,2) |
| `delta`, `tau` | number | none | Reduced density and inverse reduced temperature | finite, greater than 0 |

- **Result:** `Departure`. The value `a`, the derivatives `a_d, a_t, a_dd, a_dt, a_tt` and the composition derivatives `dx`.

- **Errors:** The function throws `HelmholtzError`. An input is invalid (``invalid_input``) or a result is not finite (``no_value``). The member `input` names the fault.

- **Example:**

```js
import { load } from '@ricemath/helmholtz';
const m = await load();
const show = v => console.log(JSON.stringify(v, (_, n) => typeof n === 'number' ? Number(n.toPrecision(8)) : n));
const pairs = [[0.75, 1, 0, -0.5, 1, 1.25, 0, 0]];
show(m.f64.departure([0.25, 0.75], pairs, 0.5, 1.25));
```

```text
{"a":-0.046466511,"a_d":-0.092933021,"a_t":-0.046466511,"a_dd":0,"a_dt":-0.092933021,"a_tt":-0.0092933021,"dx":[-0.18586604,-0.061955347]}
```

- **Method:** Sums `x_i x_j f` times the pair terms. The formulas are written from memory of the literature and are not checked against the papers. The data in the example is made up; the library includes no mixture parameters.

### `mixtureAlphaDeparture`

- **In plain words:** Finds the reduced energy of a mixture and its rates of change, with a departure term. Use it when your mixture model has departure terms.

- **Call:** `m.f64.mixtureAlphaDeparture(x, components, t_r, rho_r, pairs, delta, tau)` returns `MixtureAlpha`. Use `m.f32.mixtureAlphaDeparture` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | Slots | none | Mole fractions | each at least 0; the sum is 1 |
| `components` | list of Slots | none | For each component: `t_c, rho_c`, then the ideal part, then the residual part, as in the fluid model | one entry for each fraction |
| `t_r`, `rho_r` | number | K, mol/m³ | Reducing values, for example from `reducingGerg` | finite, greater than 0 |
| `pairs` | list of Slots | none | For each pair: `f`, the number of power terms, the number of GERG terms, the power terms (`n, d, t, l, gamma`), the GERG terms (`n, d, t, eta, epsilon, beta, gamma`) | n (n - 1) / 2 entries, in the order (0,1), (0,2), (1,2) |
| `delta`, `tau` | number | none | Reduced density and inverse reduced temperature | finite, greater than 0 |

- **Result:** `MixtureAlpha`, as for `mixtureAlpha`, with the departure term in `residual`.

- **Errors:** The function throws `HelmholtzError`. An input is invalid (``invalid_input``) or a result is not finite (``no_value``). The member `input` names the fault.

- **Example:**

```js
import { load } from '@ricemath/helmholtz';
const m = await load();
const show = v => console.log(JSON.stringify(v, (_, n) => typeof n === 'number' ? Number(n.toPrecision(8)) : n));
const component = (t_c, rho_c) => [t_c, rho_c, 1, -2, 2.5, 0, 0, 1, 0, 0, -0.5, 1, 1.25, 0, 0];
const components = [component(200, 8000), component(300, 5000)];
const pairs = [[0.75, 1, 0, -0.5, 1, 1.25, 0, 0]];
show(m.f64.mixtureAlphaDeparture([0.25, 0.75], components, 275, 5500, pairs, 0.5, 1.25));
```

```text
{"ideal":{"a":-2.2557014,"a_d":2,"a_t":5.5511151e-17,"a_dd":-4,"a_dt":0,"a_tt":-1.6},"residual":{"a":-0.37689503,"a_d":-0.75379006,"a_t":-0.37689503,"a_dd":0,"a_dt":-0.75379006,"a_tt":-0.075379006},"ideal_dx":[-2.5105923,-0.83740448],"residual_dx":[-0.51629456,-0.39238387]}
```

- **Method:** Adds the result of `departure` to the result of `mixtureAlpha`. The data in the example is made up; the library includes no mixture parameters.

### `waterViscosity`

- **In plain words:** Finds the dynamic viscosity of ordinary water from its temperature and density. Use it for liquid water or steam when you know both.

- **Call:** `m.f64.waterViscosity(t, rho)` returns a number. Use `m.f32.waterViscosity` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | number | K | Temperature | finite, greater than 0 |
| `rho` | number | kg/m³ | Mass density | finite, at least 0 |

- **Result:** A number: viscosity in Pa·s, without the critical enhancement.

- **Errors:** The function throws `HelmholtzError`. An input is invalid (``invalid_input``) or the result is not finite (``no_value``). The member `input` names the fault; correct that input so that it follows the limits in the table.

- **Example:**

```js
import { load } from '@ricemath/helmholtz';
const m = await load();
console.log(m.f64.waterViscosity(298.15, 998));
```

```text
0.0008897351001498009
```

- **Method:** The IAPWS correlation for the viscosity of ordinary water in mass units. The module holds no data of other fluids.

### `waterViscosityEnhanced`

- **In plain words:** Finds the viscosity of ordinary water with the critical enhancement. Use it near the critical point of water.

- **Call:** `m.f64.waterViscosityEnhanced(t, rho, drho_dp, drho_dp_ref)` returns a number. Use `m.f32.waterViscosityEnhanced` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | number | K | Temperature | finite, greater than 0 |
| `rho` | number | kg/m³ | Mass density | finite, at least 0 |
| `drho_dp` | number | kg/(m³·Pa) | Density slope with pressure at `t` and `rho`, from your water model | finite, at least 0 |
| `drho_dp_ref` | number | kg/(m³·Pa) | The same slope at the reference temperature | finite, at least 0 |

- **Result:** A number: viscosity in Pa·s, including the enhancement.

- **Errors:** The function throws `HelmholtzError`. An input is invalid (``invalid_input``) or the result is not finite (``no_value``). The member `input` names the fault.

- **Example:**

```js
import { load } from '@ricemath/helmholtz';
const m = await load();
console.log(m.f64.waterViscosityEnhanced(647.35, 322, 0.001, 0.00001));
```

```text
0.00004049618825737727
```

- **Method:** The viscosity of `waterViscosity` times the critical factor of the IAPWS correlation.

### `waterConductivity`

- **In plain words:** Finds the thermal conductivity of ordinary water from its temperature and density.

- **Call:** `m.f64.waterConductivity(t, rho)` returns a number. Use `m.f32.waterConductivity` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | number | K | Temperature | finite, greater than 0 |
| `rho` | number | kg/m³ | Mass density | finite, at least 0 |

- **Result:** A number: conductivity in W/(m·K), without the critical enhancement.

- **Errors:** The function throws `HelmholtzError`. An input is invalid (``invalid_input``) or the result is not finite (``no_value``). The member `input` names the fault.

- **Example:**

```js
import { load } from '@ricemath/helmholtz';
const m = await load();
console.log(m.f64.waterConductivity(298.15, 998));
```

```text
0.6077128675880679
```

- **Method:** The IAPWS correlation for the thermal conductivity of ordinary water in mass units.

### `waterConductivityEnhanced`

- **In plain words:** Finds the conductivity of ordinary water with the critical enhancement. You give the extra values from your own water model.

- **Call:** `m.f64.waterConductivityEnhanced(t, rho, cp, cv, viscosity, drho_dp, drho_dp_ref)` returns a number. Use `m.f32.waterConductivityEnhanced` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | number | K | Temperature | finite, greater than 0 |
| `rho` | number | kg/m³ | Mass density | finite, at least 0 |
| `cp` | number | J/(kg·K) | Isobaric heat capacity | finite, greater than 0 |
| `cv` | number | J/(kg·K) | Isochoric heat capacity | finite, greater than 0, not above `cp` |
| `viscosity` | number | Pa·s | Viscosity | finite, greater than 0 |
| `drho_dp`, `drho_dp_ref` | number | kg/(m³·Pa) | Density slope with pressure, and the same slope at the reference temperature | finite, at least 0 |

- **Result:** A number: conductivity in W/(m·K), including the enhancement.

- **Errors:** The function throws `HelmholtzError`. An input is invalid (``invalid_input``, `cv` above `cp` included) or the result is not finite (``no_value``). The member `input` names the fault.

- **Example:**

```js
import { load } from '@ricemath/helmholtz';
const m = await load();
console.log(m.f64.waterConductivityEnhanced(298.15, 998, 4200, 4000, 0.001, 0.000001, 0.000001));
```

```text
0.6077128675880679
```

- **Method:** The base conductivity plus the critical term of the IAPWS correlation. The example is far from the critical point, so the term is very small.

### `meltingPressure`

- **In plain words:** Finds the melting pressure of an ice form of ordinary water at a temperature.

- **Call:** `m.f64.meltingPressure(ice, t)` returns a number. Use `m.f32.meltingPressure` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ice` | number | none | Ice form: 0 Ih, 1 III, 2 V, 3 VI, 4 VII | one of these whole numbers |
| `t` | number | K | Temperature | inside the range that `meltingRange(ice)` gives |

- **Result:** A number: pressure in Pa.

- **Errors:** The function throws `HelmholtzError`. `ice` is not one of 0 to 4, or `t` is outside the range of the ice form (``invalid_input``). The member `input` names the fault.

- **Example:**

```js
import { load } from '@ricemath/helmholtz';
const m = await load();
console.log(m.f64.meltingPressure(0, 260));
```

```text
138268113.0022179
```

- **Method:** The melting-curve equations of IAPWS R14-08(2011).

### `meltingRange`

- **In plain words:** Gives the lowest and highest temperature for which the melting curve of an ice form is valid.

- **Call:** `m.f64.meltingRange(ice)` returns `MeltingRange`. Use `m.f32.meltingRange` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ice` | number | none | Ice form: 0 Ih, 1 III, 2 V, 3 VI, 4 VII | one of these whole numbers |

- **Result:** `MeltingRange`: `lo` and `hi`, temperatures in K, ends included.

- **Errors:** The function throws `HelmholtzError` (``invalid_input``, member `input` is `ice`) when `ice` is not one of 0 to 4.

- **Example:**

```js
import { load } from '@ricemath/helmholtz';
const m = await load();
console.log(JSON.stringify(m.f64.meltingRange(0)));
```

```text
{"lo":251.165,"hi":273.16}
```

- **Method:** The limits of Section 3 of IAPWS R14-08(2011).

### `sublimationPressure`

- **In plain words:** Finds the sublimation pressure of ordinary water ice at a temperature.

- **Call:** `m.f64.sublimationPressure(t)` returns a number. Use `m.f32.sublimationPressure` for single precision. It takes the same arguments, rounds them to 32 bits and computes in 32 bits.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | number | K | Temperature | inside the fixed sublimation interval of the correlation |

- **Result:** A number: pressure in Pa.

- **Errors:** The function throws `HelmholtzError` (``invalid_input``, member `input` is `t`) when `t` is outside the interval.

- **Example:**

```js
import { load } from '@ricemath/helmholtz';
const m = await load();
console.log(m.f64.sublimationPressure(250));
```

```text
76.01266951024644
```

- **Method:** The sublimation equation of IAPWS R14-08(2011).

## Errors

A numerical failure throws `HelmholtzError`. It has these members:

- `status`: the full status number. Compare `status & 255` with the kind.
- `code`: the name of the kind.
- `input`: the name of the input field that failed.
- `reason`: a short explanation.

| `code` | Kind | When it is thrown |
|---|---|---|
| `invalid_input` | 1 | An input is not finite, or it is outside its limits, or a term list is too long. |
| `no_value` | 2 | The model gives no finite value or no acceptable state. |
| `no_convergence` | 3 | A solver does not reach its stop rule. |
| `unknown_error` | 6 | The module has an error kind that the wrapper does not know. |
| `bad_call` | 100 | The function name is unknown, a list is malformed, or a list has more than 16,777,216 values. |

A panic in the module is a `WebAssembly.RuntimeError`, not a `HelmholtzError`.
The frozen `STATUS` object holds the kind numbers: `OK`, `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR` and `BAD_CALL`.

## Number types

Plain calls use JavaScript numbers. The `f64` object computes in 64-bit floats.
The `f32` object computes in 32-bit floats and widens the results to JavaScript numbers.
You can also add `F32`, `Ratio`, or `I64` to a function name on either object:

- `F32` takes numbers, rounds them and their slots with `Math.fround`, and calls the single precision module.
  Its numeric results are single precision values. A finite input above that range throws `HelmholtzError`.
- `Ratio` takes a `bigint` or `{ num, den }` with bigint parts for each real scalar input.
  You can mix the two in one call. These functions return numbers or their usual result records.
  No function in the current registry has an exact ratio result.
- `I64` takes a `bigint` for each real scalar input. It gives the same result type as the plain call.

Each bigint part must fit in a signed 64-bit integer. A zero denominator is an error.
An integer that cannot be represented exactly as a JavaScript number, such as `9007199254740993n`,
is an error. A noninteger ratio is rounded once to the nearest number, with ties to even.
The `f32` object then converts that number to its working precision.
Enum inputs such as the ice form or phase remain ordinary numbers.

```js
import { load } from '@ricemath/helmholtz';
const m = await load();
console.log(m.f64.ancillaryLiquidDensityF32(2, 3, 1, []));
console.log(m.f64.ancillaryLiquidDensityRatio(2n, { num: 3n, den: 2n }, 1n, []));
console.log(m.f64.ancillaryLiquidDensityI64(2n, 3n, 1n, []));
```

```text
3
1.5
3
```

Lists and model records keep their existing `Slots` layout of numbers for all forms.
The binding carries those inputs as floating point slots; it has no bigint coefficient or nested ratio layout.
The library needs no new coefficient storage for these forms.
`reducingGerg`, `reducingLj`, `mixtureAlpha`, `departure` and `mixtureAlphaDeparture` have `F32` only:
the registry has no ratio or integer form for their nested models and derivative output buffers.
`meltingRange` has `F32` only because its input is an enum, with no real parameter.

These registry functions have no matching slot call in this binding, so none of their numeric forms are exposed:
`ancillary_liquid_density_batch`, `surface_tension_batch` (caller-owned batch result buffers),
`gerg_terms` (no standalone term-list call in this ABI), `check_correlation` and `propagate`
(covariance matrices and measured result buffers).
`batch_kernel` and `force_scalar_kernel` are dispatch controls with no real-number form.

Units: temperature in K, pressure in Pa, molar density in mol/m³, molar energy in J/mol.
The TypeScript type `Slots` is `ReadonlyArray<number> | Float64Array | Float32Array`.
Result objects are frozen. They stay valid after later calls.

## Accuracy

The package computes every number inside the WebAssembly module. The module calls the Rust core directly.
The repository gate replays tables of results from the Rust core through the module, in both number sizes.
It compares every result bit, including NaN values, and the error status and field.
The largest difference found is zero. The results have the same bits as the Rust results.
All measurements use made-up coefficients. They show no accuracy for a real fluid.

## Measured inputs

Use this section when the temperature comes from a measurement with a known standard deviation.
The plain calls do not change. Plain numbers give the same result, type and errors as before.
Eight calls take a record `{ value, stdDev }` in place of the temperature `t`: `ancillaryPressure`,
`ancillaryLiquidDensity`, `ancillaryVaporDensity`, their `Dt` forms, `surfaceTension` and `surfaceTensionDt`.
Six water calls take the record in place of `t` too: `waterViscosity`, `waterViscosityEnhanced`, `waterConductivity`,
`waterConductivityEnhanced`, `meltingPressure` and `sublimationPressure`. Their other arguments (for example `rho` and the ice form) stay plain numbers.
The constants, such as `t_crit`, and the term list stay plain numbers.

```js
const terms = [-4.0, 1.5, 1.25, 2.5, 0.75, 1.75]; // synthetic terms, not a real fluid
const plain = m.f64.ancillaryPressure(250, 2e6, 200, terms);                          // a number
const measured = m.f64.ancillaryPressure(250, 2e6, { value: 200, stdDev: 0.5 }, terms);
// measured.value equals plain (same bits); measured.stdDev is the deviation of the pressure
// measured.gradient is [dp/dt]; measured.warnings lists near_limit entries
```

The call treats the inputs as independent and adds their variances: `stdDev² = gradient[0]² × 0.5²`.
An input with `stdDev: 0` is exact. A negative, infinite or NaN `stdDev` throws a `HelmholtzError`
with code `bad_std_dev`. An object with correlations, such as a RiceMath Uncertain object, throws with
code `correlation_lost`, because a plain record cannot keep the correlations.

Two results that share a cause are not independent. Use the gradient to add the correlation yourself.
For two temperatures with correlation `rho`, the variance of the difference of the two pressures is
`g1² s1² + g2² s2² - 2 rho g1 g2 s1 s2`:

```js
const a = m.f64.ancillaryPressure(250, 2e6, { value: 200, stdDev: 0.5 }, terms);
const b = m.f64.ancillaryPressure(250, 2e6, { value: 210, stdDev: 0.5 }, terms);
const rho = 0.8;
const variance = (a.gradient[0] * 0.5) ** 2 + (b.gradient[0] * 0.5) ** 2
  - 2 * rho * a.gradient[0] * b.gradient[0] * 0.5 * 0.5;
```

A two-deviation interval of `t` that leaves the range of the function still returns the result.
The result holds `warnings: [{ kind: 'near_limit', input: 't' }]` and `console.warn` prints the same text.
A slope that is infinite at `t = t_crit` with `stdDev > 0` throws `HelmholtzError` with code `unavailable`.

To give a measured number a standard deviation, read the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/guide/numbers-with-an-uncertainty.md). It shows the plain call and the uncertain call side by side. The plain call does not change.

## Release notes

### 0.1.1 (JavaScript, 2026-12-12)

- You can install `@ricemath/helmholtz` from npm. The WebAssembly module works in Node and in web browsers.
- The package has `f64` and `f32` objects with the same functions.
- The package contains no fluid data. You supply the coefficients.

Version 0.1.1 is the first JavaScript release.
See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-helmholtz/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-helmholtz/issues).

## Technical notes

- Every number comes from the packaged `helmholtz.wasm` file. The JavaScript wrapper computes nothing.
- `call(name, args)` makes a raw call by the snake-case module function name, for example `power_terms`. It takes a flat list and returns a frozen list of numbers. An unknown name throws status 100 and calls no export.
- The wrapper finds the function numbers from the names in the module. It does not store them.
- The wrapper rebuilds its memory views after each call. Results are copies.
- Loading does no input or output and gives the module no imports.
- The result of `load()` has the members `version`, `exports`, `functionNames`, `f64` and `f32`.
- The details of the module interface, the function numbers and the proof of equal bits are in the [WebAssembly guide](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/wasm.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
