import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/helmholtz.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const wasmPath = process.env.RICEMATH_HELMHOLTZ_WASM;
assert.ok(wasmPath, "RICEMATH_HELMHOLTZ_WASM must name the wasm module");
setEngine(await load(await readFile(wasmPath)));

// Same synthetic terms as tests/uncertain.rs: not a real-fluid model.
const terms = [
  [-4.0, 1.5],
  [1.25, 2.5],
  [0.75, 1.75],
];
const TC = 250.0;
const XC = 2.0e6;
const zero = [
  [0, 0],
  [0, 0],
  [0, 0],
];
type Plain = (t: number) => number;
type Uncertain = (t: number, u: number) => (number | string)[][];
const pair = (p: Plain, q: Uncertain): [Plain, Uncertain] => [p, q];
const crit: Record<string, [Plain, Uncertain]> = {
  ancillary_pressure: pair(
    (t) => f.ancillary_pressure(terms, TC, XC, t),
    (t, u) => f.ancillary_pressure_u(terms, TC, XC, t, zero, 0, 0, u),
  ),
  ancillary_pressure_dt: pair(
    (t) => f.ancillary_pressure_dt(terms, TC, XC, t),
    (t, u) => f.ancillary_pressure_dt_u(terms, TC, XC, t, zero, 0, 0, u),
  ),
  ancillary_liquid_density: pair(
    (t) => f.ancillary_liquid_density(terms, TC, XC, t),
    (t, u) => f.ancillary_liquid_density_u(terms, TC, XC, t, zero, 0, 0, u),
  ),
  ancillary_liquid_density_dt: pair(
    (t) => f.ancillary_liquid_density_dt(terms, TC, XC, t),
    (t, u) => f.ancillary_liquid_density_dt_u(terms, TC, XC, t, zero, 0, 0, u),
  ),
  ancillary_vapor_density: pair(
    (t) => f.ancillary_vapor_density(terms, TC, XC, t),
    (t, u) => f.ancillary_vapor_density_u(terms, TC, XC, t, zero, 0, 0, u),
  ),
  ancillary_vapor_density_dt: pair(
    (t) => f.ancillary_vapor_density_dt(terms, TC, XC, t),
    (t, u) => f.ancillary_vapor_density_dt_u(terms, TC, XC, t, zero, 0, 0, u),
  ),
  surface_tension: pair(
    (t) => f.surface_tension(terms, TC, t),
    (t, u) => f.surface_tension_u(terms, TC, t, zero, 0, u),
  ),
  surface_tension_dt: pair(
    (t) => f.surface_tension_dt(terms, TC, t),
    (t, u) => f.surface_tension_dt_u(terms, TC, t, zero, 0, u),
  ),
};
const bits = (x: number): bigint => {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, x);
  return view.getBigUint64(0);
};

await test("Given the reference table, when the _U functions run, then value and std_dev agree", async (): Promise<void> => {
  const text = await readFile(
    new URL("../../tests/data/uncertain_reference.tsv", import.meta.url),
    "utf8",
  );
  let rows = 0;
  for (const line of text.split("\n").filter((l): boolean => l.startsWith("anc\t"))) {
    const c = line.split("\t");
    const [name, t, u, want] = [c[1] ?? "", Number(c[2]), Number(c[3]), Number(c[5])];
    const [plain, uncertain] = crit[name] ?? assert.fail(name);
    const row = uncertain(t, u)[0] ?? [];
    assert.equal(row.length, 3, line);
    assert.ok(Math.abs(Number(row[1]) - want) <= 1e-9 * Math.abs(want), line);
    assert.equal(bits(Number(row[0])), bits(plain(t)), line);
    assert.equal(row[2], "", line);
    rows++;
  }
  assert.equal(rows, 48);
});

await test("Given an empty or zero std_dev, when a _U function runs, then std_dev is 0", (): void => {
  for (const [plain, uncertain] of Object.values(crit)) {
    for (const u of [0, null as unknown as number]) {
      const row = uncertain(200, u)[0] ?? [];
      assert.equal(row[1], 0);
      assert.equal(bits(Number(row[0])), bits(plain(200)));
    }
  }
});

await test("Given a bad std_dev or a deviation the core cannot carry, when called, then an error names it", (): void => {
  const [, run] = crit.ancillary_pressure ?? assert.fail("missing");
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws(() => run(200, bad), { message: /std_dev of t/ });
  }
  assert.throws(() => f.ancillary_pressure_u(terms, TC, XC, 200, zero, 1, 0, 0), {
    message: /std_dev of t_crit/,
  });
  assert.throws(() => f.surface_tension_u(terms, TC, 300, zero, 0, 1));
});

await test("Given t near the limit, when a _U function runs, then the note holds the warning", (): void => {
  const [, run] = crit.ancillary_pressure ?? assert.fail("missing");
  const row = run(249.9, 0.2)[0] ?? [];
  assert.equal(row[2], "near_limit: t");
  assert.ok(Number.isFinite(Number(row[0])) && Number.isFinite(Number(row[1])));
});

await test("Given a jump output, when called with a deviation, then the call is an error", (): void => {
  assert.throws(() => f.surface_tension_dt_u([[1.0, 1.5]], TC, TC, [[0, 0]], 0, 0.1), {
    message: /unavailable/,
  });
});
