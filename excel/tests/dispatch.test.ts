import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { HelmholtzError, load, STATUS } from "../../wasm/js/helmholtz.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import {
  ancillary_pressure,
  ancillary_liquid_density,
  ancillary_vapor_density,
  surface_tension,
} from "../src/functions.ts";

await test("engine requires initialization", (): void => {
  assert.throws((): unknown => engine(), /engine.*initialized/i);
});

const path = process.env.RICEMATH_HELMHOLTZ_WASM;
assert.ok(path, "RICEMATH_HELMHOLTZ_WASM must name the wasm module");
const loaded = await load(await readFile(path));
setEngine(loaded);

await test("four ancillary functions equal f64 members bit for bit", (): void => {
  const terms = [[-0.5, 1.25], [0.125, 2]];
  for (const t of [200, 399.999999, 400]) {
    assert.equal(ancillary_pressure(terms, 400, 2e6, t),
      loaded.f64.ancillaryPressure(400, 2e6, t, terms.flat()));
    assert.equal(ancillary_liquid_density(terms, 400, 800, t),
      loaded.f64.ancillaryLiquidDensity(400, 800, t, terms.flat()));
    assert.equal(ancillary_vapor_density(terms, 400, 800, t),
      loaded.f64.ancillaryVaporDensity(400, 800, t, terms.flat()));
    assert.equal(surface_tension(terms, 400, t),
      loaded.f64.surfaceTension(400, t, terms.flat()));
  }
  assert.equal(surface_tension([], 400, 200), loaded.f64.surfaceTension(400, 200, []));
});

await test("invalid input maps to NUM and names the input", (): void => {
  assert.throws((): number => ancillary_pressure([], -1, 2e6, 200),
    (error: unknown): boolean => error instanceof Error &&
      error.name === "#NUM!" && error.message.includes("t_crit"));
});

await test("error kinds map through the injected factory; unrelated exceptions pass", (): void => {
  setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));
  try {
    for (const status of [STATUS.INVALID_INPUT, STATUS.NO_VALUE, STATUS.NO_CONVERGENCE,
      STATUS.NULL_POINTER, STATUS.PANIC, STATUS.UNKNOWN_ERROR, STATUS.BAD_CALL]) {
      const code = status === STATUS.INVALID_INPUT || status === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";
      assert.throws((): never => call((): never => {
        throw new HelmholtzError(status, "failure", "t", "test reason");
      }), new RegExp(`${code.replaceAll("!", "!")}:.*t.*test reason`));
    }
    const original = new Error("unrelated");
    assert.throws((): never => call((): never => { throw original; }),
      (error: unknown): boolean => error === original);
    assert.equal(call((): number => 42), 42);
  } finally {
    setErrorFactory((code: string, message: string): Error => Object.assign(new Error(message), { name: code }));
  }
});
