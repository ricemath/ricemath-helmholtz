import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/helmholtz.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";
import { readResults } from "./lib/fixtures.ts";
const wasmPath = process.env.RICEMATH_HELMHOLTZ_WASM;
const resultsPath = process.env.RICEMATH_HELMHOLTZ_RESULTS;
assert.ok(wasmPath && resultsPath, "wasm and native results paths are required");
const loaded = await load(await readFile(wasmPath));
setEngine(loaded);
const rows = await readResults(resultsPath);
const source = rows.find(
  (r): boolean => loaded.functionNames[r.functionId] === "saturation_t" && r.status === 0,
);
assert.ok(source, "a successful saturation_t row supplies the fluid slots");
const fluid = source.args.slice(0, -3);
const table = [fluid.slice(0, 8), fluid.slice(8)];
const t = source.args[fluid.length] ?? Number.NaN;

await test("Given the fluid slots and reducing start, when CRITICAL_POINT runs, then its row equals criticalPoint", (): void => {
  const t0 = fluid[0] ?? Number.NaN;
  const rho0 = fluid[1] ?? Number.NaN;
  const actual = f.critical_point(table, t0, rho0);
  const expected = loaded.f64.criticalPoint(fluid, t0, rho0);
  assert.deepEqual(actual, [[expected.t, expected.rho, expected.p, expected.iterations]]);
});

await test("Given a valid temperature, when SATURATION_T_FROM_SPINODAL runs, then its row equals the wasm member", (): void => {
  const spinodal = loaded.f64.saturationTFromSpinodal(fluid, t);
  assert.deepEqual(f.saturation_t_from_spinodal(table, t), [
    [spinodal.p, spinodal.rho_l, spinodal.rho_v, spinodal.iterations],
  ]);
});

await test("Given an invalid temperature, when SATURATION_T_FROM_SPINODAL runs, then Excel returns NUM", (): void => {
  assert.throws(() => f.saturation_t_from_spinodal(table, Number.NaN), { name: "#NUM!" });
});
