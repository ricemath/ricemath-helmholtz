import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/helmholtz.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";
import { readTable } from "./lib/fixtures.ts";

const wasmPath = process.env.RICEMATH_HELMHOLTZ_WASM;
assert.ok(wasmPath, "RICEMATH_HELMHOLTZ_WASM must name the wasm module");
setEngine(await load(await readFile(wasmPath)));

const ice: Readonly<Record<string, number>> = { Ih: 0, III: 1, V: 2, VI: 3, VII: 4 };

function num(text: string | undefined): number {
  assert.ok(text !== undefined);
  return Number(text);
}
function close(actual: number, expected: number, rel: number, label: string): void {
  const bound = rel * Math.abs(expected);
  assert.ok(
    Math.abs(actual - expected) <= bound,
    `${label}: ${String(actual)} vs ${String(expected)}`,
  );
}

await test("Given water_melting rows, when the Excel functions run, then values are inside the table bound", async (): Promise<void> => {
  let checked = 0;
  for (const row of await readTable("data/water_melting")) {
    const [name, form, t, error, o, tol] = row;
    const label = `${String(name)} ${String(form)} ${String(t)}`;
    const code = ice[form ?? ""] ?? 0;
    if (error !== "-") {
      if (name === "melting_pressure") {
        assert.throws((): number => f.melting_pressure(code, num(t)), { name: "#NUM!" }, label);
      } else {
        assert.throws((): number => f.sublimation_pressure(num(t)), { name: "#NUM!" }, label);
      }
    } else if (name === "melting_range") {
      const value = f.melting_range(code)[0]?.[num(t)];
      assert.equal(value, num(o), label);
    } else if (name === "melting_pressure") {
      close(f.melting_pressure(code, num(t)), num(o), num(tol), label);
    } else {
      close(f.sublimation_pressure(num(t)), num(o), num(tol), label);
    }
    checked += 1;
  }
  assert.ok(checked > 50);
});

await test("Given viscosity rows, when the Excel functions run, then values are inside the table bound", async (): Promise<void> => {
  for (const row of await readTable("data/water_viscosity")) {
    const [t, rho, d, dref] = row.slice(1, 5).map(num) as [number, number, number, number];
    const value =
      row[0] === "water_viscosity"
        ? f.water_viscosity(t, rho)
        : f.water_viscosity_enhanced(t, rho, d, dref);
    close(value, num(row[5]), num(row[7]), row.join(" "));
  }
});

await test("Given conductivity rows, when the Excel functions run, then values are inside the table bound", async (): Promise<void> => {
  for (const row of await readTable("data/water_conductivity")) {
    const [t, rho, cp, cv, mu, d, dref] = row.slice(1, 8).map(num) as [
      number,
      number,
      number,
      number,
      number,
      number,
      number,
    ];
    const value =
      row[0] === "water_conductivity"
        ? f.water_conductivity(t, rho)
        : f.water_conductivity_enhanced(t, rho, cp, cv, mu, d, dref);
    close(value, num(row[8]), num(row[10]), row.join(" "));
  }
});

await test("Given invalid inputs, when the functions run, then Excel errors are raised", (): void => {
  assert.throws((): number => f.water_viscosity(-1, 1), { name: "#NUM!" });
  assert.throws((): number => f.water_conductivity(300, -1), { name: "#NUM!" });
  assert.throws((): number => f.water_viscosity_enhanced(NaN, 1, 0, 0), { name: "#NUM!" });
  assert.throws((): number => f.water_conductivity_enhanced(-1, 1, 1, 1, 1, 0, 0), {
    name: "#NUM!",
  });
  assert.throws((): number[][] => f.melting_range(7), { name: "#VALUE!" });
  assert.throws((): number => f.melting_pressure(0.5, 260), { name: "#VALUE!" });
});
