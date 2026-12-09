# @ricemath/helmholtz

This package calculates pure-fluid thermodynamic properties from multiparameter Helmholtz equations of state.
Every number comes from the packaged `helmholtz.wasm` file. The JavaScript wrapper computes nothing.
The package ships no real-fluid data. The caller supplies the coefficients.

## Install

```sh
npm install @ricemath/helmholtz
```

Use Node 22 or later. The package is an ES module only.

## Example (Node)

```js
import { load, HelmholtzError } from '@ricemath/helmholtz';

const m = await load();
// Synthetic ideal-gas term coefficients, not a real-fluid model.
const ideal = [0, 0, 2.5, 0, 0];
console.log(m.f64.alpha0(ideal, 1, 1).a); // 0
console.log(m.f64.powerTerms(0.5, 1, [1, 1, 0, 0, 0]).a); // 0.5
try {
  m.f64.powerTerms(-1, 1, []);
} catch (error) {
  if (error instanceof HelmholtzError) console.log(error.code, error.reason); // invalid_input must be finite and at least 0
}
```

## Example (browser)

Call `load()` with no argument. It finds `helmholtz.wasm` in the same folder as `helmholtz.js`.
When a bundler moves the file, fetch the bytes yourself. Then pass the bytes to `load(bytes)`.
You can also pass a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/helmholtz';

const bytes = await (await fetch(wasmUrl)).arrayBuffer(); // wasmUrl: where your bundler put helmholtz.wasm
const m = await load(bytes);
```

## Functions

The `load()` call returns `f64` and `f32` objects with the same functions. The `f32` object rounds inside the module.
Each function takes flat number lists (`Slots`) in the documented slot order.

| Function | What it does |
|---|---|
| `alpha0`, `alphar` | Ideal-gas and residual Helmholtz terms with their derivatives. |
| `powerTerms`, `gaussTerms`, `nonanalyticTerms`, `sinhCoshTerms`, `doubleExpTerms` | Single term families with derivatives. |
| `state`, `stateDerived` | Properties at a given temperature and density. |
| `densityPt`, `flashPt`, `flashPh`, `flashPs`, `flashTq`, `flashPq`, `flashTrho` | Density and flash calculations. |
| `saturationT`, `saturationP`, `saturationPFromAncillary`, `saturationSlopes`, `vaporization` | Saturation states and their slopes. |
| `ancillaryPressure`, `ancillaryLiquidDensity`, `ancillaryVaporDensity`, `ancillaryTemperature` and the `...Dt` forms | Ancillary equations and their temperature derivatives. |
| `virialB`, `virialC`, `virialBDt`, `boyleTemperature` | Virial coefficients and the Boyle temperature. |
| `surfaceTension`, `surfaceTensionDt` | Surface tension and its slope. |
| `spinodalDensities` | Spinodal densities at a temperature. |
| `jouleThomsonZeroDensity`, `jouleThomsonInversionZeroDensity` | Joule-Thomson values in the zero-density limit. |
| `call(name, args)` | Raw call by function name. It returns a list of numbers. |

## Errors

A numerical failure throws `HelmholtzError`. It has the members `status`, `code`, `input` and `reason`.
The `code` is one of `invalid_input`, `no_value`, `no_convergence`, `unknown_error` or `bad_call`.
Status 100 (`bad_call`) means an unknown function, a malformed list or a list above 16,777,216 values.
A panic in the module is a `WebAssembly.RuntimeError`, not a `HelmholtzError`.

## Numbers and accuracy

All inputs and results are JavaScript numbers. The `f64` object computes in 64-bit floats.
The `f32` object rounds inputs to 32-bit floats, computes in 32 bits and widens the results.
Units and domains follow the Rust core of the crate.
All accuracy measurements use made-up coefficients. They show no accuracy for a real fluid.
Use one instance for each thread and call it one call at a time.

## Documentation

Functions, record layouts, units and errors: https://github.com/ricemath/ricemath-helmholtz/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE.
