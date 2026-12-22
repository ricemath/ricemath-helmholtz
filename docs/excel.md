# ricemath-helmholtz, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/pyth <<cut 1645 chars by kit>>

This library helps you work out how a liquid or gas behaves.
You supply a model, which is a set of numbers and rules for one substance.
The library includes no data for real substances.
Engineers and scientists can use it to plan or check heating and cooling equipment.
For example, you can find the pressure in a closed tank when you know its temperature and how much gas it holds per unit of space.
You can also find when a liquid will boil.
Use a model whose range covers your conditions.

## Install

The Excel binding is in this repository only. It is in no package registry and has no AppSource listing. Build it from a checkout. Excel has two routes. Choose one and load only one at a time, because both use the same `HELMHOLTZ.<NAME>` fu <<cut 13 chars by kit>>

- **Office add-in** (this page, folder `excel/`). It runs in Excel for the web, Mac and Windows where Office add-ins work. It uses a WebAssembly module and needs a local web server. Choose it for most users.
- **XLL** (folder `excel-xll/`). It is a native add-in for 64-bit Excel for Windows only. It needs no web server and calls the C library directly. It is not signed. Choose it for large sheets in Windows desktop Excel. Its install steps are  <<cut 94 chars by kit>>

Both routes use library version 0.1.2 and double precision only. The add-in needs an Excel that supports Office.js custom functions.

Install the Office add-in. These are owner steps: the gate does not run them, and they need Excel.

1. Build the module and the add-in files from the checkout root: `node excel/tools/addin.mjs build target/excel/dist`
2. Serve `target/excel/dist` over HTTPS on `localhost:3000` with a certificate that your machine trusts.
3. In Excel choose Insert > Add-ins > Upload My Add-in and select the manifest.
4. Optional: run the online `office-addin-manifest validate` on the manifest.

The URLs in `excel/manifest.xml` are placeholders. Replace them with your own host before real use. No import line is needed: type `=HELMHOLTZ.` in a cell and the function names appear.

## Quick start

The program below shows seven cells as an Excel user sees them: five values with 12 significant digits, then two error cells with the hover message. It uses made-up coefficients. Run it from the checkout root with the wasm module that the g <<cut 43 chars by kit>>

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
| [`HELMHOLTZ.DOUBLE_EXP_TERMS`](#
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 78673 bytes)
