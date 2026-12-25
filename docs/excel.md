# ricemath-helmholtz, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-helmholtz/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-helmholtz/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-helmholtz/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-helmholtz/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-helmholtz/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/under-construction.md#vb)

This library helps you work out how a liquid or gas behaves.
You supply a model, which is a set of numbers and rules for one substance.
The library includes no data for real substances.
Engineers and scientists can use it to plan or check heating and cooling equipment.
For example, you can find the pressure in a closed tank when you know its temperature and how much gas it holds per unit of space.
You can also find when a liquid will boil.
Use a model whose range covers your conditions.

## Install

The Excel binding is in this repository only. It is in no package registry and has no AppSource listing. Build it from a checkout. Excel has two routes. Choose one and load only one at a time, because both use the same `HELMHOLTZ.<NAME>` function names.

- **Office add-in** (this page, folder `excel/`). It runs in Excel for the web, Mac and Windows where Office add-ins work. It uses a WebAssembly module and needs a local web server. Choose it for most users.
- **XLL** (folder `excel-xll/`). It is a native add-in for 64-bit Excel for Windows only. It needs no web server and calls the C library directly. It is not signed. Choose it for large sheets in Windows desktop Excel. Its install steps are on [the XLL page](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/excel-xll.md).

Both routes use library version 0.1.2 and double precision only. The add-in needs an Excel that supports Office.js custom functions.

Install the Office add-in. These are owner steps: the gate does not run them, and they need Excel.

1. Build the module and the add-in files from the checkout root: `node excel/tools/addin.mjs build target/excel/dist`
2. Serve `target/excel/dist` over HTTPS on `localhost:3000` with a certificate that your machine trusts.
3. In Excel choose Insert > Add-ins > Upload My Add-in and select the manifest.
4. Optional: run the online `office-addin-manifest validate` on the manifest.

The URLs in `excel/manifest.xml` are placeholders. Replace them with your own host before real use. No import line is needed: type `=HELMHOLTZ.` in a cell and the function names appear.

## Quick start

The program below shows seven cells as an Excel user sees them: five values with 12 significant digits, then two error cells with the hover message. It uses made-up coefficients. Run it from the checkout root with the wasm module that the gate builds as `target/wasm/helmholtz.wasm`:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/helmholtz.wasm
```

<!-- expected output of excel/examples/example.ts -->
```text
=HELMHOLTZ.ANCILLARY_PRESSURE(fit, 300, 1E6, 290)  785543.605055
=HELMHOLTZ.ALPHA0(ideal, 1, 1)                     0.00000000000
=HELMHOLTZ.POWER_TERMS(terms, 0.5, 1)              0.500000000000
=HELMHOLTZ.STATE(fluid, 300, 1)                    2494.20000000
=HELMHOLTZ.VIRIAL_B(fluid, 300)                    0.00000000000
=HELMHOLTZ.ANCILLARY_PRESSURE(fit, 300, 1E6, 350)  #NUM! invalid_input (t): must be finite, greater than 0 and at most t_crit
=HELMHOLTZ.DENSITY_PT(fluid, 1E5, 300, 7)          #VALUE! phase must be finite and whole: 0 liquid, 1 vapor, 2 stable
```

The last two cells are the error cells. The first gives `#NUM!` because `t` is above `t_crit`. The second gives `#VALUE!` because `phase` is 7.

The source of the program:

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/helmholtz.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

// Made-up coefficients for a synthetic gas, not a real-fluid model.
const fluid: number[][] = [
  [300, 1000, 8.314, 0.028, 300, 1e6, 1000, 5000],
  [0, 0, 2.5, 0, 0, 0, 0, 0],
];
const ideal: number[][] = [[0, 0, 2.5, 0, 0]];
const fit: number[][] = [[-7, 1]];
const power: number[][] = [[1, 1, 0, 0, 0]];

interface Cell {
  readonly formula: string;
  readonly run: () => unknown;
}

const cells: readonly Cell[] = [
  {
    formula: "=HELMHOLTZ.ANCILLARY_PRESSURE(fit, 300, 1E6, 290)",
    run: () => f.ancillary_pressure(fit, 300, 1e6, 290),
  },
  {
    formula: "=HELMHOLTZ.ALPHA0(ideal, 1, 1)",
    run: () => f.alpha0(ideal, 1, 1),
  },
  {
    formula: "=HELMHOLTZ.POWER_TERMS(terms, 0.5, 1)",
    run: () => f.power_terms(power, 0.5, 1),
  },
  {
    formula: "=HELMHOLTZ.STATE(fluid, 300, 1)",
    run: () => f.state(fluid, 300, 1),
  },
  {
    formula: "=HELMHOLTZ.VIRIAL_B(fluid, 300)",
    run: () => f.virial_b(fluid, 300),
  },
  {
    formula: "=HELMHOLTZ.ANCILLARY_PRESSURE(fit, 300, 1E6, 350)",
    run: () => f.ancillary_pressure(fit, 300, 1e6, 350),
  },
  {
    formula: "=HELMHOLTZ.DENSITY_PT(fluid, 1E5, 300, 7)",
    run: () => f.density_pt(fluid, 1e5, 300, 7),
  },
];

/** Show a cell the way Excel does: the first number of a row, or the error code and its hover text. */
function show(cell: Cell): string {
  try {
    const value = cell.run();
    const first = Array.isArray(value) ? (value as number[][])[0]?.[0] : value;
    return typeof first === "number" ? first.toPrecision(12) : String(first);
  } catch (error) {
    if (!(error instanceof Error)) throw error;
    return `${error.name} ${error.message}`;
  }
}

const wasmPath = process.argv[2];
if (wasmPath === undefined) throw new Error("usage: example.ts <helmholtz.wasm>");
setEngine(await load(await readFile(wasmPath)));
const width = Math.max(...cells.map((cell) => cell.formula.length));
for (const cell of cells) {
  console.log(`${cell.formula.padEnd(width)}  ${show(cell)}`);
}
```

## Functions

The namespace is `HELMHOLTZ`. Every function uses double precision. Arguments follow the Rust function, with the fluid or the term list first. The index links each name to its section.

Shared argument types:

- `fluid`: a range of two rows of eight cells. Constants are finite and greater than 0, and `rho_max` is greater than `rho_crit`. Units are K, mol/m³, J/(mol K), kg/mol and Pa.
- `terms`, `fit`, `pressure`, `liquid`, `vapor`: a range with one term per row, at most 64 rows. Ancillary rows are `n, t` with `n` finite and `t` finite and greater than 0.
- Temperatures are in K, pressures in Pa and densities in mol/m³. `delta` and `tau` are reduced and finite; `tau` is greater than 0.
- A function that returns several values returns one row (a spill range in Excel).

Words that all functions share:

- **Fluid:** a liquid or a gas made of one substance here.
- **Model:** numbers and rules that describe a substance.
- **Coefficient:** a number that sets part of a model.
- **Term:** one contribution to a sum in a model.
- **Equation of state:** a model that links temperature, pressure and density.
- **Mole (mol):** a unit that counts a fixed large number of molecules.
- **Molar:** measured per mole, rather than per kilogram.
- **Density:** the amount of substance per unit of space, in mol/m³ here.
- **Temperature:** how hot a substance is, in kelvin (K) here.
- **Pressure:** force per unit of area, in pascals (Pa) here.
- **Energy:** the capacity to transfer heat or do work, in joules (J).
- **Enthalpy:** stored energy plus the energy associated with pressure and volume, in J/mol here.
- **Entropy:** a measure of how energy is spread, in J/(mol K) here.
- **Heat capacity:** heat needed for a unit rise in temperature, in J/(mol K) here.
- **Helmholtz energy:** energy available to do work at fixed temperature and volume.
- **Gibbs energy:** energy available to do work at fixed temperature and pressure.
- **Ideal gas:** a model gas with no interactions between molecules.
- **Residual:** the part of a model that adds the effects of molecular interactions.
- **Reduced:** divided by a reference value so that the result has no unit.
- **Derivative or slope:** the rate at which one value changes as an input changes.
- **Partial derivative:** a derivative with other inputs held fixed.
- **Phase:** a form of matter, such as liquid or vapor.
- **Saturation or coexistence:** conditions where liquid and vapor can remain together in balance.
- **Critical point:** the temperature and pressure where the liquid and vapor become indistinguishable.
- **Supercritical:** above both the model's critical temperature and pressure in the phase labels here.
- **Stable:** the available state with the lowest Gibbs energy; mechanical stability alone means pressure rises with density.
- **Flash:** a calculation that finds the state and, where supported, the liquid and vapor amounts.
- **Quality:** the fraction of moles in the vapor phase, from zero for liquid to one for vapor.
- **Ancillary fit:** a short model fitted to data, often used to start a more detailed calculation.
- **Virial coefficient:** a correction to ideal-gas behavior at low density.
- **Boyle temperature:** a temperature where the first low-density correction is zero.
- **Joule-Thomson coefficient:** the temperature response to a pressure change at fixed enthalpy.
- **Compressibility:** how much density changes with pressure.
- **Thermal expansion:** how much volume changes with temperature.
- **Fugacity coefficient:** a measure of departure from ideal-gas behavior used in phase balance.
- **Surface tension:** force per length at a liquid surface, in newtons per metre (N/m).
- **Spinodal:** a density where a uniform state's pressure slope reaches zero.
- **Gaussian:** a bell-shaped contribution to a model.
- **Non-analytic:** a contribution designed for the sharp behavior near a critical point.
- **Planck-Einstein term:** a model contribution that describes molecular energy modes.
- **Hyperbolic sine and cosine:** two mathematical functions used in some ideal-gas models.
- **Logarithm:** the inverse of raising a fixed base to a power; natural logarithms use the base e.
- **Exponential:** the function that raises e to a power.
- **Finite:** neither infinite nor NaN, which means “not a number.”
- **Floating-point number:** a number stored with limited precision; Rust uses `f32` for 32 bits and `f64` for 64 bits.
- **Bracket:** two limits that contain a solution with opposite signs of the error at the limits, or a solution at a limit.
- **Converge:** approach a solution closely enough to meet the solver's stop rule.
- **Newton method:** improve an estimate with the local slope of the error.
- **Bisection:** repeatedly halve a bracket to locate a solution.

| Excel name | Arguments | Limits and units |
|---|---|---|
| [`HELMHOLTZ.ANCILLARY_PRESSURE`](#ancillary_pressure) | terms, t_crit, p_crit, t | K, Pa; 0 < t <= t_crit |
| [`HELMHOLTZ.ANCILLARY_LIQUID_DENSITY`](#ancillary_liquid_density) | terms, t_crit, rho_crit, t | K, mol/m^3; 0 < t <= t_crit |
| [`HELMHOLTZ.ANCILLARY_VAPOR_DENSITY`](#ancillary_vapor_density) | terms, t_crit, rho_crit, t | K, mol/m^3; 0 < t <= t_crit |
| [`HELMHOLTZ.SURFACE_TENSION`](#surface_tension) | terms, t_crit, t | `n` in N/m; K; 0 < t <= t_crit |
| [`HELMHOLTZ.SURFACE_TENSION_DT`](#surface_tension_dt) | terms, t_crit, t | N/(m K) result |
| [`HELMHOLTZ.ANCILLARY_PRESSURE_DT`](#ancillary_pressure_dt) | terms, t_crit, p_crit, t | Pa/K result |
| [`HELMHOLTZ.ANCILLARY_LIQUID_DENSITY_DT`](#ancillary_liquid_density_dt) | terms, t_crit, rho_crit, t | mol/(m^3 K) result |
| [`HELMHOLTZ.ANCILLARY_VAPOR_DENSITY_DT`](#ancillary_vapor_density_dt) | terms, t_crit, rho_crit, t | mol/(m^3 K) result |
| [`HELMHOLTZ.ALPHA0`](#alpha0) | ideal, delta, tau | delta > 0; row a, a_d, a_t, a_dd, a_dt, a_tt |
| [`HELMHOLTZ.SINH_COSH_TERMS`](#sinh_cosh_terms) | sinh, cosh, tau | rows v, theta; theta > 0 |
| [`HELMHOLTZ.POWER_TERMS`](#power_terms) | terms, delta, tau | rows n, d, t, l, gamma; delta >= 0 |
| [`HELMHOLTZ.GAUSS_TERMS`](#gauss_terms) | terms, delta, tau | rows n, d, t, eta, beta, gamma, epsilon |
| [`HELMHOLTZ.NONANALYTIC_TERMS`](#nonanalytic_terms) | terms, delta, tau | rows n, a, b, beta, A, B, C, D |
| [`HELMHOLTZ.ALPHAR`](#alphar) | res, delta, tau | the three term counts, then the rows |
| [`HELMHOLTZ.DOUBLE_EXP_TERMS`](#double_exp_terms) | terms, delta, tau | rows n, d, t, ld, gd, lt, gt |
| [`HELMHOLTZ.DENSITY_PT`](#density_pt) | fluid, p, t, phase | p, t > 0; phase 0 liquid, 1 vapor, 2 stable |
| [`HELMHOLTZ.SPINODAL_DENSITIES`](#spinodal_densities) | fluid, t | t > 0 |
| [`HELMHOLTZ.SATURATION_P`](#saturation_p) | fluid, p, t0, rho_l0, vapor_start | 0 < p < p_crit |
| [`HELMHOLTZ.ANCILLARY_TEMPERATURE`](#ancillary_temperature) | terms, t_crit, p_crit, t_min, p | 0 < t_min < t_crit, 0 < p < p_crit |
| [`HELMHOLTZ.SATURATION_P_FROM_ANCILLARY`](#saturation_p_from_ancillary) | fluid, pressure, liquid, vapor, t_min, p | 0 < p < p_crit |
| [`HELMHOLTZ.CRITICAL_POINT`](#critical_point) | fluid, t0, rho0 | t0 > 0, 0 < rho0 <= rho_max |
| [`HELMHOLTZ.SATURATION_T_FROM_ANCILLARY`](#saturation_t_from_ancillary) | fluid, t, liquid, vapor | 0 < t < t_crit |
| [`HELMHOLTZ.SATURATION_T_FROM_SPINODAL`](#saturation_t_from_spinodal) | fluid, t | 0 < t < t_crit |
| [`HELMHOLTZ.STATE_DERIVED`](#state_derived) | fluid, t, rho | t, rho > 0 |
| [`HELMHOLTZ.MELTING_PRESSURE`](#melting_pressure) | ice, t | Ice Ih 251.165 to 273.16 K; III 251.165 to 256.164; V 256.164 to 273.31; VI 273.31 to 355; VII 355 to 715; result in Pa |
| [`HELMHOLTZ.MELTING_RANGE`](#melting_range) | ice | row lo, hi in K |
| [`HELMHOLTZ.SUBLIMATION_PRESSURE`](#sublimation_pressure) | t | 50 <= t <= 273.16 K; result in Pa |
| [`HELMHOLTZ.WATER_VISCOSITY`](#water_viscosity) | t, rho | K, kg/m^3; t > 0, rho >= 0; result in Pa s |
| [`HELMHOLTZ.WATER_VISCOSITY_ENHANCED`](#water_viscosity_enhanced) | t, rho, drho_dp, drho_dp_ref | K, kg/m^3, kg/(m^3 Pa); result in Pa s |
| [`HELMHOLTZ.WATER_CONDUCTIVITY`](#water_conductivity) | t, rho | K, kg/m^3; t > 0, rho >= 0; result in W/(m K) |
| [`HELMHOLTZ.WATER_CONDUCTIVITY_ENHANCED`](#water_conductivity_enhanced) | t, rho, cp, cv, viscosity, drho_dp, drho_dp_ref | K, kg/m^3, J/(kg K), Pa s; result in W/(m K) |
| [`HELMHOLTZ.STATE`](#state) | fluid, t, rho | t, rho > 0; row p, z, u, h, s, a, g, cv, cp, w, dp_drho, dp_dt, ln_phi |
| [`HELMHOLTZ.VAPORIZATION`](#vaporization) | fluid, t, rho_l0, rho_v0 | 0 < t < t_crit, 0 < rho_v0 < rho_l0 |
| [`HELMHOLTZ.SATURATION_SLOPES`](#saturation_slopes) | fluid, t, liquid0, vapor0 | 0 < t < t_crit, 0 < vapor0 < liquid0 |
| [`HELMHOLTZ.SATURATION_T`](#saturation_t) | fluid, t, rho_l0, vapor_start | 0 < t < t_crit |
| [`HELMHOLTZ.FLASH_PT`](#flash_pt) | fluid, p, t | p, t > 0 |
| [`HELMHOLTZ.FLASH_PH`](#flash_ph) | fluid, p, h, t_lo, t_hi | J/mol; 0 < t_lo < t_hi brackets the target |
| [`HELMHOLTZ.FLASH_PS`](#flash_ps) | fluid, p, s, t_lo, t_hi | J/(mol K); 0 < t_lo < t_hi brackets the target |
| [`HELMHOLTZ.FLASH_TQ`](#flash_tq) | fluid, t, quality, rho_l0, vapor_start | quality in [0, 1]; 0 < t < t_crit |
| [`HELMHOLTZ.FLASH_PQ`](#flash_pq) | fluid, p, quality, t0, rho_l0, vapor_start | quality in [0, 1]; 0 < p < p_crit |
| [`HELMHOLTZ.FLASH_TRHO`](#flash_trho) | fluid, t, rho, rho_l0, vapor_start | t, rho > 0 |
| [`HELMHOLTZ.VIRIAL_B`](#virial_b) | fluid, t | t > 0; m^3/mol |
| [`HELMHOLTZ.VIRIAL_C`](#virial_c) | fluid, t | t > 0; m^6/mol^2 |
| [`HELMHOLTZ.BOYLE_TEMPERATURE`](#boyle_temperature) | fluid, t_lo, t_hi | 0 < t_lo < t_hi brackets the target |
| [`HELMHOLTZ.VIRIAL_B_DT`](#virial_b_dt) | fluid, t | t > 0; m^3/(mol K) |
| [`HELMHOLTZ.JOULE_THOMSON_ZERO_DENSITY`](#joule_thomson_zero_density) | fluid, t | t > 0; K/Pa |
| [`HELMHOLTZ.JOULE_THOMSON_INVERSION_ZERO_DENSITY`](#joule_thomson_inversion_zero_density) | fluid, t_lo, t_hi | 0 < t_lo < t_hi brackets the target |
| `HELMHOLTZ.REDUCING_GERG` | x, pure, pairs | 1 to 8 components; t_r, rho_r, dt_dx, drho_dx |
| `HELMHOLTZ.REDUCING_LJ` | x, pure, pairs | 1 to 8 components; t_r, rho_r, dt_dx, drho_dx |
| `HELMHOLTZ.MIXTURE_ALPHA` | x, components, t_r, rho_r, delta, tau | ideal(6), residual(6), ideal_dx(n), residual_dx(n) |
| `HELMHOLTZ.DEPARTURE` | x, pairs, delta, tau | a, a_d, a_t, a_dd, a_dt, a_tt, dx(n) |
| `HELMHOLTZ.MIXTURE_ALPHA_DEPARTURE` | x, components, t_r, rho_r, pairs, delta, tau | ideal(6), residual(6), ideal_dx(n), residual_dx(n) |

### `ancillary_pressure`

- **In plain words:** Estimates boiling pressure from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

- **Call:** type `=HELMHOLTZ.ANCILLARY_PRESSURE(terms, t_crit, p_crit, t)` in a cell. Replace each name with a cell, a range or a number. Limits and units: K, Pa; 0 < t <= t_crit.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | range, one term per row (at most 64 rows) | see Limits | the list of terms | ancillary terms under the shared rules |
| `t_crit` | number or one cell with a number | K | critical temperature | finite critical temperature > 0 K |
| `p_crit` | number or one cell with a number | Pa | critical pressure | finite critical pressure > 0 Pa |
| `t` | number or one cell with a number | K | temperature | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: Pressure in Pa. This is a fitted estimate, not a phase-balance solve.
- **Errors:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** in the Quick start, `=HELMHOLTZ.ANCILLARY_PRESSURE(fit, 300, 1E6, 290)` shows `785543.605055` and `=HELMHOLTZ.ANCILLARY_PRESSURE(fit, 300, 1E6, 350)` shows `#NUM! invalid_input (t): must be finite, greater than 0 and at most t_crit` (a test runs it).
- **Method:** Scales the exponential of a power sum by critical pressure.

### `ancillary_liquid_density`

- **In plain words:** Estimates boiling liquid density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

- **Call:** type `=HELMHOLTZ.ANCILLARY_LIQUID_DENSITY(terms, t_crit, rho_crit, t)` in a cell. Replace each name with a cell, a range or a number. Limits and units: K, mol/m^3; 0 < t <= t_crit.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | range, one term per row (at most 64 rows) | see Limits | the list of terms | ancillary terms under the shared rules |
| `t_crit` | number or one cell with a number | K | critical temperature | finite critical temperature > 0 K |
| `rho_crit` | number or one cell with a number | mol/m³ | critical density | finite critical density > 0 mol/m³ |
| `t` | number or one cell with a number | K | temperature | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: Liquid molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.
- **Errors:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Scales one plus a power sum by critical density.

### `ancillary_vapor_density`

- **In plain words:** Estimates boiling vapor density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

- **Call:** type `=HELMHOLTZ.ANCILLARY_VAPOR_DENSITY(terms, t_crit, rho_crit, t)` in a cell. Replace each name with a cell, a range or a number. Limits and units: K, mol/m^3; 0 < t <= t_crit.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | range, one term per row (at most 64 rows) | see Limits | the list of terms | ancillary terms under the shared rules |
| `t_crit` | number or one cell with a number | K | critical temperature | finite critical temperature > 0 K |
| `rho_crit` | number or one cell with a number | mol/m³ | critical density | finite critical density > 0 mol/m³ |
| `t` | number or one cell with a number | K | temperature | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: Vapor molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.
- **Errors:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Scales the exponential of a power sum by critical density.

### `surface_tension`

- **In plain words:** Estimates the force along a liquid surface from your fitted data. Use it when you need the surface tension at a given temperature.

- **Call:** type `=HELMHOLTZ.SURFACE_TENSION(terms, t_crit, t)` in a cell. Replace each name with a cell, a range or a number. Limits and units: `n` in N/m; K; 0 < t <= t_crit.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | range, one term per row (at most 64 rows) | see Limits | the list of terms | ancillary terms under the shared rules; Here `n` is in N/m |
| `t_crit` | number or one cell with a number | K | critical temperature | finite critical temperature > 0 K |
| `t` | number or one cell with a number | K | temperature | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: Surface tension in N/m; zero at the critical temperature.
- **Errors:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Adds powers of the reduced distance below the critical temperature in list order.

### `surface_tension_dt`

- **In plain words:** Finds how surface tension changes as temperature rises. Use it to find the slope of your surface-tension fit.

- **Call:** type `=HELMHOLTZ.SURFACE_TENSION_DT(terms, t_crit, t)` in a cell. Replace each name with a cell, a range or a number. Limits and units: N/(m K) result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | range, one term per row (at most 64 rows) | see Limits | the list of terms | ancillary terms under the shared rules; Here `n` is in N/m |
| `t_crit` | number or one cell with a number | K | critical temperature | finite critical temperature > 0 K |
| `t` | number or one cell with a number | K | temperature | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: Surface-tension slope in N/(m K).
- **Errors:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite. Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Differentiates the power sum with respect to temperature.

### `ancillary_pressure_dt`

- **In plain words:** Finds how a fitted boiling pressure changes with temperature. Use it when you need the slope of your fit.

- **Call:** type `=HELMHOLTZ.ANCILLARY_PRESSURE_DT(terms, t_crit, p_crit, t)` in a cell. Replace each name with a cell, a range or a number. Limits and units: Pa/K result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | range, one term per row (at most 64 rows) | see Limits | the list of terms | ancillary terms under the shared rules |
| `t_crit` | number or one cell with a number | K | critical temperature | finite critical temperature > 0 K |
| `p_crit` | number or one cell with a number | Pa | critical pressure | finite critical value > 0 Pa |
| `t` | number or one cell with a number | K | temperature | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: Temperature slope in Pa/K.
- **Errors:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite. Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### `ancillary_liquid_density_dt`

- **In plain words:** Finds how a fitted boiling liquid density changes with temperature. Use it when you need the slope of your fit.

- **Call:** type `=HELMHOLTZ.ANCILLARY_LIQUID_DENSITY_DT(terms, t_crit, rho_crit, t)` in a cell. Replace each name with a cell, a range or a number. Limits and units: mol/(m^3 K) result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | range, one term per row (at most 64 rows) | see Limits | the list of terms | ancillary terms under the shared rules |
| `t_crit` | number or one cell with a number | K | critical temperature | finite critical temperature > 0 K |
| `rho_crit` | number or one cell with a number | mol/m³ | critical density | finite critical value > 0 mol/m³ |
| `t` | number or one cell with a number | K | temperature | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: Temperature slope in mol/(m³ K).
- **Errors:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite. Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### `ancillary_vapor_density_dt`

- **In plain words:** Finds how a fitted boiling vapor density changes with temperature. Use it when you need the slope of your fit.

- **Call:** type `=HELMHOLTZ.ANCILLARY_VAPOR_DENSITY_DT(terms, t_crit, rho_crit, t)` in a cell. Replace each name with a cell, a range or a number. Limits and units: mol/(m^3 K) result.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | range, one term per row (at most 64 rows) | see Limits | the list of terms | ancillary terms under the shared rules |
| `t_crit` | number or one cell with a number | K | critical temperature | finite critical temperature > 0 K |
| `rho_crit` | number or one cell with a number | mol/m³ | critical density | finite critical value > 0 mol/m³ |
| `t` | number or one cell with a number | K | temperature | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: Temperature slope in mol/(m³ K).
- **Errors:** A coefficient or input is invalid (`InvalidInput`), or the result is not finite (`NoValue`). At the critical temperature, an exponent below one can make the slope non-finite. Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### `alpha0`

- **In plain words:** Finds the ideal-gas part of a substance model and how it changes. Use it when you need to combine energy contributions yourself.

- **Call:** type `=HELMHOLTZ.ALPHA0(ideal, delta, tau)` in a cell. Replace each name with a cell, a range or a number. Limits and units: delta > 0; row a, a_d, a_t, a_dd, a_dt, a_tt.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ideal` | range, one term per row (at most 64 rows) | see Limits | the ideal-gas coefficients | coefficients with the shared ideal rules |
| `delta` | number or one cell with a number | none | reduced density | finite reduced density > 0, without units |
| `tau` | number or one cell with a number | none | reduced inverse temperature | finite reduced inverse temperature > 0, without units |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: A `Derivs` with reduced energy and its five plain partial derivatives, all without units.
- **Errors:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** in the Quick start, `=HELMHOLTZ.ALPHA0(ideal, 1, 1)` shows `0.00000000000` (a test runs it).
- **Method:** Adds the logarithm, power and Planck-Einstein contributions with forms that preserve precision for small values.

### `sinh_cosh_terms`

- **In plain words:** Finds extra ideal-gas energy terms used by some substance models. Add the result to the usual ideal-gas part when your model calls for these terms.

- **Call:** type `=HELMHOLTZ.SINH_COSH_TERMS(sinh, cosh, tau)` in a cell. Replace each name with a cell, a range or a number. Limits and units: rows v, theta; theta > 0.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sinh` | range, one term per row (at most 64 rows) | see Limits | the sinh terms | see the Method line |
| `cosh` | range, one term per row (at most 64 rows) | see Limits | the cosh terms | lists of coefficients without units, each with finite `v` and finite positive `theta` |
| `tau` | number or one cell with a number | none | reduced inverse temperature | finite reduced inverse temperature > 0, without units |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: A `Derivs` with reduced energy and its five plain partial derivatives, all without units. Density derivatives are zero; empty lists give zeros.
- **Errors:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Adds hyperbolic sine terms, then negative hyperbolic cosine terms, using decaying exponentials to avoid overflow.

### `power_terms`

- **In plain words:** Finds the contribution of power terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** type `=HELMHOLTZ.POWER_TERMS(terms, delta, tau)` in a cell. Replace each name with a cell, a range or a number. Limits and units: rows n, d, t, l, gamma; delta >= 0.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | range, one term per row (at most 64 rows) | see Limits | the list of terms | a list with no units; finite `n, t`, integer `1 <= d <= 64`, integer `0 <= l <= 64`, and finite positive `gamma` if `l > 0` |
| `delta` | number or one cell with a number | none | reduced density | finite reduced density >= 0, without units |
| `tau` | number or one cell with a number | none | reduced inverse temperature | finite reduced inverse temperature > 0, without units |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.
- **Errors:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** in the Quick start, `=HELMHOLTZ.POWER_TERMS(terms, 0.5, 1)` shows `0.500000000000` (a test runs it).
- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `gauss_terms`

- **In plain words:** Finds the contribution of bell-shaped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** type `=HELMHOLTZ.GAUSS_TERMS(terms, delta, tau)` in a cell. Replace each name with a cell, a range or a number. Limits and units: rows n, d, t, eta, beta, gamma, epsilon.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | range, one term per row (at most 64 rows) | see Limits | the list of terms | a list with no units; finite fields, integer `1 <= d <= 64`, and `eta, beta >= 0` |
| `delta` | number or one cell with a number | none | reduced density | finite reduced density >= 0, without units |
| `tau` | number or one cell with a number | none | reduced inverse temperature | finite reduced inverse temperature > 0, without units |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.
- **Errors:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `nonanalytic_terms`

- **In plain words:** Finds the contribution of critical-region terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** type `=HELMHOLTZ.NONANALYTIC_TERMS(terms, delta, tau)` in a cell. Replace each name with a cell, a range or a number. Limits and units: rows n, a, b, beta, A, B, C, D.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | range, one term per row (at most 64 rows) | see Limits | the list of terms | a list with no units; finite fields, `a >= 1`, `b > 0`, `0 < beta <= 1/2`, and positive `big_a, big_b, big_c, big_d` |
| `delta` | number or one cell with a number | none | reduced density | finite reduced density >= 0, without units |
| `tau` | number or one cell with a number | none | reduced inverse temperature | finite reduced inverse temperature > 0, without units |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.
- **Errors:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). A zero internal critical factor, including `delta = tau = 1`, gives `NoValue`. Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `alphar`

- **In plain words:** Finds the energy change caused by interactions between molecules. Use it with the ideal-gas part to build the full model.

- **Call:** type `=HELMHOLTZ.ALPHAR(res, delta, tau)` in a cell. Replace each name with a cell, a range or a number. Limits and units: the three term counts, then the rows.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `res` | range, one term per row (at most 64 rows) | see Limits | the residual coefficients | coefficients with the shared residual rules |
| `delta` | number or one cell with a number | none | reduced density | finite reduced density >= 0, without units |
| `tau` | number or one cell with a number | none | reduced inverse temperature | finite reduced inverse temperature > 0, without units |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: A `Derivs` with reduced energy and its five plain partial derivatives, all without units.
- **Errors:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). Non-analytic terms also fail where their internal critical factor is zero, including `delta = tau = 1`. Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Adds the power and Gaussian sums, then adds the non-analytic sum.

### `double_exp_terms`

- **In plain words:** Finds the contribution of density- and temperature-damped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** type `=HELMHOLTZ.DOUBLE_EXP_TERMS(terms, delta, tau)` in a cell. Replace each name with a cell, a range or a number. Limits and units: rows n, d, t, ld, gd, lt, gt.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | range, one term per row (at most 64 rows) | see Limits | the list of terms | a list with no units; finite `n, t`, integers `d, ld` from 1 to 64, positive integer `lt` up to the `u32` limit, and finite positive `gd, gt` |
| `delta` | number or one cell with a number | none | reduced density | finite reduced density >= 0, without units |
| `tau` | number or one cell with a number | none | reduced inverse temperature | finite reduced inverse temperature > 0, without units |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: A `Derivs` with reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.
- **Errors:** An input breaks its stated rules (`InvalidInput`), or a value or derivative is not finite (`NoValue`). Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `density_pt`

- **In plain words:** Finds how much substance fits in a unit of space at a known pressure and temperature. Choose a liquid, vapor or stable state.

- **Call:** type `=HELMHOLTZ.DENSITY_PT(fluid, p, t, phase)` in a cell. Replace each name with a cell, a range or a number. Limits and units: p, t > 0; phase 0 liquid, 1 vapor, 2 stable.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | range, 2 rows of 8 cells | see Limits | the fluid model | a model under the shared fluid rules |
| `p` | number or one cell with a number | Pa | pressure | finite pressure > 0 Pa |
| `t` | number or one cell with a number | K | temperature | finite temperature > 0 K. `phase`: `Liquid`, `Vapor` or `Stable`, without units |
| `phase` | number or one cell with a number | none | phase to find | see the Method line |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: Molar density in mol/m³ within `(0, rho_max]`; an unavailable requested branch can fall back to the other.
- **Errors:** A fluid field or input is invalid (`InvalidInput`), or neither branch finds an acceptable root (`NoValue`); energy evaluation errors also pass through. Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** in the Quick start, `=HELMHOLTZ.DENSITY_PT(fluid, 1E5, 300, 7)` shows `#VALUE! phase must be finite and whole: 0 liquid, 1 vapor, 2 stable` (a test runs it).
- **Method:** Uses Newton steps from the ideal-gas density and the density limit, and compares Gibbs energies for the stable choice.

### `spinodal_densities`

- **In plain words:** Finds the density limits of the region where a uniform fluid loses mechanical stability. Use it to study liquid and vapor separation.

- **Call:** type `=HELMHOLTZ.SPINODAL_DENSITIES(fluid, t)` in a cell. Replace each name with a cell, a range or a number. Limits and units: t > 0.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | range, 2 rows of 8 cells | see Limits | the fluid model | a model under the shared fluid rules |
| `t` | number or one cell with a number | K | temperature | finite temperature > 0 K |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: Two densities in mol/m³, least then greatest; searches from `rho_max` times 2 to the power -40 up to `rho_max`.
- **Errors:** A fluid field or temperature is invalid (`InvalidInput`), no pressure-slope root is bracketed (`NoValue`), or the search does not converge (`NoConvergence`); energy errors pass through. Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Scans density on a logarithmic grid, then bisects zeros of the pressure slope.

### `saturation_p`

- **In plain words:** Finds the boiling temperature at a given pressure. Use it when the system pressure is fixed.

- **Call:** type `=HELMHOLTZ.SATURATION_P(fluid, p, t0, rho_l0, vapor_start)` in a cell. Replace each name with a cell, a range or a number. Limits and units: 0 < p < p_crit.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | range, 2 rows of 8 cells | see Limits | the fluid model | a model under the shared fluid rules |
| `p` | number or one cell with a number | Pa | pressure | finite pressure with `0 < p < fluid.p_crit`, in Pa |
| `t0` | number or one cell with a number | K | starting temperature | finite start temperature with `0 < t0 < fluid.t_crit`, in K |
| `rho_l0` | number or one cell with a number | mol/m³ | starting liquid density | finite liquid start density > 0 mol/m³ |
| `vapor_start` | number or one cell with a number | none | start the search from the vapor side | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: A `SaturationP` with `t` in K, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.
- **Errors:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Uses Newton steps on temperature and both densities, with step halving to keep valid states.

### `ancillary_temperature`

- **In plain words:** Finds a boiling temperature from a fitted pressure curve. Use it to get a starting temperature for a more detailed solve.

- **Call:** type `=HELMHOLTZ.ANCILLARY_TEMPERATURE(terms, t_crit, p_crit, t_min, p)` in a cell. Replace each name with a cell, a range or a number. Limits and units: 0 < t_min < t_crit, 0 < p < p_crit.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | range, one term per row (at most 64 rows) | see Limits | the list of terms | ancillary terms under the shared rules |
| `t_crit` | number or one cell with a number | K | critical temperature | finite critical temperature > 0 K |
| `p_crit` | number or one cell with a number | Pa | critical pressure | finite critical pressure > 0 Pa |
| `t_min` | number or one cell with a number | K | lowest temperature of the fit | finite lower bracket temperature with `0 < t_min < t_crit`, in K |
| `p` | number or one cell with a number | Pa | pressure | finite target pressure with `0 < p < p_crit`, in Pa. The pressure fit must increase across the interval |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: Estimated temperature in K within `[t_min, t_crit]`.
- **Errors:** An input or fit term is invalid (`InvalidInput`), target pressure is below the fitted lower endpoint or an evaluation is non-finite (`NoValue`), or 200 steps do not converge (`NoConvergence`). Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Bisects temperature using the logarithm of fitted pressure divided by target pressure.

### `saturation_p_from_ancillary`

- **In plain words:** Finds a boiling state at a known pressure with fitted curves to supply the starting values. Use it when you do not have starting densities.

- **Call:** type `=HELMHOLTZ.SATURATION_P_FROM_ANCILLARY(fluid, pressure, liquid, vapor, t_min, p)` in a cell. Replace each name with a cell, a range or a number. Limits and units: 0 < p < p_crit.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | range, 2 rows of 8 cells | see Limits | the fluid model | a model under the shared fluid rules; `pressure`, `liquid`, `vapor`: ancillary term lists for pressure, liquid density and vapor density under the shared rules |
| `pressure` | range, one term per row (at most 64 rows) | see Limits | pressure fit terms | see the Method line |
| `liquid` | range, one term per row (at most 64 rows) | see Limits | liquid density fit terms | see the Method line |
| `vapor` | range, one term per row (at most 64 rows) | see Limits | vapor density fit terms | see the Method line |
| `t_min` | number or one cell with a number | K | lowest temperature of the fit | finite lower bracket temperature with `0 < t_min < fluid.t_crit`, in K |
| `p` | number or one cell with a number | Pa | pressure | finite target pressure with `0 < p < fluid.p_crit`, in Pa. The pressure fit must increase and cover the target; density fits must give ordered positive starts |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: A `SaturationP` with temperature in K, both densities in mol/m³ and an iteration count.
- **Errors:** Fit inversion, either density fit, the fluid check or saturation solving fails; propagates `InvalidInput`, `NoValue` and `NoConvergence`. Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Inverts the pressure fit, evaluates both density fits, then calls `saturation_p` with these starts.

### `critical_point`

- **In plain words:** Finds the critical point, where liquid and vapor become the same. Use it to find or check the critical values of your model.

- **Call:** type `=HELMHOLTZ.CRITICAL_POINT(fluid, t0, rho0)` in a cell. Replace each name with a cell, a range or a number. Limits and units: t0 > 0 in K, 0 < rho0 <= rho_max in mol/m³.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | range, 2 rows of 8 cells | see Limits | the fluid model | a model under the shared fluid rules |
| `t0` | number or one cell with a number | K | start temperature | finite and > 0 |
| `rho0` | number or one cell with a number | mol/m³ | start density | above 0 and at most `rho_max` |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: Critical temperature in K, density in mol/m³, pressure in Pa and the step count.
- **Errors:** An input is invalid (`InvalidInput`), a value is not finite or has no solution range (`NoValue`), or a solve does not converge (`NoConvergence`). Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Uses Newton steps until the first and second density slopes of the pressure are zero.

### `saturation_t_from_ancillary`

- **In plain words:** Finds the liquid and vapor that coexist at a temperature, with starts from your fitted curves. Use it when you have density fits.

- **Call:** type `=HELMHOLTZ.SATURATION_T_FROM_ANCILLARY(fluid, t, liquid, vapor)` in a cell. In the XLL add-in the order is `fluid, liquid, vapor, t`. Limits and units: 0 < t < t_crit.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | range, 2 rows of 8 cells | see Limits | the fluid model | a model under the shared fluid rules |
| `t` | number or one cell with a number | K | temperature | finite, `0 < t < fluid.t_crit` |
| `liquid` | range, one term per row (at most 64 rows) | see Limits | liquid density fit terms | ancillary term list under the shared rules |
| `vapor` | range, one term per row (at most 64 rows) | see Limits | vapor density fit terms | ancillary term list under the shared rules |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: Pressure in Pa, liquid and vapor densities in mol/m³ and an iteration count.
- **Errors:** A fit, the fluid check or saturation solving fails; propagates `InvalidInput`, `NoValue` and `NoConvergence`. Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Evaluates both density fits at `t`, then calls `saturation_t` with these starts.

### `saturation_t_from_spinodal`

- **In plain words:** Finds the liquid and vapor that coexist at a temperature without any start from you. Use it when you have no fitted curves.

- **Call:** type `=HELMHOLTZ.SATURATION_T_FROM_SPINODAL(fluid, t)` in a cell. Limits and units: 0 < t < t_crit.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | range, 2 rows of 8 cells | see Limits | the fluid model | a model under the shared fluid rules |
| `t` | number or one cell with a number | K | temperature | finite, `0 < t < fluid.t_crit` |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: Pressure in Pa, liquid and vapor densities in mol/m³ and an iteration count.
- **Errors:** The fluid check or saturation solving fails; propagates `InvalidInput`, `NoValue` and `NoConvergence`. Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Takes the spinodal densities at `t` as starts, then calls `saturation_t`.

### `state_derived`

- **In plain words:** Finds how a substance responds to changes in temperature and pressure. Use it to study expansion, compression or cooling during a pressure drop.

- **Call:** type `=HELMHOLTZ.STATE_DERIVED(fluid, t, rho)` in a cell. Replace each name with a cell, a range or a number. Limits and units: t, rho > 0.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | range, 2 rows of 8 cells | see Limits | the fluid model | a model under the shared fluid rules |
| `t` | number or one cell with a number | K | temperature | finite temperature > 0 K |
| `rho` | number or one cell with a number | mol/m³ | molar density | finite molar density > 0 mol/m³ (no `rho_max` check here) |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: A `StateDerived`: `kappa_t, kappa_s` in 1/Pa; `alpha_p` in 1/K; `mu_jt` in K/Pa; `gamma, kappa_isentropic` without units.
- **Errors:** A fluid field or input is invalid (`InvalidInput`); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (`NoValue`). A non-finite derived property also gives `NoValue`. Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Calls `state`, then calculates the six response properties from its values.

### `state`

- **In plain words:** Finds pressure and other properties when you know temperature and density. For example, use it to check the pressure of gas in a closed tank.

- **Call:** type `=HELMHOLTZ.STATE(fluid, t, rho)` in a cell. Replace each name with a cell, a range or a number. Limits and units: t, rho > 0; row p, z, u, h, s, a, g, cv, cp, w, dp_drho, dp_dt, ln_phi.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | range, 2 rows of 8 cells | see Limits | the fluid model | a model under the shared fluid rules |
| `t` | number or one cell with a number | K | temperature | finite temperature > 0 K |
| `rho` | number or one cell with a number | mol/m³ | molar density | finite molar density > 0 mol/m³ (no `rho_max` check here) |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: A `State`: `p` in Pa; `z` without units; `u, h, a, g` in J/mol; `s, cv, cp` in J/(mol K); `w` in m/s; `dp_drho` in Pa m³/mol; `dp_dt` in Pa/K; `ln_phi` without units.
- **Errors:** A fluid field or input is invalid (`InvalidInput`); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (`NoValue`). Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** in the Quick start, `=HELMHOLTZ.STATE(fluid, 300, 1)` shows `2494.20000000` (a test runs it).
- **Method:** Computes ideal and residual energy derivatives, then applies the thermodynamic property relations.

### `vaporization`

- **In plain words:** Finds the heat needed to turn liquid into vapor at its boiling point. It also finds how boiling pressure changes with temperature.

- **Call:** type `=HELMHOLTZ.VAPORIZATION(fluid, t, rho_l0, rho_v0)` in a cell. Replace each name with a cell, a range or a number. Limits and units: 0 < t < t_crit, 0 < rho_v0 < rho_l0.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | range, 2 rows of 8 cells | see Limits | the fluid model | a model under the shared fluid rules |
| `t` | number or one cell with a number | K | temperature | finite temperature with `0 < t < fluid.t_crit`, in K |
| `rho_l0` | number or one cell with a number | mol/m³ | starting liquid density | finite liquid start density > 0 mol/m³ |
| `rho_v0` | number or one cell with a number | mol/m³ | starting vapor density | see the Method line |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: A `Vaporization` with saturation values, `dh` in J/mol, `ds` in J/(mol K), and `dp_dt` in Pa/K.
- **Errors:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Errors from either endpoint state also pass through. Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Solves saturation, evaluates both states, and uses the energy difference and volume difference for the pressure slope.

### `saturation_slopes`

- **In plain words:** Finds how liquid and vapor properties change as the boiling temperature changes. Use it to follow a substance along its boiling curve.

- **Call:** type `=HELMHOLTZ.SATURATION_SLOPES(fluid, t, liquid0, vapor0)` in a cell. Replace each name with a cell, a range or a number. Limits and units: 0 < t < t_crit, 0 < vapor0 < liquid0.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | range, 2 rows of 8 cells | see Limits | the fluid model | a model under the shared fluid rules |
| `t` | number or one cell with a number | K | temperature | finite temperature with `0 < t < fluid.t_crit`, in K; `liquid0`, `vapor0`: finite starts with `0 < vapor0 < liquid0`, in mol/m³; close enough for convergence |
| `liquid0` | number or one cell with a number | mol/m³ | starting liquid density | see the Method line |
| `vapor0` | number or one cell with a number | mol/m³ | starting vapor density | see the Method line |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: A `SaturationSlopes` with vaporization values, `drho_l_dt, drho_v_dt` in mol/(m³ K), `dh_l_dt, dh_v_dt, c_sat_l, c_sat_v` in J/(mol K).
- **Errors:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state failures and non-finite slopes give `NoValue`. Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Uses vaporization and state derivatives to calculate rates along the saturation curve.

### `saturation_t`

- **In plain words:** Finds the pressure at which a liquid boils at a given temperature. It also tells you the liquid and vapor densities at that point.

- **Call:** type `=HELMHOLTZ.SATURATION_T(fluid, t, rho_l0, vapor_start)` in a cell. Replace each name with a cell, a range or a number. Limits and units: 0 < t < t_crit.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | range, 2 rows of 8 cells | see Limits | the fluid model | a model under the shared fluid rules |
| `t` | number or one cell with a number | K | temperature | finite temperature with `0 < t < fluid.t_crit`, in K |
| `rho_l0` | number or one cell with a number | mol/m³ | starting liquid density | finite liquid start density > 0 mol/m³ |
| `vapor_start` | number or one cell with a number | none | start the search from the vapor side | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: A `Saturation` with `p` in Pa, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.
- **Errors:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Uses Newton steps on liquid and vapor densities to match pressure and Gibbs energy.

### `flash_pt`

- **In plain words:** Finds the stable state when you know pressure and temperature. Use it when you need properties and a liquid or vapor label together.

- **Call:** type `=HELMHOLTZ.FLASH_PT(fluid, p, t)` in a cell. Replace each name with a cell, a range or a number. Limits and units: p, t > 0.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | range, 2 rows of 8 cells | see Limits | the fluid model | a model under the shared fluid rules |
| `p` | number or one cell with a number | Pa | pressure | finite pressure > 0 Pa |
| `t` | number or one cell with a number | K | temperature | finite temperature > 0 K |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: A `PtFlash` with density in mol/m³, a phase label and a `State` with the units above; on the saturation line it selects vapor.
- **Errors:** The input, density search or state calculation fails; passes on their `InvalidInput` and `NoValue` errors. Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Calls the stable density solver and `state`, then labels the phase using the model critical values.

### `flash_ph`

- **In plain words:** Finds temperature and density from pressure and enthalpy. It can also find how much vapor is present when liquid and vapor coexist.

- **Call:** type `=HELMHOLTZ.FLASH_PH(fluid, p, h, t_lo, t_hi)` in a cell. Replace each name with a cell, a range or a number. Limits and units: J/mol; 0 < t_lo < t_hi brackets the target.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | range, 2 rows of 8 cells | see Limits | the fluid model | a model under the shared fluid rules |
| `p` | number or one cell with a number | Pa | pressure | finite pressure > 0 Pa |
| `h` | number or one cell with a number | J/mol | molar enthalpy | finite molar enthalpy in J/mol, either sign; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi` |
| `t_lo` | number or one cell with a number | K | lower end of the search range | see the Method line |
| `t_hi` | number or one cell with a number | K | upper end of the search range | see the Method line |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase.
- **Errors:** An input is invalid (`InvalidInput`), the bracket does not contain an acceptable target (`NoValue`), or a called state or solver fails; exhausted iterations give `NoConvergence`. Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

### `flash_ps`

- **In plain words:** Finds temperature and density from pressure and entropy. It can also find how much vapor is present when liquid and vapor coexist.

- **Call:** type `=HELMHOLTZ.FLASH_PS(fluid, p, s, t_lo, t_hi)` in a cell. Replace each name with a cell, a range or a number. Limits and units: J/(mol K); 0 < t_lo < t_hi brackets the target.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | range, 2 rows of 8 cells | see Limits | the fluid model | a model under the shared fluid rules |
| `p` | number or one cell with a number | Pa | pressure | finite pressure > 0 Pa |
| `s` | number or one cell with a number | J/(mol K) | molar entropy | finite molar entropy in J/(mol K), either sign; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi` |
| `t_lo` | number or one cell with a number | K | lower end of the search range | see the Method line |
| `t_hi` | number or one cell with a number | K | upper end of the search range | see the Method line |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: A `PxFlash` with `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `None` means a single phase.
- **Errors:** An input is invalid (`InvalidInput`), the bracket does not contain an acceptable target (`NoValue`), or a called state or solver fails; exhausted iterations give `NoConvergence`. Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

### `flash_tq`

- **In plain words:** Finds the properties of a boiling mixture when you know its temperature and vapor amount. Use it for a specified liquid and vapor share.

- **Call:** type `=HELMHOLTZ.FLASH_TQ(fluid, t, quality, rho_l0, vapor_start)` in a cell. Replace each name with a cell, a range or a number. Limits and units: quality in [0, 1]; 0 < t < t_crit.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | range, 2 rows of 8 cells | see Limits | the fluid model | a model under the shared fluid rules |
| `t` | number or one cell with a number | K | temperature | finite temperature with `0 < t < fluid.t_crit`, in K |
| `quality` | number or one cell with a number | none | vapor fraction | finite vapor mole fraction from 0 to 1, without units |
| `rho_l0` | number or one cell with a number | mol/m³ | starting liquid density | finite liquid start density > 0 mol/m³ |
| `vapor_start` | number or one cell with a number | none | start the search from the vapor side | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).
- **Errors:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state errors also pass through. Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Solves saturation at temperature, then combines the two states by their mole fractions.

### `flash_pq`

- **In plain words:** Finds the properties of a boiling mixture when you know its pressure and vapor amount. Use it when the mixture pressure is fixed.

- **Call:** type `=HELMHOLTZ.FLASH_PQ(fluid, p, quality, t0, rho_l0, vapor_start)` in a cell. Replace each name with a cell, a range or a number. Limits and units: quality in [0, 1]; 0 < p < p_crit.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | range, 2 rows of 8 cells | see Limits | the fluid model | a model under the shared fluid rules |
| `p` | number or one cell with a number | Pa | pressure | finite pressure with `0 < p < fluid.p_crit`, in Pa |
| `quality` | number or one cell with a number | none | vapor fraction | finite vapor mole fraction from 0 to 1, without units |
| `t0` | number or one cell with a number | K | starting temperature | finite start temperature with `0 < t0 < fluid.t_crit`, in K |
| `rho_l0` | number or one cell with a number | mol/m³ | starting liquid density | finite liquid start density > 0 mol/m³ |
| `vapor_start` | number or one cell with a number | none | start the search from the vapor side | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: A `QualityFlash`: `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).
- **Errors:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). Endpoint state errors also pass through. Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Solves saturation at pressure, then combines the two states by their mole fractions.

### `flash_trho`

- **In plain words:** Finds whether a given amount of fluid in a fixed space splits into liquid and vapor. It returns mixture properties when a split occurs.

- **Call:** type `=HELMHOLTZ.FLASH_TRHO(fluid, t, rho, rho_l0, vapor_start)` in a cell. Replace each name with a cell, a range or a number. Limits and units: t, rho > 0.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | range, 2 rows of 8 cells | see Limits | the fluid model | a model under the shared fluid rules |
| `t` | number or one cell with a number | K | temperature | finite temperature > 0 K |
| `rho` | number or one cell with a number | mol/m³ | molar density | finite bulk molar density > 0 mol/m³ |
| `rho_l0` | number or one cell with a number | mol/m³ | starting liquid density | finite liquid start density > 0 mol/m³ |
| `vapor_start` | number or one cell with a number | none | start the search from the vapor side | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. The start checks apply even at or above the critical temperature |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: A `DensityFlash::Single` with a `State`, or `TwoPhase` with a quality strictly between 0 and 1 and a `QualityFlash`; units are those of `state` and `flash_tq`.
- **Errors:** A field or input is invalid (`InvalidInput`); a required value is not finite (`NoValue`); or the solver fails to converge to distinct phases (`NoConvergence`). State and quality calculations can also fail. Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Below the critical temperature, solves saturation and compares the bulk density with its endpoints; otherwise evaluates a uniform state.

### `virial_b`

- **In plain words:** Finds the first correction to ideal-gas behavior as density rises. Use it for a gas at low density.

- **Call:** type `=HELMHOLTZ.VIRIAL_B(fluid, t)` in a cell. Replace each name with a cell, a range or a number. Limits and units: t > 0; m^3/mol.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | range, 2 rows of 8 cells | see Limits | the fluid model | a model under the shared fluid rules |
| `t` | number or one cell with a number | K | temperature | finite temperature > 0 K |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: Second virial coefficient in m³/mol; either sign is allowed.
- **Errors:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through. Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** in the Quick start, `=HELMHOLTZ.VIRIAL_B(fluid, 300)` shows `0.00000000000` (a test runs it).
- **Method:** Evaluates the first residual density derivative at zero density and divides by the reference density.

### `virial_c`

- **In plain words:** Finds the next correction to ideal-gas behavior at low density. Use it when the first correction alone is not enough.

- **Call:** type `=HELMHOLTZ.VIRIAL_C(fluid, t)` in a cell. Replace each name with a cell, a range or a number. Limits and units: t > 0; m^6/mol^2.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | range, 2 rows of 8 cells | see Limits | the fluid model | a model under the shared fluid rules |
| `t` | number or one cell with a number | K | temperature | finite temperature > 0 K |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: Third virial coefficient in m⁶/mol²; either sign is allowed.
- **Errors:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through. Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Evaluates the second residual density derivative at zero density and divides by the squared reference density.

### `boyle_temperature`

- **In plain words:** Finds a temperature where the first low-density correction to ideal-gas behavior is zero. Use it to locate a Boyle temperature within your chosen limits.

- **Call:** type `=HELMHOLTZ.BOYLE_TEMPERATURE(fluid, t_lo, t_hi)` in a cell. Replace each name with a cell, a range or a number. Limits and units: 0 < t_lo < t_hi brackets the target.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | range, 2 rows of 8 cells | see Limits | the fluid model | a model under the shared fluid rules; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint |
| `t_lo` | number or one cell with a number | K | lower end of the search range | see the Method line |
| `t_hi` | number or one cell with a number | K | upper end of the search range | see the Method line |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: A root temperature in K within the bracket; the interval can contain more than one root.
- **Errors:** A field or endpoint is invalid (`InvalidInput`), the endpoint signs agree without a zero, or a required value is not finite (`NoValue`). Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.

### `virial_b_dt`

- **In plain words:** Finds how the first low-density gas correction changes with temperature. Use it to study temperature effects in a dilute gas.

- **Call:** type `=HELMHOLTZ.VIRIAL_B_DT(fluid, t)` in a cell. Replace each name with a cell, a range or a number. Limits and units: t > 0; m^3/(mol K).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | range, 2 rows of 8 cells | see Limits | the fluid model | a model under the shared fluid rules |
| `t` | number or one cell with a number | K | temperature | finite temperature > 0 K |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: Temperature derivative of the second virial coefficient in m³/(mol K).
- **Errors:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through. Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Uses the mixed residual derivative at zero density and changes from reduced to physical temperature.

### `joule_thomson_zero_density`

- **In plain words:** Finds whether a very dilute gas cools or warms during a pressure drop at fixed enthalpy. Use it for the limit as gas density approaches zero.

- **Call:** type `=HELMHOLTZ.JOULE_THOMSON_ZERO_DENSITY(fluid, t)` in a cell. Replace each name with a cell, a range or a number. Limits and units: t > 0; K/Pa.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | range, 2 rows of 8 cells | see Limits | the fluid model | a model under the shared fluid rules |
| `t` | number or one cell with a number | K | temperature | finite temperature > 0 K |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: Limiting Joule-Thomson coefficient in K/Pa.
- **Errors:** A fluid field or temperature is invalid (`InvalidInput`), or a required value is not finite (`NoValue`); energy errors pass through. Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Combines the second virial coefficient and its temperature derivative with the ideal-gas heat capacity.

### `joule_thomson_inversion_zero_density`

- **In plain words:** Finds where a very dilute gas changes between cooling and warming during a pressure drop. Use it to locate this change within a temperature interval.

- **Call:** type `=HELMHOLTZ.JOULE_THOMSON_INVERSION_ZERO_DENSITY(fluid, t_lo, t_hi)` in a cell. Replace each name with a cell, a range or a number. Limits and units: 0 < t_lo < t_hi brackets the target.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fluid` | range, 2 rows of 8 cells | see Limits | the fluid model | a model under the shared fluid rules; `t_lo`, `t_hi`: finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint |
| `t_lo` | number or one cell with a number | K | lower end of the search range | see the Method line |
| `t_hi` | number or one cell with a number | K | upper end of the search range | see the Method line |

- **Result:** a row of numbers. One value fills one cell. Several values spill across the cells to the right. Meaning: A root temperature in K within the bracket; the interval can contain more than one root.
- **Errors:** A field or endpoint is invalid (`InvalidInput`), the endpoint signs agree without a zero, or a required value is not finite (`NoValue`). Excel shows `#NUM!` for invalid input (`InvalidInput`). Excel shows `#VALUE!` for every other failure (`NoValue`, `NoConvergence`). Point at the cell to read the message, then correct the argument that it names.
- **Example:** no printed result is shown here, because no program run of this formula is checked by the gate. The Quick start shows cells of the same kind.
- **Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.

Not in this language: Derivs::plus, Derivs::to_array, Derivs::zero, Float::abs, Float::exp, Float::exp_m1, Float::from_f64, Float::from_u32, Float::is_finite, Float::ln, Float::ln_1p, Float::mul_add, Float::powf, Float::powi, Float::sqrt, Float::to_f64, Fluid::check, Ideal::check, Residual::check, State::to_array, StateDerived::to_array, ancillary_liquid_density_batch, surface_tension_batch, batch_kernel, gerg_terms, reducing_gerg, reducing_lj, mixture_alpha, departure, mixture_alpha_departure

The batch functions are in the Rust library only.

## Errors

A failure of the Rust core becomes an Excel error cell.

| Excel error | Cause | What to correct |
|---|---|---|
| `#NUM!` | An input is invalid: for example `t` is negative, or `t` is above `t_crit`. | Read the message and fix the argument that it names. |
| `#VALUE!` | Every other failure: no value exists, a solver did not converge, or `phase` is not 0, 1 or 2. | Change the starting values or the search range, or fix `phase`. |

The message is the text that Excel shows when you point at the cell. An exception that is not a numerical failure is not changed.

## Number types

- Every argument is a number (a double) or a range of numbers.
- The Office add-in and the XLL use double precision only. They have no single-precision form.
- A range is a list of rows. The code flattens it into the slots of the wrapper.

## Accuracy

The add-in calls the same Rust core as the other languages, through WebAssembly. The replay test runs every double-precision line of the Rust test data through the add-in code. It compares the bits of each result or the mapped error. The largest difference is none: all bits are equal. How well a model fits a real substance depends on your coefficients.

### `melting_pressure`

- **In plain words:** Finds the pressure at which ice of a given form melts at a temperature.

- **Call:** type `=HELMHOLTZ.MELTING_PRESSURE(ice, t)` in a cell. Limits and units: Ice Ih 251.165 to 273.16 K; III 251.165 to 256.164; V 256.164 to 273.31; VI 273.31 to 355; VII 355 to 715; result in Pa.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ice` | whole number | - | ice form: 0 Ih, 1 III, 2 V, 3 VI, 4 VII | 0 to 4, whole |
| `t` | number or one cell with a number | K | temperature | inside the range of the ice form (see `melting_range`) |

- **Result:** Melting pressure in Pa (IAPWS R14-08).
- **Errors:** invalid input gives `#NUM!`; a bad ice form number gives `#VALUE!`. Point at the cell to read the message.
- **Example:** `=HELMHOLTZ.MELTING_PRESSURE(0, 260)` gives 138268113.0022179 (Pa).
- **Method:** Evaluates Eq. (1) to (5) of IAPWS R14-08(2011) for the ice form.

### `melting_range`

- **In plain words:** Gives the temperature range in which the melting curve of an ice form is valid.

- **Call:** type `=HELMHOLTZ.MELTING_RANGE(ice)` in a cell. Limits and units: row lo, hi in K.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ice` | whole number | - | ice form: 0 Ih, 1 III, 2 V, 3 VI, 4 VII | 0 to 4, whole |

- **Result:** A row: lowest and highest temperature in K.
- **Errors:** invalid input gives `#NUM!`; a bad ice form number gives `#VALUE!`. Point at the cell to read the message.
- **Example:** `=HELMHOLTZ.MELTING_RANGE(3)` gives 273.31 and 355 (two cells) (K).
- **Method:** Reads the range from Section 3 of IAPWS R14-08(2011).

### `sublimation_pressure`

- **In plain words:** Finds the pressure at which ice Ih turns to vapor at a temperature.

- **Call:** type `=HELMHOLTZ.SUBLIMATION_PRESSURE(t)` in a cell. Limits and units: 50 <= t <= 273.16 K; result in Pa.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | number or one cell with a number | K | temperature | 50 K to 273.16 K |

- **Result:** Sublimation pressure in Pa (IAPWS R14-08).
- **Errors:** invalid input gives `#NUM!`; a bad ice form number gives `#VALUE!`. Point at the cell to read the message.
- **Example:** `=HELMHOLTZ.SUBLIMATION_PRESSURE(250)` gives 76.01266951024644 (Pa).
- **Method:** Evaluates Eq. (6) of IAPWS R14-08(2011).

### `water_viscosity`

- **In plain words:** Finds the viscosity of water, without the critical enhancement.

- **Call:** type `=HELMHOLTZ.WATER_VISCOSITY(t, rho)` in a cell. Limits and units: K, kg/m^3; t > 0, rho >= 0; result in Pa s.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | number or one cell with a number | K | temperature | finite, > 0 |
| `rho` | number or one cell with a number | kg/m³ | mass density | finite, >= 0 |

- **Result:** Viscosity in Pa s (IAPWS R12-08). The caller checks the validity region.
- **Errors:** invalid input gives `#NUM!`; a bad ice form number gives `#VALUE!`. Point at the cell to read the message.
- **Example:** `=HELMHOLTZ.WATER_VISCOSITY(298.15, 998)` gives 0.0008897351001498009 (Pa s).
- **Method:** Evaluates the IAPWS R12-08 correlation with no critical enhancement.

### `water_viscosity_enhanced`

- **In plain words:** Finds the viscosity of water, with the critical enhancement.

- **Call:** type `=HELMHOLTZ.WATER_VISCOSITY_ENHANCED(t, rho, drho_dp, drho_dp_ref)` in a cell. Limits and units: K, kg/m^3, kg/(m^3 Pa); result in Pa s.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | number or one cell with a number | K | temperature | finite, > 0 |
| `rho` | number or one cell with a number | kg/m³ | mass density | finite, >= 0 |
| `drho_dp` | number or one cell with a number | kg/(m³ Pa) | derivative of density with pressure at the state | finite, >= 0 |
| `drho_dp_ref` | number or one cell with a number | kg/(m³ Pa) | same derivative at 970.644 K at the same density | finite, >= 0 |

- **Result:** Viscosity in Pa s (IAPWS R12-08).
- **Errors:** invalid input gives `#NUM!`; a bad ice form number gives `#VALUE!`. Point at the cell to read the message.
- **Example:** `=HELMHOLTZ.WATER_VISCOSITY_ENHANCED(298.15, 998, 0, 0)` gives 0.0008897351001498009 (Pa s).
- **Method:** Adds the critical enhancement factor to the base viscosity.

### `water_conductivity`

- **In plain words:** Finds the thermal conductivity of water, without the critical enhancement.

- **Call:** type `=HELMHOLTZ.WATER_CONDUCTIVITY(t, rho)` in a cell. Limits and units: K, kg/m^3; t > 0, rho >= 0; result in W/(m K).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | number or one cell with a number | K | temperature | finite, > 0 |
| `rho` | number or one cell with a number | kg/m³ | mass density | finite, >= 0 |

- **Result:** Thermal conductivity in W/(m K) (IAPWS R15-11).
- **Errors:** invalid input gives `#NUM!`; a bad ice form number gives `#VALUE!`. Point at the cell to read the message.
- **Example:** `=HELMHOLTZ.WATER_CONDUCTIVITY(298.15, 998)` gives 0.6077128675880679 (W/(m K)).
- **Method:** Evaluates the IAPWS R15-11 correlation with no critical enhancement.

### `water_conductivity_enhanced`

- **In plain words:** Finds the thermal conductivity of water, with the critical enhancement.

- **Call:** type `=HELMHOLTZ.WATER_CONDUCTIVITY_ENHANCED(t, rho, cp, cv, viscosity, drho_dp, drho_dp_ref)` in a cell. Limits and units: K, kg/m^3, J/(kg K), Pa s; result in W/(m K).
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | number or one cell with a number | K | temperature | finite, > 0 |
| `rho` | number or one cell with a number | kg/m³ | mass density | finite, >= 0 |
| `cp` | number or one cell with a number | J/(kg K) | isobaric heat capacity | finite, > 0 |
| `cv` | number or one cell with a number | J/(kg K) | isochoric heat capacity | finite, > 0 |
| `viscosity` | number or one cell with a number | Pa s | viscosity | finite, > 0 |
| `drho_dp` | number or one cell with a number | kg/(m³ Pa) | derivative of density with pressure at the state | finite, >= 0 |
| `drho_dp_ref` | number or one cell with a number | kg/(m³ Pa) | same derivative at the reference temperature | finite, >= 0 |

- **Result:** Thermal conductivity in W/(m K) (IAPWS R15-11).
- **Errors:** invalid input gives `#NUM!`; a bad ice form number gives `#VALUE!`. Point at the cell to read the message.
- **Example:** `=HELMHOLTZ.WATER_CONDUCTIVITY_ENHANCED(298.15, 998, 4200, 4000, 0.001, 0, 0)` gives 0.6077128675880679 (W/(m K)).
- **Method:** Adds the critical enhancement to the base conductivity.

## Uncertainty

This section is optional. Existing formulas do not change: the plain functions keep their names, arguments, errors and results.

To carry the standard deviation of a measured temperature, use the function with `_U` at the end. The same name cannot work, because a cell holds one number and the uncertain result has three parts. The arguments are the inputs in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.

Plain formula and `_U` formula, side by side:

| Plain | Uncertain |
|---|---|
| `=HELMHOLTZ.ANCILLARY_PRESSURE(fit, 300, 1E6, 290)` | `=HELMHOLTZ.ANCILLARY_PRESSURE_U(fit, 300, 1E6, 290, 0, 0, 0, 0.5)` |

The result is a row: value, std_dev, note. The value has the same bits as the plain result. The std_dev has the unit of the result. The note cell is empty, or it holds the text `near_limit: t` when `t` plus or minus 2 standard deviations leaves its range (the full result is still given). The core library carries the deviation of `t` only: a deviation other than 0 for another input gives `#VALUE!` with the input name in the message. A std_dev that is negative, infinite or NaN gives `#NUM!` and the message names std_dev. An output that is unavailable (a jump at a seam) gives `#N/A` with the reason, because these functions have one output.

| Plain | Uncertain |
|---|---|
| `HELMHOLTZ.ANCILLARY_PRESSURE` | `HELMHOLTZ.ANCILLARY_PRESSURE_U` |
| `HELMHOLTZ.ANCILLARY_LIQUID_DENSITY` | `HELMHOLTZ.ANCILLARY_LIQUID_DENSITY_U` |
| `HELMHOLTZ.ANCILLARY_VAPOR_DENSITY` | `HELMHOLTZ.ANCILLARY_VAPOR_DENSITY_U` |
| `HELMHOLTZ.SURFACE_TENSION` | `HELMHOLTZ.SURFACE_TENSION_U` |
| `HELMHOLTZ.SURFACE_TENSION_DT` | `HELMHOLTZ.SURFACE_TENSION_DT_U` |
| `HELMHOLTZ.ANCILLARY_PRESSURE_DT` | `HELMHOLTZ.ANCILLARY_PRESSURE_DT_U` |
| `HELMHOLTZ.ANCILLARY_LIQUID_DENSITY_DT` | `HELMHOLTZ.ANCILLARY_LIQUID_DENSITY_DT_U` |
| `HELMHOLTZ.ANCILLARY_VAPOR_DENSITY_DT` | `HELMHOLTZ.ANCILLARY_VAPOR_DENSITY_DT_U` |

The standard deviation arguments after the plain inputs are, in order: `terms_sd`, `t_crit_sd`, the critical-value deviation (`p_crit_sd` or `rho_crit_sd`, absent for the surface tension functions) and `t_sd`.

The seven ordinary-water functions (`water_viscosity`, `water_viscosity_enhanced`, `water_conductivity`, `water_conductivity_enhanced`, `melting_pressure`, `melting_range` and `sublimation_pressure`) have no `_U` form here, because the wasm module has no uncertain form of them.

## Release notes

Newest first. The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-helmholtz/blob/main/CHANGELOG.md).

- **0.1.1:** the Excel add-in and the XLL are not released. They are in the repository only. Build them from a checkout as shown above.
- **0.1.0:** the Rust library came first. Excel is not part of it.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-helmholtz/issues).

## Technical notes

The add-in ships no real-fluid data: a fluid is a range of caller cells, as in the other bindings. The XLL chain is on [the XLL page](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/excel-xll.md).

### How it works

- One shared runtime page (`excel/src/functions.html`) loads the wasm module and associates every function.
- `excel/generated/functions.json` is generated from the JSDoc of `excel/src/functions.ts`; the gate checks it. The JSDoc holds the full text of each argument. Each name is the id in that file.
- The functions in `excel/src/functions.ts` call the f64 API of `wasm/js/helmholtz.js`, which calls the Rust core through the module in `wasm/`. `excel/src/engine.ts` holds the loaded module and the error mapping.
- Excel arguments are numbers and ranges (arrays of rows).
- The status of the wasm wrapper decides the error: invalid input gives `#NUM!`, every other failure gives `#VALUE!`.

### Lint and tests

The gate (`tools/gate.sh`) runs these Excel steps; each prints SKIPPED when its tool is missing:

- `functions.json` equals the output of the generator (`functions-json --check`).
- `tsc --strict --noEmit` of the sources and tests.
- `eslint` (typescript-eslint strict) and `prettier --check`.
- The manifest check.
- Every `excel/tests/*.test.ts` under `node --test` over the wasm module. No Excel is needed. `excel/tests/docs.test.ts` keeps the Quick start blocks equal to the example and its output.
- The add-in build.

The host tools are installed once outside the checkout:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

The gate never runs `npm install`. An exception to a lint rule is only `// eslint-disable-next-line <rule> -- <reason>`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
