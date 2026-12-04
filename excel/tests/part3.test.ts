import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/helmholtz.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";
import { encode, readResults } from "./lib/fixtures.ts";

const wasmPath = process.env.RICEMATH_HELMHOLTZ_WASM;
const resultsPath = process.env.RICEMATH_HELMHOLTZ_RESULTS;
assert.ok(wasmPath && resultsPath, "wasm and native results paths are required");
const loaded = await load(await readFile(wasmPath));
setEngine(loaded);
const rows = await readResults(resultsPath);
const members = [
  ["state", "state", 2],
  ["vaporization", "vaporization", 3],
  ["saturation_slopes", "saturationSlopes", 3],
  ["saturation_t", "saturationT", 3],
  ["flash_pt", "flashPt", 2],
  ["flash_ph", "flashPh", 4],
  ["flash_ps", "flashPs", 4],
  ["flash_tq", "flashTq", 4],
  ["flash_pq", "flashPq", 5],
  ["flash_trho", "flashTrho", 4],
  ["virial_b", "virialB", 1],
  ["virial_c", "virialC", 1],
  ["boyle_temperature", "boyleTemperature", 2],
  ["virial_b_dt", "virialBDt", 1],
  ["joule_thomson_zero_density", "jouleThomsonZeroDensity", 1],
  ["joule_thomson_inversion_zero_density", "jouleThomsonInversionZeroDensity", 2],
] as const;
type Custom = (fluid: number[][], ...args: number[]) => number | number[][];
type Member = (fluid: number[], ...args: number[]) => unknown;
const custom = f as unknown as Readonly<Record<string, Custom>>;
const wrapper = loaded.f64 as unknown as Readonly<Record<string, Member>>;

function slots(value: unknown): number[] {
  if (typeof value === "number") return [value];
  assert.ok(value !== null && typeof value === "object");
  return Object.values(value).flatMap(slots);
}

for (const [name, member, tail] of members) {
  await test(`Given two valid inputs, when ${name} runs, then its bits equal ${member}`, (): void => {
    const invoke = custom[name];
    const reference = wrapper[member];
    assert.ok(invoke, `missing custom function for ${member}`);
    assert.ok(reference);
    const seen = new Set<string>();
    for (const row of rows) {
      if (loaded.functionNames[row.functionId] !== name || row.status !== 0) continue;
      const key = encode(row.args);
      if (seen.has(key)) continue;
      const fluid = row.args.slice(0, -tail);
      const args = row.args.slice(-tail);
      const actual = invoke([fluid.slice(0, 8), fluid.slice(8)], ...args);
      const expected = slots(reference(fluid, ...args));
      assert.equal(encode(typeof actual === "number" ? [actual] : actual.flat()), encode(expected));
      seen.add(key);
      if (seen.size === 2) break;
    }
    assert.equal(seen.size, 2, `two distinct successful inputs required for ${member}`);
  });
}

for (const name of ["state", "saturation_t", "flash_pt", "virial_b"]) {
  await test(`Given invalid temperature, when ${name} runs, then Excel returns NUM`, (): void => {
    const invoke = custom[name];
    assert.ok(invoke);
    const row = rows.find(
      (r): boolean => loaded.functionNames[r.functionId] === name && r.status === 0,
    );
    assert.ok(row);
    const tail = name === "virial_b" ? 1 : name === "saturation_t" ? 3 : 2;
    const args = row.args.slice(-tail);
    args[name === "flash_pt" ? 1 : 0] = NaN;
    assert.throws(() => invoke([row.args.slice(0, -tail)], ...args), { name: "#NUM!" });
  });
}
