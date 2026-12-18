import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/helmholtz.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const wasmPath = process.env.RICEMATH_HELMHOLTZ_WASM;
assert.ok(wasmPath, "RICEMATH_HELMHOLTZ_WASM is required");
const loaded = await load(await readFile(wasmPath));
setEngine(loaded);

const x = [[0.25], [0.75]];
const pure = [
  [200, 8000],
  [300, 5000],
];
const gergPairs = [[1.25, 0.875, 0.75, 1.125]];
const ljPairs = [[-12.5, 2 ** -16]];
const compTail = [1, -2, 2.5, 0, 0, 1, 0, 0, -0.5, 1, 1.25, 0, 0];
const comp0 = [200, 8000, ...compTail];
const comp1 = [300, 5000, ...compTail];
const componentsCol = [2, ...comp0, ...comp1].map((v): number[] => [v]);
const pair0 = [0.75, 1, 1, -0.5, 1, 1.25, 0, 0, 0.25, 2, 0.5, 1, 0.5, 0.5, 0.5];
const pairsCol = [1, ...pair0].map((v): number[] => [v]);

await test("Given binary inputs, when REDUCING_GERG and REDUCING_LJ run, then rows equal wasm f64", (): void => {
  const rg = loaded.f64.reducingGerg([0.25, 0.75], pure.flat(), gergPairs.flat());
  assert.deepEqual(f.reducing_gerg(x, pure, gergPairs), [
    [rg.t_r, rg.rho_r, ...rg.dt_dx, ...rg.drho_dx],
  ]);
  const rl = loaded.f64.reducingLj([0.25, 0.75], pure.flat(), ljPairs.flat());
  assert.deepEqual(f.reducing_lj(x, pure, ljPairs), [
    [rl.t_r, rl.rho_r, ...rl.dt_dx, ...rl.drho_dx],
  ]);
});

await test("Given binary mixture inputs, when MIXTURE_ALPHA, DEPARTURE and MIXTURE_ALPHA_DEPARTURE run, then rows equal wasm f64", (): void => {
  const ma = loaded.f64.mixtureAlpha([0.25, 0.75], [comp0, comp1], 275, 5500, 0.5, 1.25);
  assert.deepEqual(f.mixture_alpha(x, componentsCol, 275, 5500, 0.5, 1.25), [
    [...Object.values(ma.ideal), ...Object.values(ma.residual), ...ma.ideal_dx, ...ma.residual_dx],
  ]);
  const dep = loaded.f64.departure([0.25, 0.75], [pair0], 0.5, 1.25);
  assert.deepEqual(f.departure(x, pairsCol, 0.5, 1.25), [
    [dep.a, dep.a_d, dep.a_t, dep.a_dd, dep.a_dt, dep.a_tt, ...dep.dx],
  ]);
  const mad = loaded.f64.mixtureAlphaDeparture(
    [0.25, 0.75],
    [comp0, comp1],
    275,
    5500,
    [pair0],
    0.5,
    1.25,
  );
  assert.deepEqual(f.mixture_alpha_departure(x, componentsCol, 275, 5500, pairsCol, 0.5, 1.25), [
    [
      ...Object.values(mad.ideal),
      ...Object.values(mad.residual),
      ...mad.ideal_dx,
      ...mad.residual_dx,
    ],
  ]);
});

await test("Given invalid mixture inputs, when mixture functions run, then Excel returns NUM", (): void => {
  assert.throws(() => f.reducing_gerg([[0.5], [0.25]], pure, gergPairs), { name: "#NUM!" });
  assert.throws(() => f.departure([[0.25], [0.75]], pairsCol, -1, 1.25), { name: "#NUM!" });
  assert.throws(() => f.mixture_alpha(x, componentsCol, -1, 5500, 0.5, 1.25), { name: "#NUM!" });
});
