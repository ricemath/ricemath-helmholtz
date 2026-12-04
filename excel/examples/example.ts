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
