import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/helmholtz.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";
import { decode, encode, readResults, readTable } from "./lib/fixtures.ts";

const resultsPath = process.env.RICEMATH_HELMHOLTZ_RESULTS;
assert.ok(resultsPath, "RICEMATH_HELMHOLTZ_RESULTS must name the native results file");
const wasmPath = process.env.RICEMATH_HELMHOLTZ_WASM;
assert.ok(wasmPath, "RICEMATH_HELMHOLTZ_WASM must name the wasm module");
const loaded = await load(await readFile(wasmPath));
setEngine(loaded);
const rows = await readResults(resultsPath);

type Value = number | number[][];
type Replay = (args: number[]) => Value;
function n(args: number[], index: number): number {
  const value = args[index];
  assert.ok(value !== undefined, `missing argument ${String(index)}`);
  return value;
}
function range(args: number[], start = 0, end = args.length): number[][] {
  return [args.slice(start, end)];
}
function record(tail: number, invoke: (slots: number[][], rest: number[]) => Value): Replay {
  return (args): Value => invoke(range(args, 0, -tail), args.slice(-tail));
}
const bindings: Readonly<Record<string, Replay>> = {
  alpha0: record(2, (r, a): Value => f.alpha0(r, n(a, 0), n(a, 1))),
  alphar: record(2, (r, a): Value => f.alphar(r, n(a, 0), n(a, 1))),
  power_terms: (a): Value => f.power_terms(range(a, 2), n(a, 0), n(a, 1)),
  gauss_terms: (a): Value => f.gauss_terms(range(a, 2), n(a, 0), n(a, 1)),
  nonanalytic_terms: (a): Value => f.nonanalytic_terms(range(a, 2), n(a, 0), n(a, 1)),
  ancillary_pressure: (a): Value => f.ancillary_pressure(range(a, 3), n(a, 0), n(a, 1), n(a, 2)),
  ancillary_liquid_density: (a): Value =>
    f.ancillary_liquid_density(range(a, 3), n(a, 0), n(a, 1), n(a, 2)),
  ancillary_vapor_density: (a): Value =>
    f.ancillary_vapor_density(range(a, 3), n(a, 0), n(a, 1), n(a, 2)),
  density_pt: record(3, (r, a): Value => f.density_pt(r, n(a, 0), n(a, 1), n(a, 2))),
  saturation_p: record(4, (r, a): Value => f.saturation_p(r, n(a, 0), n(a, 1), n(a, 2), n(a, 3))),
  surface_tension: (a): Value => f.surface_tension(range(a, 2), n(a, 0), n(a, 1)),
  surface_tension_dt: (a): Value => f.surface_tension_dt(range(a, 2), n(a, 0), n(a, 1)),
  ancillary_pressure_dt: (a): Value =>
    f.ancillary_pressure_dt(range(a, 3), n(a, 0), n(a, 1), n(a, 2)),
  ancillary_liquid_density_dt: (a): Value =>
    f.ancillary_liquid_density_dt(range(a, 3), n(a, 0), n(a, 1), n(a, 2)),
  ancillary_vapor_density_dt: (a): Value =>
    f.ancillary_vapor_density_dt(range(a, 3), n(a, 0), n(a, 1), n(a, 2)),
  sinh_cosh_terms: (a): Value => {
    const end = 2 + 2 * n(a, 1);
    return f.sinh_cosh_terms(range(a, 2, end), range(a, end), n(a, 0));
  },
  double_exp_terms: (a): Value => f.double_exp_terms(range(a, 2), n(a, 0), n(a, 1)),
  spinodal_densities: record(1, (r, a): Value => f.spinodal_densities(r, n(a, 0))),
  ancillary_temperature: (a): Value =>
    f.ancillary_temperature(range(a, 4), n(a, 0), n(a, 1), n(a, 2), n(a, 3)),
  saturation_p_from_ancillary: (a): Value => {
    const idealEnd = 13 + 2 * (n(a, 11) + n(a, 12));
    const fluidEnd =
      idealEnd + 3 + 5 * n(a, idealEnd) + 7 * n(a, idealEnd + 1) + 8 * n(a, idealEnd + 2);
    const pressureEnd = fluidEnd + 3 + 2 * n(a, fluidEnd + 2);
    const liquidEnd = pressureEnd + 1 + 2 * n(a, pressureEnd);
    return f.saturation_p_from_ancillary(
      range(a, 0, fluidEnd),
      range(a, fluidEnd + 3, pressureEnd),
      range(a, pressureEnd + 1, liquidEnd),
      range(a, liquidEnd),
      n(a, fluidEnd),
      n(a, fluidEnd + 1),
    );
  },
  state_derived: record(2, (r, a): Value => f.state_derived(r, n(a, 0), n(a, 1))),
};

await test("Given native results, when bound functions replay, then every bit or Excel error matches", async (context): Promise<void> => {
  const tables = new Map<string, string[][]>();
  for (const row of rows) {
    if (!tables.has(row.table)) tables.set(row.table, await readTable(row.table));
  }
  assert.equal((await readTable("fixtures/cases")).length, 43);
  const seen = new Set<string>();
  const unbound = new Map<string, number>();
  let replayed = 0;
  for (const row of rows) {
    const name = loaded.functionNames[row.functionId];
    assert.ok(name);
    assert.equal(tables.get(row.table)?.[row.line - 1]?.[0], name, row.label);
    const invoke = bindings[name];
    if (!invoke) {
      unbound.set(name, (unbound.get(name) ?? 0) + 1);
      continue;
    }
    seen.add(name);
    if (row.status === 0) {
      const value = invoke(row.args);
      assert.equal(encode(typeof value === "number" ? [value] : value.flat()), row.bits, row.label);
    } else {
      const kind = row.status & 255;
      const code = kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!";
      assert.throws(
        (): Value => invoke(row.args),
        (error: unknown): boolean =>
          error instanceof Error &&
          error.name === code &&
          (row.field === "-" || error.message.includes(row.field)),
        row.label,
      );
    }
    replayed++;
  }
  assert.deepEqual([...seen].sort(), Object.keys(bindings).sort());
  context.diagnostic(
    `Excel replay: ${String(replayed)} f64 lines with equal bits or mapped errors`,
  );
  context.diagnostic(`Unbound: ${JSON.stringify(Object.fromEntries(unbound))}`);
});

await test("Given bit fields, when decoded, then none stays empty and signed zero survives", (): void => {
  assert.deepEqual(decode("-"), []);
  assert.ok(Object.is(decode(encode([-0]))[0], -0));
  assert.throws((): number[] => decode("invalid"));
});

await test("Given an invalid phase, when density is requested, then VALUE precedes engine calls", (): void => {
  for (const phase of [NaN, Infinity, -1, 0.5, 3, 2 ** 53]) {
    assert.throws((): number => f.density_pt([], 1, 1, phase), { name: "#VALUE!" });
  }
  assert.ok(Object.isFrozen(f.PHASE));
});
