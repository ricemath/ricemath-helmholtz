# Excel add-in (Office.js custom functions)

## Status

Nothing is published: no AppSource listing and no npm package.
The add-in in `excel/` is built and checked from the checkout only.
The XLL chain (`excel-xll/`, native C add-in) follows as separate work.
The add-in ships no real-fluid data: a fluid is a range of caller cells, as in the other bindings.

## Functions

The namespace is `HELMHOLTZ`. Every function uses double precision only (the f64 API of the wasm wrapper).
Each name is the id in `excel/generated/functions.json`. Arguments follow the Rust function, with the
fluid or the term list first. Ranges are the input rules of the Rust core; a violation gives `#NUM!`.

Shared argument types:

- `fluid`: a range of two rows of eight cells (the 16 slots of the wasm wrapper). Constants are finite and
  > 0, `rho_max > rho_crit`; units K, mol/m^3, J/(mol K), kg/mol, Pa.
- `terms`, `fit`, `pressure`, `liquid`, `vapor`: a range with one term per row. Ancillary rows are `n, t` with
  `n` finite and `t` finite and > 0.
- Temperatures are in K, pressures in Pa, densities in mol/m^3. `delta` and `tau` are reduced and finite;
  `tau > 0`.
- A function that returns several values returns one row (a spill range in Excel).

| Excel name | Arguments | Rust function |
|---|---|---|
| `HELMHOLTZ.ANCILLARY_PRESSURE` | `terms, t_crit, p_crit, t`; K, Pa; 0 < t <= t_crit | `ancillary::ancillary_pressure` |
| `HELMHOLTZ.ANCILLARY_LIQUID_DENSITY` | `terms, t_crit, rho_crit, t`; K, mol/m^3; 0 < t <= t_crit | `ancillary::ancillary_liquid_density` |
| `HELMHOLTZ.ANCILLARY_VAPOR_DENSITY` | `terms, t_crit, rho_crit, t`; K, mol/m^3; 0 < t <= t_crit | `ancillary::ancillary_vapor_density` |
| `HELMHOLTZ.SURFACE_TENSION` | `terms, t_crit, t`; `n` in N/m; K; 0 < t <= t_crit | `ancillary::surface_tension` |
| `HELMHOLTZ.SURFACE_TENSION_DT` | `terms, t_crit, t`; N/(m K) result | `ancillary::surface_tension_dt` |
| `HELMHOLTZ.ANCILLARY_PRESSURE_DT` | `terms, t_crit, p_crit, t`; Pa/K result | `ancillary::ancillary_pressure_dt` |
| `HELMHOLTZ.ANCILLARY_LIQUID_DENSITY_DT` | `terms, t_crit, rho_crit, t`; mol/(m^3 K) result | `ancillary::ancillary_liquid_density_dt` |
| `HELMHOLTZ.ANCILLARY_VAPOR_DENSITY_DT` | `terms, t_crit, rho_crit, t`; mol/(m^3 K) result | `ancillary::ancillary_vapor_density_dt` |
| `HELMHOLTZ.ALPHA0` | `ideal, delta, tau`; delta > 0; row a, a_d, a_t, a_dd, a_dt, a_tt | `ideal::alpha0` |
| `HELMHOLTZ.SINH_COSH_TERMS` | `sinh, cosh, tau`; rows v, theta; theta > 0 | `ideal::sinh_cosh_terms` |
| `HELMHOLTZ.POWER_TERMS` | `terms, delta, tau`; rows n, d, t, l, gamma; delta >= 0 | `residual::power_terms` |
| `HELMHOLTZ.GAUSS_TERMS` | `terms, delta, tau`; rows n, d, t, eta, beta, gamma, epsilon | `residual::gauss_terms` |
| `HELMHOLTZ.NONANALYTIC_TERMS` | `terms, delta, tau`; rows n, a, b, beta, A, B, C, D | `residual::nonanalytic_terms` |
| `HELMHOLTZ.ALPHAR` | `res, delta, tau`; the three term counts, then the rows | `residual::alphar` |
| `HELMHOLTZ.DOUBLE_EXP_TERMS` | `terms, delta, tau`; rows n, d, t, ld, gd, lt, gt | `residual::double_exp_terms` |
| `HELMHOLTZ.DENSITY_PT` | `fluid, p, t, phase`; p, t > 0; phase 0 liquid, 1 vapor, 2 stable | `density::density_pt` |
| `HELMHOLTZ.SPINODAL_DENSITIES` | `fluid, t`; t > 0 | `density::spinodal_densities` |
| `HELMHOLTZ.SATURATION_P` | `fluid, p, t0, rho_l0, vapor_start`; 0 < p < p_crit | `saturation_p::saturation_p` |
| `HELMHOLTZ.ANCILLARY_TEMPERATURE` | `terms, t_crit, p_crit, t_min, p`; 0 < t_min < t_crit, 0 < p < p_crit | `saturation_p::ancillary_temperature` |
| `HELMHOLTZ.SATURATION_P_FROM_ANCILLARY` | `fluid, pressure, liquid, vapor, t_min, p`; 0 < p < p_crit | `saturation_p::saturation_p_from_ancillary` |
| `HELMHOLTZ.STATE_DERIVED` | `fluid, t, rho`; t, rho > 0 | `state::state_derived` |
| `HELMHOLTZ.STATE` | `fluid, t, rho`; t, rho > 0; row p, z, u, h, s, a, g, cv, cp, w, dp_drho, dp_dt, ln_phi | `state::state` |
| `HELMHOLTZ.VAPORIZATION` | `fluid, t, rho_l0, rho_v0`; 0 < t < t_crit, 0 < rho_v0 < rho_l0 | `saturation::vaporization` |
| `HELMHOLTZ.SATURATION_SLOPES` | `fluid, t, liquid0, vapor0`; 0 < t < t_crit, 0 < vapor0 < liquid0 | `saturation::saturation_slopes` |
| `HELMHOLTZ.SATURATION_T` | `fluid, t, rho_l0, vapor_start`; 0 < t < t_crit | `saturation::saturation_t` |
| `HELMHOLTZ.FLASH_PT` | `fluid, p, t`; p, t > 0 | `flash::flash_pt` |
| `HELMHOLTZ.FLASH_PH` | `fluid, p, h, t_lo, t_hi`; J/mol; 0 < t_lo < t_hi brackets the target | `flash::flash_ph` |
| `HELMHOLTZ.FLASH_PS` | `fluid, p, s, t_lo, t_hi`; J/(mol K); 0 < t_lo < t_hi brackets the target | `flash::flash_ps` |
| `HELMHOLTZ.FLASH_TQ` | `fluid, t, quality, rho_l0, vapor_start`; quality in [0, 1]; 0 < t < t_crit | `flash::flash_tq` |
| `HELMHOLTZ.FLASH_PQ` | `fluid, p, quality, t0, rho_l0, vapor_start`; quality in [0, 1]; 0 < p < p_crit | `flash::flash_pq` |
| `HELMHOLTZ.FLASH_TRHO` | `fluid, t, rho, rho_l0, vapor_start`; t, rho > 0 | `flash::flash_trho` |
| `HELMHOLTZ.VIRIAL_B` | `fluid, t`; t > 0; m^3/mol | `virial::virial_b` |
| `HELMHOLTZ.VIRIAL_C` | `fluid, t`; t > 0; m^6/mol^2 | `virial::virial_c` |
| `HELMHOLTZ.BOYLE_TEMPERATURE` | `fluid, t_lo, t_hi`; 0 < t_lo < t_hi brackets the target | `virial::boyle_temperature` |
| `HELMHOLTZ.VIRIAL_B_DT` | `fluid, t`; t > 0; m^3/(mol K) | `virial::virial_b_dt` |
| `HELMHOLTZ.JOULE_THOMSON_ZERO_DENSITY` | `fluid, t`; t > 0; K/Pa | `virial::joule_thomson_zero_density` |
| `HELMHOLTZ.JOULE_THOMSON_INVERSION_ZERO_DENSITY` | `fluid, t_lo, t_hi`; 0 < t_lo < t_hi brackets the target | `virial::joule_thomson_inversion_zero_density` |

The JSDoc of `excel/src/functions.ts` holds the full text of each argument; `functions.json` is generated from it.

## Errors

A failure of the Rust core becomes an Excel error. The status of the wasm wrapper decides:

| Wrapper status | Excel error |
|---|---|
| invalid input, no value | `#NUM!` |
| every other failure | `#VALUE!` |

A `phase` that is not 0, 1 or 2 gives `#VALUE!`. The message of the wrapper error is the text that Excel
shows when the user points at the cell. An exception that is not a numerical failure is not changed.

## How it works

- One shared runtime page (`excel/src/functions.html`) loads the wasm module and associates every function.
- `excel/generated/functions.json` is generated from the JSDoc of `excel/src/functions.ts`; the gate checks it.
- The functions in `excel/src/functions.ts` call the f64 API of `wasm/js/helmholtz.js`, which calls the Rust
  core through the module in `wasm/`. `excel/src/engine.ts` holds the loaded module and the error mapping.
- Excel arguments are numbers and ranges (arrays of rows). The code flattens a range into the slot list of the wrapper.

## Build and sideload

Owner steps. The gate does not run them, and they need Excel.

1. Build the module and the add-in files from the checkout root:
   `node excel/tools/addin.mjs build target/excel/dist`
2. Serve `target/excel/dist` over HTTPS on `localhost:3000` with a certificate that your machine trusts.
3. In Excel choose Insert > Add-ins > Upload My Add-in and select the manifest.
4. Optional: run the online `office-addin-manifest validate` on the manifest.

The URLs in `excel/manifest.xml` are placeholders. Replace them with your own host before a real use.

## Lint and tests

The gate (`tools/gate.sh`) runs these Excel steps; each prints SKIPPED when its tool is missing:

- `functions.json` equals the output of the generator (`functions-json --check`).
- `tsc --strict --noEmit` of the sources and tests.
- `eslint` (typescript-eslint strict) and `prettier --check`.
- The manifest check.
- Every `excel/tests/*.test.ts` under `node --test` over the wasm module. No Excel is needed.
- The add-in build.

The host tools are installed once outside the checkout:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

The gate never runs `npm install`. An exception to a lint rule is only
`// eslint-disable-next-line <rule> -- <reason>`.

## Example

Run it from the checkout root with the wasm module (the gate builds it as `target/wasm/helmholtz.wasm`):

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/helmholtz.wasm
```

It shows seven cells as an Excel user sees them: five values with 12 significant digits, then two error cells
with the hover message. The coefficients are made up. `excel/tests/docs.test.ts` keeps this block equal to the output.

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

The source of `excel/examples/example.ts`:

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
