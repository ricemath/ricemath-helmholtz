# @ricemath/helmholtz, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/pyth <<cut 1645 chars by kit>>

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
const fluid = [400, 5000, 8.314462661743164, 0.05, 404.4533, 5036424.5, 5178.604, 30000, -3, 4.5, 2.5, 0, 2, 1.2, 1.8, 0.6, 4.7, 8, 0, 0, 0.35, 1, 0.25, 0, 0, -1.73, 1, 1.5, 0, 0, 0.48, 2, 1.0, 0, 0, -0.0993, 3, 0, 0, 0, 0.001, 8, 0, 0, 0,  <<cut 60 chars by kit>>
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
| [`saturationT`](#saturationt), [`criticalPoint`](#criticalpoint), [`saturationTFromAncillary`](#saturationtfromancillary), [`saturationTFromSpinodal`](#saturationtfromspinodal), [`saturationP`](#saturationp), [`saturationPFromAncillary`]( <<cut 140 chars by kit>>
| [`ancillaryPressure`](#ancillarypressure), [`ancillaryLiquidDensity`](#ancillaryliquiddensity), [`ancillaryVaporDensity`](#ancillaryvapordensity), [`ancillaryTemperature`](#ancillarytemperature), [`ancillaryPressureDt`](#ancillarypressure <<cut 174 chars by kit>>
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

Not in this language: `Ideal::check`, `Residual::check`, `Fluid::check`, `Derivs::zero`, `Derivs::plus`, `Derivs::to_array`, `State::to_array`, `StateDerived::to_array`, `Float::from_f64`, `Float::to_f64`, `Float::from_u32`, `Float::abs`, ` <<cut 397 chars by kit>>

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

- **Errors:** The function throws `HelmholtzError`. An input breaks its stated rules (``invalid_input``), or a value or derivative is not finite (``no_value``). For `invalid_input`, correct the input that the error names, so that it follows <<cut 175 chars by kit>>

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

- **Errors:** The function throws `HelmholtzError`. An input breaks its stated rules (``invalid_input``), or a value or derivative is not finite (``no_value``). Non-analytic terms also fail where their internal critical factor is zero, incl <<cut 279 chars by kit>>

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

- **Errors:** The function throws `HelmholtzError`. An input breaks its stated rules (``invalid_input``), or a value or derivative is not finite (``no_value``). For `invalid_input`, correct the input that the error names, so that it follows <<cut 175 chars by kit>>

- **Example:**

```js
show(m.f64.powerTerms(0.5, 1, [0.35, 1, 0.25, 0, 0, -0.04, 2, 2, 1, 1]));
```

```text
{"a":0.16893469,"a_d":0.33180408,"a_t":0.031619387,"a_dd":-0.0060653066,"a_dt":0.05110816,"a_tt":-0.044943113}
```

- **Method:** Evaluates each term and its expanded 
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 80992 bytes)
